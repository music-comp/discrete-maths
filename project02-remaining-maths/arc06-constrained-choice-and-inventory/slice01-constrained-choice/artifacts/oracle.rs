//! Independent Arc06 public consumer. No implementation-private entry points.
use std::collections::{BTreeMap, VecDeque};

use music_comp_discrete_maths::choice::{max_positions, max_positions_by, IncidenceIndex};
use music_comp_mt::analysis::roman_numeral;
use music_comp_mt::harmonize::{
    harmonize_melody, DualityScope, HarmonizeError, HarmonizeOptions, MelodyInput,
};
use music_comp_mt::harmony::{diatonic_triads, pivot_chords, PivotChord};
use music_comp_mt::note::Pitch;
use music_comp_mt::quartal::{
    quartal_inversion_cycle, quartal_orbits_by_betweenness, quartal_root, QuartalOrbit,
};
use music_comp_mt::quintal::{
    betweenness_centrality, classify_orbit, geodesic_distribution, inversion_cycle, quintal_root,
    BaseSpace,
};
use music_comp_mt::scale::Mode;
use music_comp_mt::set_class::PitchClassSet;

fn finite_choice() {
    // Enumerate all row words up to length three over a sparse four-key alphabet.
    // Repeated row labels and repeated whole rows are separate dimensions.
    let labels = [i64::MIN, -7, 23, i64::MAX];
    let mut words = vec![vec![]];
    for len in 1..=3_u32 {
        for mut code in 0..4_usize.pow(len) {
            let mut row = Vec::new();
            for _ in 0..len {
                row.push(labels[code % 4]);
                code /= 4;
            }
            words.push(row);
        }
    }
    let mut cases = 0;
    for a in &words {
        for b in &words {
            let rows = [a.as_slice(), b.as_slice(), a.as_slice(), &[]];
            let index = IncidenceIndex::new(rows.iter().map(|row| row.iter().copied()));
            assert_eq!(index.row_count(), rows.len());
            for key in labels.into_iter().chain([0]) {
                let expected: Vec<_> = rows
                    .iter()
                    .enumerate()
                    .filter_map(|(i, row)| row.contains(&key).then_some(i))
                    .collect();
                assert_eq!(index.positions(&key), expected);
            }
            cases += 1;
        }
    }
    let index = IncidenceIndex::new([vec!["violet", "violet"], vec![], vec!["violet", "reed"]]);
    assert_eq!(index.positions(&"violet"), [0, 2]);
    assert_eq!(index.positions(&"reed"), [2]);
    assert!(index.positions(&"missing").is_empty());
    assert_eq!(
        IncidenceIndex::<String>::new(Vec::<Vec<String>>::new()).row_count(),
        0
    );
    // Every sequence over a tied/extreme weight alphabet through length seven.
    let values = [i64::MIN, 0, i64::MAX];
    let mut extrema = 0;
    for len in 0..=7_u32 {
        for mut code in 0..3_usize.pow(len) {
            let mut row = Vec::new();
            for _ in 0..len {
                row.push(values[code % 3]);
                code /= 3;
            }
            let expected: Vec<_> = row
                .iter()
                .enumerate()
                .filter_map(|(i, x)| row.iter().all(|y| x >= y).then_some(i))
                .collect();
            assert_eq!(max_positions(&row), expected);
            assert_eq!(max_positions_by(&row, Ord::cmp), expected);
            let expected_min: Vec<_> = row
                .iter()
                .enumerate()
                .filter_map(|(i, x)| row.iter().all(|y| x <= y).then_some(i))
                .collect();
            assert_eq!(max_positions_by(&row, |a, b| b.cmp(a)), expected_min);
            extrema += 1;
        }
    }
    let scores = [f64::NEG_INFINITY, 0.25, 0.5, 0.5];
    assert_eq!(max_positions_by(&scores, f64::total_cmp), [2, 3]);
    let groups = IncidenceIndex::new([[2], [9], [2], [9], [2]]);
    let weights = [u64::MAX, 5, u64::MAX, 5, 0];
    for key in [2, 9] {
        let positions = groups.positions(&key);
        let winners = max_positions_by(positions, |a, b| weights[*a].cmp(&weights[*b]));
        let expected: Vec<_> = positions
            .iter()
            .copied()
            .filter(|&i| positions.iter().all(|&j| weights[i] >= weights[j]))
            .collect();
        assert_eq!(
            winners
                .into_iter()
                .map(|i| positions[i])
                .collect::<Vec<_>>(),
            expected
        );
    }
    println!("finite: {cases} incidence families, {extrema} extrema sequences; strings and sparse grouped extremes pass");
}

fn layer(space: &BaseSpace, top: u8, scope: DualityScope) -> Vec<[u8; 4]> {
    let mut out = Vec::new();
    for chord in space.chords() {
        if !chord.pcs().contains(&(top % 12)) {
            continue;
        }
        let mut families = Vec::new();
        if matches!(scope, DualityScope::QuintalOnly | DualityScope::Both) {
            families.push(
                inversion_cycle(&quintal_root(chord, 3).unwrap())
                    .unwrap()
                    .into_iter()
                    .map(|c| c.pitches())
                    .collect::<Vec<_>>(),
            );
        }
        if matches!(scope, DualityScope::QuartalOnly | DualityScope::Both) {
            families.push(
                quartal_inversion_cycle(&quartal_root(chord, 3).unwrap())
                    .unwrap()
                    .into_iter()
                    .map(|c| c.as_voiced().pitches())
                    .collect::<Vec<_>>(),
            );
        }
        for family in families {
            if let Some(pitches) = family.into_iter().find(|p| p[3] % 12 == top % 12) {
                let delta = i16::from(top) - i16::from(pitches[3]);
                let translated = pitches.map(|p| i16::from(p) + delta);
                if translated.iter().all(|p| (0..=127).contains(p)) {
                    out.push(translated.map(|p| p as u8));
                }
            }
        }
    }
    out
}

fn options(scope: DualityScope, k: usize) -> HarmonizeOptions {
    HarmonizeOptions {
        top_voice_offset: 0,
        melody_octave: 4,
        duality: scope,
        k,
    }
}

fn harmonisation(space: &BaseSpace) {
    let scopes = [
        DualityScope::QuintalOnly,
        DualityScope::QuartalOnly,
        DualityScope::Both,
    ];
    let mut layers_checked = 0;
    for scope in scopes {
        for top in 0..=127_u8 {
            let expected = layer(space, top, scope);
            let actual =
                harmonize_melody(MelodyInput::Pitches(vec![top]), options(scope, usize::MAX));
            if expected.is_empty() {
                assert!(
                    matches!(actual, Err(HarmonizeError::NoCandidatesForPosition { position: 0, top_midi }) if top_midi == top)
                );
            } else {
                let actual = actual.unwrap();
                assert_eq!(
                    actual
                        .iter()
                        .map(|p| p.chords()[0].pitches())
                        .collect::<Vec<_>>(),
                    expected
                );
            }
            layers_checked += 1;
        }
    }
    let mut paths_checked = 0;
    for scope in scopes {
        for tops in [[14, 14], [24, 24], [60, 60], [60, 64], [127, 126]] {
            let a = layer(space, tops[0], scope);
            let b = layer(space, tops[1], scope);
            if a.is_empty() || b.is_empty() {
                continue;
            }
            let mut expected = Vec::new();
            for (i, x) in a.iter().enumerate() {
                for (j, y) in b.iter().enumerate() {
                    let cost: u64 = (0..4).map(|v| u64::from(x[v].abs_diff(y[v]))).sum();
                    expected.push((cost, [j, i], [*x, *y]));
                }
            }
            expected.sort_by_key(|(cost, reversed, _)| (*cost, *reversed));
            for k in [1, 2, 7, 100, usize::MAX] {
                let result =
                    harmonize_melody(MelodyInput::Pitches(tops.to_vec()), options(scope, k))
                        .unwrap();
                assert_eq!(result.len(), k.min(expected.len()));
                for (actual, (cost, _, pitches)) in result.iter().zip(&expected) {
                    assert_eq!(actual.total_movement(), *cost);
                    assert_eq!(
                        actual
                            .chords()
                            .iter()
                            .map(|c| c.pitches())
                            .collect::<Vec<_>>(),
                        pitches
                    );
                    paths_checked += 1;
                }
            }
        }
        for position in 0..3 {
            for raw in 128..=255_u8 {
                let mut pitches = vec![60; 3];
                pitches[position] = raw;
                let actual = harmonize_melody(MelodyInput::Pitches(pitches), options(scope, 0));
                assert!(
                    matches!(actual, Err(HarmonizeError::InvalidMidiPitch { position: p, pitch }) if p == position && pitch == raw)
                );
            }
            for raw in 12..=255_u8 {
                let mut pitches = vec![0; 3];
                pitches[position] = raw;
                assert!(
                    matches!(harmonize_melody(MelodyInput::PitchClasses(pitches), options(scope, 0)), Err(HarmonizeError::InvalidPitchClass(pc)) if pc == raw)
                );
            }
        }
        for offset in [i8::MIN, -127, -12, -1, 0, 1, 12, 126, i8::MAX] {
            for pitch in 0..=127_u8 {
                let pitches = [60, pitch, 60];
                let expected = pitches.iter().enumerate().find_map(|(i, &p)| {
                    let target = i16::from(p) + i16::from(offset);
                    (!(0..=127).contains(&target)).then_some((i, target))
                });
                let actual = harmonize_melody(
                    MelodyInput::Pitches(pitches.to_vec()),
                    HarmonizeOptions {
                        top_voice_offset: offset,
                        ..options(scope, 0)
                    },
                );
                match expected {
                    Some((i, target)) => assert!(
                        matches!(actual, Err(HarmonizeError::TargetMidiOutOfRange { position, target_midi }) if position == i && target_midi == target)
                    ),
                    None => assert!(actual.unwrap().is_empty()),
                }
            }
        }
        assert!(matches!(
            harmonize_melody(MelodyInput::Pitches(vec![60, 0, 1]), options(scope, 1)),
            Err(HarmonizeError::NoCandidatesForPosition {
                position: 1,
                top_midi: 0
            })
        ));
        assert!(
            harmonize_melody(MelodyInput::Pitches(vec![0]), options(scope, 0))
                .unwrap()
                .is_empty()
        );
        assert!(matches!(
            harmonize_melody(MelodyInput::PitchClasses(vec![0, 12]), options(scope, 0)),
            Err(HarmonizeError::InvalidPitchClass(12))
        ));
        let actual = harmonize_melody(
            MelodyInput::Pitches(vec![72, 76]),
            HarmonizeOptions {
                top_voice_offset: -12,
                ..options(scope, 7)
            },
        )
        .unwrap();
        let direct =
            harmonize_melody(MelodyInput::PitchClasses(vec![0, 4]), options(scope, 7)).unwrap();
        assert_eq!(format!("{actual:?}"), format!("{direct:?}"));
    }
    println!("harmonisation: {layers_checked} complete target/scope layers, {paths_checked} ranked path observations; validation and offsets pass");
}

fn graphs(space: &BaseSpace) {
    let n = space.len();
    let mut all_dist = vec![vec![usize::MAX; n]; n];
    let mut all_count = vec![vec![0_u64; n]; n];
    for s in 0..n {
        all_dist[s][s] = 0;
        all_count[s][s] = 1;
        let mut queue = VecDeque::from([s]);
        while let Some(u) = queue.pop_front() {
            for &v in space.neighbors(&space.chords()[u]).unwrap() {
                if all_dist[s][v] == usize::MAX {
                    all_dist[s][v] = all_dist[s][u] + 1;
                    queue.push_back(v);
                }
                if all_dist[s][v] == all_dist[s][u] + 1 {
                    all_count[s][v] += all_count[s][u];
                }
            }
        }
        let actual = geodesic_distribution(space, &space.chords()[s]).unwrap();
        let mut expected = (0..n)
            .filter(|&t| t != s)
            .map(|t| {
                (
                    all_dist[s][t] as u8,
                    std::cmp::Reverse(all_count[s][t]),
                    space.chords()[t],
                )
            })
            .collect::<Vec<_>>();
        expected.sort();
        assert_eq!(
            actual
                .per_chord
                .iter()
                .map(|e| (e.distance, std::cmp::Reverse(e.geodesic_count), e.chord))
                .collect::<Vec<_>>(),
            expected
        );
        assert_eq!(actual.reachable_chords, n - 1);
        let mut groups = BTreeMap::<u8, Vec<usize>>::new();
        for t in 0..n {
            if t != s {
                groups.entry(all_dist[s][t] as u8).or_default().push(t);
            }
        }
        assert_eq!(actual.buckets.len(), groups.len());
        for (actual, (&distance, members)) in actual.buckets.iter().zip(&groups) {
            let maximum = members.iter().map(|&t| all_count[s][t]).max().unwrap();
            let sum: u128 = members.iter().map(|&t| u128::from(all_count[s][t])).sum();
            assert_eq!(actual.distance, distance);
            assert_eq!(actual.chords_at_d, members.len());
            assert_eq!(actual.max_geodesics, maximum);
            assert_eq!(
                actual.avg_geodesics.to_bits(),
                (sum as f64 / members.len() as f64).to_bits()
            );
            let ties = members
                .iter()
                .filter(|&&t| all_count[s][t] == maximum)
                .map(|&t| {
                    (
                        space.chords()[t],
                        classify_orbit(&space.chords()[t]).unwrap(),
                    )
                })
                .collect::<Vec<_>>();
            assert_eq!(actual.max_chords, ties);
        }
    }
    // Endpoint-pair fraction formula independent of the provider Brandes recurrence.
    let mut scores = vec![0.0_f64; n];
    for s in 0..n {
        for t in (s + 1)..n {
            for v in 0..n {
                if v != s && v != t && all_dist[s][v] + all_dist[v][t] == all_dist[s][t] {
                    scores[v] +=
                        (all_count[s][v] * all_count[v][t]) as f64 / all_count[s][t] as f64;
                }
            }
        }
    }
    let norm = ((n - 1) * (n - 2) / 2) as f64;
    let actual = betweenness_centrality(space);
    for (i, chord) in space.chords().iter().enumerate() {
        scores[i] /= norm;
        assert!((actual[chord] - scores[i]).abs() < 1e-12);
    }
    let mut maxima = BTreeMap::<QuartalOrbit, f64>::new();
    for (i, chord) in space.chords().iter().enumerate() {
        let orbit = QuartalOrbit::from_quintal(&classify_orbit(chord).unwrap());
        maxima
            .entry(orbit)
            .and_modify(|v| *v = v.max(scores[i]))
            .or_insert(scores[i]);
    }
    let ranked = quartal_orbits_by_betweenness(space);
    for (orbit, score) in &ranked {
        assert!((maxima[orbit] - score).abs() < 1e-12);
    }
    let exact_bc_max = ranked
        .iter()
        .map(|(orbit, _)| {
            (
                *orbit,
                actual
                    .iter()
                    .filter(|(c, _)| {
                        QuartalOrbit::from_quintal(&classify_orbit(c).unwrap()) == *orbit
                    })
                    .map(|(_, &score)| score)
                    .fold(f64::NEG_INFINITY, f64::max),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(ranked, exact_bc_max);
    assert!(ranked
        .windows(2)
        .all(|pair| pair[0].1 > pair[1].1 || pair[0].1 == pair[1].1 && pair[0].0 < pair[1].0));
    println!("graph: all {n} BFS profiles and tied buckets, endpoint fractions and 14 exact orbit maxima pass");
}

fn pivots() {
    let modes = [
        Mode::Ionian,
        Mode::Dorian,
        Mode::Phrygian,
        Mode::Lydian,
        Mode::Mixolydian,
        Mode::Aeolian,
        Mode::Locrian,
        Mode::HarmonicMinor,
        Mode::MelodicMinor,
        Mode::PentatonicMajor,
        Mode::PentatonicMinor,
        Mode::Blues,
        Mode::Chromatic,
        Mode::WholeTone,
    ];
    let mut queries = 0;
    for a in 0..12 {
        for b in 0..12 {
            for ma in modes {
                for mb in modes {
                    let ta = Pitch::from_u8(a);
                    let tb = Pitch::from_u8(b);
                    let ca = diatonic_triads(ta, ma);
                    let cb = diatonic_triads(tb, mb);
                    let mut expected = Vec::new();
                    for x in &ca {
                        for y in &cb {
                            let sa = PitchClassSet::new(&x.chord.pitch_classes_in_chord_order());
                            let sb = PitchClassSet::new(&y.chord.pitch_classes_in_chord_order());
                            if sa == sb {
                                if let (Some(roman_in_a), Some(roman_in_b)) = (
                                    roman_numeral(ta, ma, &x.chord),
                                    roman_numeral(tb, mb, &y.chord),
                                ) {
                                    expected.push(PivotChord {
                                        chord: x.chord.clone(),
                                        roman_in_a,
                                        roman_in_b,
                                    });
                                }
                            }
                        }
                    }
                    assert_eq!(pivot_chords(ta, ma, tb, mb), expected);
                    queries += 1;
                }
            }
        }
    }
    println!("harmony: {queries} ordered key/mode pivot joins match direct nested membership scan");
}

fn main() {
    finite_choice();
    let space = BaseSpace::new();
    harmonisation(&space);
    graphs(&space);
    pivots();
}
