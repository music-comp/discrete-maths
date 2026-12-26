//! Independent Arc06 composition oracle. Run as an external consumer binary.
use music_comp_discrete_maths::choice::{max_positions, max_positions_by, IncidenceIndex};
use music_comp_mt::{
    harmonize::{harmonize_melody, DualityScope, Harmonization, HarmonizeOptions, MelodyInput},
    quartal::{quartal_inversion_cycle, quartal_root},
    quintal::{inversion_cycle, quintal_root, BaseSpace},
};

type Pitches = [u8; 4];

fn run(notes: &[u8], scope: DualityScope, k: usize) -> Vec<Harmonization> {
    harmonize_melody(
        MelodyInput::Pitches(notes.to_vec()),
        HarmonizeOptions {
            duality: scope,
            k,
            top_voice_offset: 0,
            melody_octave: 4,
        },
    )
    .expect("the selected finite musical requests have playable placements")
}

fn place(pitches: Pitches, top: u8) -> Option<Pitches> {
    let shift = i16::from(top) - i16::from(pitches[3]);
    let signed = pitches.map(|p| i16::from(p) + shift);
    signed
        .iter()
        .all(|p| (0..=127).contains(p))
        .then(|| signed.map(|p| p as u8))
}

fn reference(space: &BaseSpace, top: u8, scope: DualityScope) -> Vec<Pitches> {
    let mut result = Vec::new();
    for chord in space.chords() {
        if !chord.pcs().contains(&(top % 12)) {
            continue;
        }
        if matches!(scope, DualityScope::QuintalOnly | DualityScope::Both) {
            let cycle = inversion_cycle(&quintal_root(chord, 3).expect("canonical root"))
                .expect("canonical inversion cycle");
            if let Some(inv) = cycle.iter().find(|v| v.pitches()[3] % 12 == top % 12) {
                if let Some(row) = place(inv.pitches(), top) {
                    result.push(row);
                }
            }
        }
        if matches!(scope, DualityScope::QuartalOnly | DualityScope::Both) {
            let cycle = quartal_inversion_cycle(&quartal_root(chord, 3).expect("canonical root"))
                .expect("canonical inversion cycle");
            if let Some(inv) = cycle
                .iter()
                .find(|v| v.as_voiced().pitches()[3] % 12 == top % 12)
            {
                if let Some(row) = place(inv.as_voiced().pitches(), top) {
                    result.push(row);
                }
            }
        }
    }
    result
}

fn movement(a: Pitches, b: Pitches) -> u64 {
    a.into_iter()
        .zip(b)
        .map(|(x, y)| u64::from(x.abs_diff(y)))
        .sum()
}

fn main() {
    // Constructed multiplicity is separate from the measured musical catalogue.
    let repeated = IncidenceIndex::new([vec!["A", "A"], vec![], vec!["A"], vec!["B"]]);
    assert_eq!(repeated.row_count(), 4);
    assert_eq!(repeated.positions(&"A"), [0, 2]);
    assert_eq!(max_positions(&[3, 3, 8, 8, 2]), [2, 3]);

    let space = BaseSpace::new();
    let index = IncidenceIndex::new(space.chords().iter().map(|c| c.pcs()));
    for pc in 0..12 {
        let direct: Vec<_> = space
            .chords()
            .iter()
            .enumerate()
            .filter_map(|(i, c)| c.pcs().contains(&pc).then_some(i))
            .collect();
        assert_eq!(index.positions(&pc), direct);
    }

    let mut layers = 0;
    let mut pairs = 0;
    let mut tied_minima = 0;
    for scope in [
        DualityScope::QuintalOnly,
        DualityScope::QuartalOnly,
        DualityScope::Both,
    ] {
        for top in [14, 15, 21, 22, 69, 72, 127] {
            let expected = reference(&space, top, scope);
            if expected.is_empty() {
                continue;
            }
            let actual: Vec<_> = run(&[top], scope, expected.len() + 1)
                .iter()
                .map(|h| h.chords()[0].pitches())
                .collect();
            assert_eq!(actual, expected, "complete {scope:?} layer at {top}");
            layers += 1;
        }
        let first = (0..127)
            .find(|&t| {
                !reference(&space, t, scope).is_empty()
                    && !reference(&space, t + 1, scope).is_empty()
            })
            .expect("adjacent playable layers");
        let a = reference(&space, first, scope);
        let b = reference(&space, first + 1, scope);
        let mut direct = Vec::new();
        for (j, &next) in b.iter().enumerate() {
            for (i, &prev) in a.iter().enumerate() {
                direct.push((movement(prev, next), j, i, prev, next));
            }
        }
        direct.sort(); // Required tie key: final position, then initial position.
        let costs: Vec<_> = direct.iter().map(|row| row.0).collect();
        let minima = max_positions_by(&costs, |x, y| y.cmp(x));
        let expected_minima: Vec<_> = costs
            .iter()
            .enumerate()
            .filter_map(|(i, &c)| (c == costs[0]).then_some(i))
            .collect();
        assert_eq!(minima, expected_minima);
        assert!(minima.len() > 1, "a real musical tie must be exercised");
        tied_minima += minima.len();
        for k in [0, 1, 3, minima.len(), minima.len() + 1, direct.len() + 1] {
            let actual = run(&[first, first + 1], scope, k);
            assert_eq!(actual.len(), k.min(direct.len()));
            for (h, &(cost, _, _, prev, next)) in actual.iter().zip(&direct) {
                assert_eq!(h.total_movement(), cost);
                assert_eq!(h.per_step_movements(), [cost as u32]);
                assert_eq!(
                    [h.chords()[0].pitches(), h.chords()[1].pitches()],
                    [prev, next]
                );
            }
        }
        pairs += direct.len();
        println!(
            "{scope:?}: low targets {first}, {}, {} complete paths, {} tied minima",
            first + 1,
            direct.len(),
            minima.len()
        );
    }
    // A concrete five-event example supplied by the arc, checked as musical data.
    let melody = [69, 72, 74, 79, 81];
    let tied = run(&melody, DualityScope::Both, 2);
    assert_eq!(tied.len(), 2);
    let rows: Vec<Vec<_>> = tied
        .iter()
        .map(|h| h.chords().iter().map(|c| c.pitches()).collect())
        .collect();
    for (h, progression) in tied.iter().zip(&rows) {
        assert_eq!(progression.iter().map(|p| p[3]).collect::<Vec<_>>(), melody);
        assert_eq!(h.total_movement(), 22);
        assert_eq!(
            progression
                .windows(2)
                .map(|p| movement(p[0], p[1]))
                .sum::<u64>(),
            22
        );
    }
    assert_eq!(rows[0][1][2], 65);
    assert_eq!(rows[1][1][2], 66);
    let mut changed = rows[0].clone();
    changed[1][2] = 66;
    assert_eq!(changed, rows[1]);
    println!("passed: 12 real incidence groups, {layers} ordered layers, {pairs} enumerated pairs, {tied_minima} tied minima; two cost-22 A-C-D-G-A answers differ only at the second oboe entry");
}
