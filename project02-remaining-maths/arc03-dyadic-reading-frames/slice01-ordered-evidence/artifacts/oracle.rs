//! Independent bounded Arc03 acceptance oracle. Build with rustc --edition 2021 -D warnings.
//! Does not call production finite-group/orbit helpers or dyad graph answers to build references.
use music_comp_discrete_maths::{
    cyclic::index_orbits,
    sequence::{finite_groups, pairs_within, strided_pairs},
};
use music_comp_mt::{
    note::Pitch,
    oth::{Dyad, DyadEvent, DyadPair, DyadSequence, DyadSpace, ReadingFrame},
    quintal::PcChord,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    num::NonZeroUsize,
    ops::Range,
};
type Pair = [u8; 2];
type Edge = [Pair; 2];
type Catalogue = BTreeMap<Edge, ([u8; 4], [u8; 4])>;
fn sorted<T: Ord, const N: usize>(mut xs: [T; N]) -> [T; N] {
    xs.sort();
    xs
}
fn nz(x: usize) -> NonZeroUsize {
    NonZeroUsize::new(x).unwrap()
}
fn step(x: u8, y: u8) -> u8 {
    (y + 12 - x) % 12
}
fn pure(stack: [u8; 4]) -> bool {
    stack.windows(2).all(|w| step(w[0], w[1]) == 7)
}
fn raw_catalogue() -> Catalogue {
    // Enumerate all 12*3^3 legal fifth-step chains, then select lexicographically.
    // This neither asks enumerate_all nor PcChord::is_legal/quintal_stack.
    let mut sets = BTreeMap::<[u8; 4], [u8; 4]>::new();
    for r in 0..12 {
        for a in 6..=8 {
            for b in 6..=8 {
                for c in 6..=8 {
                    let stack = [r, (r + a) % 12, (r + a + b) % 12, (r + a + b + c) % 12];
                    let pcs = sorted(stack);
                    if pcs.windows(2).any(|w| w[0] == w[1]) {
                        continue;
                    }
                    sets.entry(pcs)
                        .and_modify(|old| *old = (*old).min(stack))
                        .or_insert(stack);
                }
            }
        }
    }
    assert_eq!(sets.len(), 228);
    sets.into_iter()
        .map(|(p, s)| (sorted([[p[0], p[2]], [p[1], p[3]]]), (p, s)))
        .collect()
}
fn expected(cat: &Catalogue, x: Pair, y: Pair) -> Option<PcChord> {
    cat.get(&sorted([x, y]))
        .map(|(pcs, _)| PcChord::new(*pcs).unwrap())
}
fn is_pure(cat: &Catalogue, x: Pair, y: Pair) -> bool {
    cat.get(&sorted([x, y])).is_some_and(|(_, s)| pure(*s))
}
fn pc(p: Pair) -> music_comp_mt::oth::PcDyad {
    music_comp_mt::oth::PcDyad::new(p).unwrap()
}
fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
fn orbit_ref(n: usize, shift: usize) -> Vec<Vec<usize>> {
    let mut unused: BTreeSet<_> = (0..n).collect();
    let mut answer = Vec::new();
    while let Some(&start) = unused.first() {
        let mut orbit = Vec::new();
        let mut i = start;
        loop {
            assert!(unused.remove(&i));
            orbit.push(i);
            i = ((i as u128 + shift as u128) % n as u128) as usize;
            if i == start {
                break;
            }
        }
        answer.push(orbit);
    }
    answer
}
fn generic() {
    let mut frames = 0;
    let mut pairs = 0;
    let mut cycles = 0;
    for len in 0..=32 {
        for width in (1..=36).chain([usize::MAX]) {
            for offset in (0..=36).chain([usize::MAX]) {
                let actual = finite_groups(len, nz(width), offset);
                let start = offset.min(len);
                let count = (len - start) / width;
                let end = start + count * width;
                assert_eq!(actual.leading, 0..start);
                assert_eq!(actual.trailing, end..len);
                let groups: Vec<_> = (0..count)
                    .map(|i| start + i * width..start + (i + 1) * width)
                    .collect();
                assert_eq!(actual.groups, groups);
                let all: Vec<_> = actual
                    .leading
                    .clone()
                    .chain(actual.groups.iter().cloned().flatten())
                    .chain(actual.trailing.clone())
                    .collect();
                assert_eq!(all, (0..len).collect::<Vec<_>>());
                frames += 1;
            }
        }
    }
    for len in 0..=36 {
        for gap in (0..=40).chain([usize::MAX]) {
            let direct: Vec<_> = (0..len)
                .flat_map(|i| {
                    (i + 1..len)
                        .filter(move |&j| j - i <= gap)
                        .map(move |j| [i, j])
                })
                .collect();
            assert_eq!(pairs_within(len, gap).collect::<Vec<_>>(), direct);
            pairs += 1;
            if gap > 0 {
                let direct: Vec<_> = (0..len)
                    .flat_map(|i| {
                        (i + 1..len)
                            .filter(move |&j| j - i == gap)
                            .map(move |j| [i, j])
                    })
                    .collect();
                assert_eq!(strided_pairs(len, nz(gap)).collect::<Vec<_>>(), direct);
                pairs += 1;
            }
        }
    }
    let m = usize::MAX;
    assert_eq!(finite_groups(m, nz(m), 0).groups, [0..m]);
    assert_eq!(finite_groups(m, nz(m), 1).trailing, 1..m);
    assert_eq!(finite_groups(m, nz(2), m).leading, 0..m);
    assert_eq!(strided_pairs(m, nz(m)).next(), None);
    assert_eq!(
        strided_pairs(m, nz(m - 1)).collect::<Vec<_>>(),
        [[0, m - 1]]
    );
    assert_eq!(
        pairs_within(m, m).take(3).collect::<Vec<_>>(),
        [[0, 1], [0, 2], [0, 3]]
    );
    assert_eq!(
        pairs_within(m, 1).take(3).collect::<Vec<_>>(),
        [[0, 1], [1, 2], [2, 3]]
    );
    assert_eq!(pairs_within(m, 0).next(), None);
    for len in 0..=64 {
        for shift in (0..=130).chain([usize::MAX - 1, usize::MAX]) {
            let answer = index_orbits(len, shift);
            assert_eq!(answer, orbit_ref(len, shift));
            if len > 0 {
                assert_eq!(answer.len(), gcd(len, shift));
                for orbit in &answer {
                    assert_eq!(orbit.len(), len / gcd(len, shift));
                }
            }
            cycles += 1;
        }
    }
    println!("generic: {frames} exact finite partitions; {pairs} ordered pair cases plus usize extremes; {cycles} translation partitions");
}
fn check_frame(
    cat: &Catalogue,
    notes: &[u8],
    actual: &ReadingFrame,
    indices: Vec<[usize; 2]>,
    leftovers: Vec<usize>,
    cyclic: bool,
) {
    assert_eq!(
        actual.pairs.iter().map(|p| p.indices).collect::<Vec<_>>(),
        indices
    );
    assert_eq!(actual.leftovers, leftovers);
    let dyads: Vec<_> = indices
        .iter()
        .map(|p| sorted([notes[p[0]], notes[p[1]]]))
        .collect();
    assert_eq!(
        actual
            .pairs
            .iter()
            .map(|p| p.dyad.pcs())
            .collect::<Vec<_>>(),
        dyads
    );
    let mut chords: Vec<_> = dyads
        .windows(2)
        .map(|p| expected(cat, p[0], p[1]))
        .collect();
    if cyclic && !dyads.is_empty() {
        chords.push(expected(cat, *dyads.last().unwrap(), dyads[0]));
    }
    assert_eq!(actual.chords, chords);
}
fn frames(cat: &Catalogue, space: &DyadSpace) {
    let mut cases = 0;
    for generator in [5_u8, 7] {
        for root in 0..12 {
            for len in 0..=25 {
                let notes: Vec<_> = (0..len)
                    .map(|i| (root + (i as u8) * generator) % 12)
                    .collect();
                let finite = space.reading_frames(&notes).unwrap();
                assert_eq!(finite.len(), 2);
                for (offset, frame) in finite.iter().enumerate() {
                    let pairs: Vec<_> = (offset.min(len)..len)
                        .step_by(2)
                        .filter(|i| i + 1 < len)
                        .map(|i| [i, i + 1])
                        .collect();
                    let used: BTreeSet<_> = pairs.iter().flatten().copied().collect();
                    let leftovers = (0..len).filter(|i| !used.contains(i)).collect();
                    check_frame(cat, &notes, frame, pairs, leftovers, false);
                }
                if len == 1 {
                    assert!(space.cyclic_reading_frames(&notes).is_err());
                } else {
                    // For odd lengths the last/first dyad can be invalid; check this independently.
                    let valid = (0..len).all(|i| {
                        music_comp_mt::oth::PcDyad::new([notes[i], notes[(i + 1) % len]]).is_ok()
                    });
                    let answer = space.cyclic_reading_frames(&notes);
                    if valid {
                        let answer = answer.unwrap();
                        let orbits = orbit_ref(len, 2);
                        assert_eq!(answer.len(), orbits.len());
                        for (frame, orbit) in answer.iter().zip(orbits) {
                            let indices = orbit.into_iter().map(|i| [i, (i + 1) % len]).collect();
                            check_frame(cat, &notes, frame, indices, Vec::new(), true);
                        }
                        if len == 12 {
                            assert_eq!(answer.len(), 2);
                            for f in &answer {
                                assert_eq!(f.pairs.len(), 6);
                                assert!(f.chords.iter().all(Option::is_some));
                            }
                        }
                    } else {
                        assert!(answer.is_err());
                    }
                }
                cases += 1;
            }
        }
    }
    for a in 0..12 {
        for b in 0..12 {
            let notes = [a, b];
            let valid = music_comp_mt::oth::PcDyad::new(notes).is_ok();
            assert_eq!(space.reading_frames(&notes).is_ok(), valid);
            assert_eq!(space.cyclic_reading_frames(&notes).is_ok(), valid);
            if valid {
                let f = space.cyclic_reading_frames(&notes).unwrap();
                assert_eq!(f.len(), 2);
                for frame in f {
                    assert_eq!(frame.chords, [None]);
                }
            }
        }
    }
    for notes in [
        vec![12],
        vec![0, 7, 12],
        vec![0, 7, 2, 9, 255],
        vec![0, 0],
        vec![0, 1],
    ] {
        assert!(space.reading_frames(&notes).is_err());
        assert!(space.cyclic_reading_frames(&notes).is_err());
    }
    println!("reading frames: {cases} generated finite/cyclic inputs, all 24 twelve-tone cycles, 144 two-note orientations, invalid leftovers and pairs");
}
fn symbol_stack(s: music_comp_mt::oth::OthSymbol) -> [u8; 4] {
    s.stack().pitch_classes_in_stack_order()
}
fn old_dyad(p: Pair) -> Dyad {
    const N: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    Dyad::from_pitch_order(p.map(|x| Pitch::try_parse(N[x as usize]).unwrap())).unwrap()
}
fn pairs_and_provenance(cat: &Catalogue, space: &DyadSpace) {
    let vertices: Vec<Pair> = (0..12)
        .flat_map(|a| {
            (a + 1..12)
                .filter(move |&b| (4..=8).contains(&(b - a)))
                .map(move |b| [a, b])
        })
        .collect();
    assert_eq!(vertices.len(), 30);
    assert_eq!(
        space.dyads().iter().map(|d| d.pcs()).collect::<Vec<_>>(),
        vertices
    );
    let mut ordered = 0;
    let mut connectors = 0;
    let mut wrong_partition = 0;
    for &x in &vertices {
        let mut parents: Vec<_> = vertices
            .iter()
            .filter_map(|&y| cat.get(&sorted([x, y])).map(|(_, s)| *s))
            .collect();
        parents.sort_by_key(|s| !pure(*s));
        let got = space.parents(pc(x));
        assert_eq!(
            got.iter().copied().map(symbol_stack).collect::<Vec<_>>(),
            parents
        );
        assert_eq!(old_dyad(x).parents(), got);
        for &y in &vertices {
            let seq = DyadSequence::new([pc(x), pc(y)]);
            let reading = space.analyse(&seq, [0, 1]).unwrap();
            assert_eq!(reading.indices, [0, 1]);
            assert_eq!(reading.dyads.map(|d| d.pcs()), [x, y]);
            assert_eq!(reading.chord, expected(cat, x, y));
            assert_eq!(reading.is_pure(), is_pure(cat, x, y));
            assert_eq!(reading.overlap, None);
            assert_eq!(space.implied_chords(&seq), [reading]);
            let mut bridge: Vec<_> = vertices
                .iter()
                .copied()
                .filter(|&z| cat.contains_key(&sorted([x, z])) && cat.contains_key(&sorted([y, z])))
                .collect();
            bridge.sort_by_key(|&z| {
                std::cmp::Reverse(usize::from(is_pure(cat, x, z)) + usize::from(is_pure(cat, y, z)))
            });
            let mut observations = vec![pc(x)];
            observations.extend(vertices.iter().copied().map(pc));
            observations.extend(vertices.iter().copied().map(pc));
            observations.push(pc(y));
            observations.extend(vertices.iter().copied().map(pc));
            let end = 1 + 2 * vertices.len();
            let observed = DyadSequence::new(observations);
            let found = space.connectors(&observed, [0, end]).unwrap();
            assert_eq!(
                found.iter().map(|c| c.lineage.shared).collect::<Vec<_>>(),
                bridge
            );
            for (record, z) in found.iter().zip(bridge) {
                let pos = vertices.iter().position(|p| *p == z).unwrap() + 1;
                assert_eq!(record.between, [pos, pos + vertices.len()]);
                assert_eq!(
                    record.lineage.parents.map(symbol_stack),
                    [cat[&sorted([x, z])].1, cat[&sorted([y, z])].1]
                );
                assert_eq!(
                    record.lineage.pure_count(),
                    usize::from(is_pure(cat, x, z)) + usize::from(is_pure(cat, y, z))
                );
                connectors += 1;
            }
            if x.iter().all(|a| !y.contains(a)) {
                let pair = DyadPair::new(old_dyad(x), old_dyad(y)).unwrap();
                assert_eq!(
                    pair.lineages(),
                    space
                        .connectors(&seq, [0, 1])
                        .unwrap()
                        .into_iter()
                        .map(|c| c.lineage)
                        .collect::<Vec<_>>()
                );
                if expected(cat, x, y).is_none() {
                    let union = sorted([x[0], x[1], y[0], y[1]]);
                    if cat.values().any(|(pcs, _)| *pcs == union) {
                        wrong_partition += 1;
                    }
                }
            }
            ordered += 1;
        }
    }
    assert_eq!(ordered, 900);
    assert!(wrong_partition > 0);
    println!("pair catalogue: {ordered} ordered behaviours; 30 complete ranked parents; {connectors} ranked connector records with doubled real occurrences; {wrong_partition} rejected alternative partitions");
}
fn event(d: Pair, span: Option<Range<u64>>, part: Option<u32>) -> DyadEvent {
    DyadEvent {
        dyad: pc(d),
        span,
        part,
    }
}
fn temporal(space: &DyadSpace) {
    let spans = [
        None,
        Some(0..1),
        Some(1..2),
        Some(0..2),
        Some(3..4),
        Some(u64::MAX - 1..u64::MAX),
    ];
    let mut cases = 0;
    for a in &spans {
        for b in &spans {
            let seq = DyadSequence::from_events([
                event([0, 7], a.clone(), Some(8)),
                event([2, 9], b.clone(), Some(3)),
            ])
            .unwrap();
            let overlap = match (a, b) {
                (Some(a), Some(b)) => Some(a.start < b.end && b.start < a.end),
                _ => None,
            };
            assert_eq!(space.analyse(&seq, [0, 1]).unwrap().overlap, overlap);
            cases += 1;
        }
    }
    assert!(DyadSequence::from_events([event([0, 7], Some(1..1), None)]).is_err());
    assert!(DyadSequence::from_events([event([0, 7], Some(3..1), None)]).is_err());
    let supplied = [
        event([0, 7], Some(30..40), Some(9)),
        event([2, 9], None, Some(3)),
        event([0, 7], Some(0..1), Some(9)),
        event([4, 11], Some(20..25), None),
    ];
    let seq = DyadSequence::from_events(supplied.clone()).unwrap();
    assert_eq!(seq.events(), supplied);
    let selected = space.analyse(&seq, [0, 2]).unwrap();
    assert_eq!(selected.chord, None);
    assert_eq!(selected.indices, [0, 2]);
    assert_eq!(selected.overlap, Some(false));
    for bad in [
        [4, 0],
        [0, 4],
        [4, 5],
        [2, 1],
        [1, 1],
        [usize::MAX, usize::MAX],
    ] {
        assert!(space.analyse(&seq, bad).is_err());
        assert!(space.connectors(&seq, bad).is_err());
    }
    let seq_ref = &seq;
    for gap in [0, 1, 2, 3, 4, usize::MAX] {
        let direct: Vec<_> = (0..4)
            .flat_map(|i| {
                (i + 1..4)
                    .filter(move |j| j - i <= gap)
                    .map(move |j| space.analyse(seq_ref, [i, j]).unwrap())
            })
            .collect();
        assert_eq!(space.within_gap(&seq, gap), direct);
        if gap > 0 {
            let direct: Vec<_> = (0..4)
                .flat_map(|i| {
                    (i + 1..4)
                        .filter(move |j| j - i == gap)
                        .map(move |j| space.analyse(seq_ref, [i, j]).unwrap())
                })
                .collect();
            assert_eq!(space.at_stride(&seq, nz(gap)), direct);
        }
    }
    let empty = DyadSequence::new([]);
    assert!(empty.events().is_empty());
    assert!(space.implied_chords(&empty).is_empty());
    assert!(space.within_gap(&empty, usize::MAX).is_empty());
    println!("temporal: {cases} span combinations, unknown/touching/rests/unsorted times, repeated dyads/part IDs, invalid selections, explicit bounded comparisons");
}
fn music(cat: &Catalogue, space: &DyadSpace) {
    let stack = [0, 7, 2, 9, 4, 11, 6];
    let dyads: Vec<_> = stack.windows(2).map(|p| sorted([p[0], p[1]])).collect();
    for i in 0..4 {
        assert!(is_pure(cat, dyads[i], dyads[i + 2]));
    }
    let roles = [2, 3, 4, 5].map(|i| {
        if is_pure(cat, dyads[0], dyads[i]) {
            "pure"
        } else if expected(cat, dyads[0], dyads[i]).is_some() {
            "altered"
        } else {
            "outside"
        }
    });
    assert_eq!(roles, ["pure", "altered", "outside", "altered"]);
    let landmarks = DyadSequence::new([2, 3, 4, 5].map(|i| pc(dyads[i])));
    assert_eq!(landmarks.events().len(), 4);
    assert!(!landmarks.events().iter().any(|e| e.dyad.pcs() == dyads[1]));
    assert!(space
        .implied_chords(&landmarks)
        .iter()
        .all(|r| r.chord.is_none()));
    let alternate = space.at_stride(&landmarks, nz(2));
    assert_eq!(
        alternate.iter().map(|r| r.indices).collect::<Vec<_>>(),
        [[0, 2], [1, 3]]
    );
    assert!(alternate.iter().all(|r| r.is_pure()));
    let phrase = [0, 1, 3, 4, 5, 2];
    let events: Vec<_> = phrase
        .iter()
        .enumerate()
        .map(|(i, &d)| event(dyads[d], Some((i * 3) as u64..(i * 3 + 2) as u64), Some(0)))
        .collect();
    let exercise = DyadSequence::from_events(events).unwrap();
    let readings = space.within_gap(&exercise, usize::MAX);
    assert_eq!(readings.len(), 15);
    let pure_pairs: Vec<_> = readings
        .iter()
        .filter(|r| r.is_pure())
        .map(|r| r.indices.map(|i| i + 1))
        .collect();
    assert_eq!(pure_pairs, [[1, 6], [2, 3], [3, 5], [4, 6]]);
    for r in &readings {
        assert_eq!(
            r.chord,
            expected(
                cat,
                dyads[phrase[r.indices[0]]],
                dyads[phrase[r.indices[1]]]
            )
        );
        assert_eq!(r.overlap, Some(false));
    }
    // DA arrives after the C-G / E-B comparison, so it is still hypothetical there.
    let prior = space.connectors(&exercise, [0, 3]).unwrap();
    let da = prior.iter().find(|c| c.lineage.shared == dyads[2]).unwrap();
    assert!(da.between.is_empty());
    assert_eq!(da.lineage.pure_count(), 2);
    let arrived = DyadSequence::new([pc(dyads[0]), pc(dyads[2]), pc(dyads[4])]);
    let now = space.connectors(&arrived, [0, 2]).unwrap();
    assert_eq!(now[0].lineage.shared, dyads[2]);
    assert_eq!(now[0].between, [1]);
    // G-D is generated by the alternate stack frame, never inserted into landmarks.
    assert_eq!(
        space.reading_frames(&stack).unwrap()[1].pairs[0].dyad.pcs(),
        dyads[1]
    );
    println!("music: four finite pure windows; sextet roles {roles:?}; three failed adjacent and both alternating readings; all 15 exercise pairs and exact pure pairs {pure_pairs:?}; withheld/arrived DA and generated-only GD");
}
fn main() {
    let cat = raw_catalogue();
    let space = DyadSpace::new();
    generic();
    frames(&cat, &space);
    pairs_and_provenance(&cat, &space);
    temporal(&space);
    music(&cat, &space);
    println!("Arc03 independent oracle: PASS");
}
