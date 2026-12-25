//! Public exercise client for both unpacked libraries. Times are beats at 60 bpm.
use music_comp_discrete_maths::{
    cyclic::index_orbits,
    sequence::{finite_groups, pairs_within, strided_pairs},
};
use music_comp_mt::oth::{DyadEvent, DyadSequence, DyadSpace, PcDyad};
use std::num::NonZeroUsize;

fn dyad(pcs: [u8; 2]) -> PcDyad {
    PcDyad::new(pcs).unwrap()
}

fn main() {
    let two = NonZeroUsize::new(2).unwrap();
    let offset = finite_groups(7, two, 1);
    assert_eq!(offset.leading, 0..1);
    assert_eq!(offset.groups, [1..3, 3..5, 5..7]);
    assert_eq!(offset.trailing, 7..7);
    assert_eq!(strided_pairs(4, two).collect::<Vec<_>>(), [[0, 2], [1, 3]]);
    assert_eq!(pairs_within(6, usize::MAX).count(), 15);
    assert_eq!(
        index_orbits(12, 2),
        [vec![0, 2, 4, 6, 8, 10], vec![1, 3, 5, 7, 9, 11]]
    );
    let space = DyadSpace::default();
    let notes = [0, 7, 2, 9, 4, 11, 6];
    let frames = space.reading_frames(&notes).unwrap();
    assert_eq!(frames.len(), 2);
    for (i, f) in frames.iter().enumerate() {
        assert_eq!(f.leftovers, [6 * (1 - i)]);
        assert_eq!(f.chords.len(), 2);
        for (j, c) in f.chords.iter().enumerate() {
            let k = i + 2 * j;
            let mut expected = [notes[k], notes[k + 1], notes[k + 2], notes[k + 3]];
            expected.sort();
            assert_eq!(c.unwrap().pcs(), expected);
            assert_eq!(f.pairs[j].indices, [k, k + 1]);
        }
    }
    for g in [5, 7] {
        for root in 0..12 {
            let cycle: Vec<u8> = (0..12).map(|n| (root + g * n) % 12).collect();
            let cyclic = space.cyclic_reading_frames(&cycle).unwrap();
            assert_eq!(cyclic.len(), 2);
            for f in cyclic {
                assert_eq!(f.pairs.len(), 6);
                assert!(f.leftovers.is_empty());
                assert_eq!(f.chords.len(), 6);
                assert!(f.chords.iter().all(Option::is_some));
            }
        }
    }
    let [cg, gd, da, ae, eb, bfs] = [[0, 7], [7, 2], [2, 9], [9, 4], [4, 11], [11, 6]].map(dyad);
    let sequence = DyadSequence::new([da, ae, eb, bfs]);
    let adjacent = space.implied_chords(&sequence);
    assert_eq!(adjacent.len(), 3);
    assert!(adjacent
        .iter()
        .all(|r| r.chord.is_none() && r.overlap.is_none()));
    let alternate = space.at_stride(&sequence, two);
    assert_eq!(alternate.len(), 2);
    assert!(alternate.iter().all(|r| r.is_pure()));
    assert_eq!(alternate[0].chord, frames[0].chords[1]);
    assert_eq!(alternate[1].chord, frames[1].chords[1]);
    assert_eq!(frames[1].pairs[0].dyad, gd);
    assert!(sequence.events().iter().all(|e| e.dyad != gd));
    let notes = [[48u8, 55], [55, 62], [57, 64], [52, 59], [59, 66], [50, 57]];
    let dyads = notes.map(|p| dyad(p.map(|n| n % 12)));
    assert_eq!(dyads, [cg, gd, ae, eb, bfs, da]);
    let mut first = None;
    for (name, parts) in [("A", [0, 1, 2, 1, 2, 0]), ("B", [1, 1, 2, 0, 2, 0])] {
        let events = dyads.iter().enumerate().map(|(i, &d)| {
            let beat = i as u64 * 3;
            DyadEvent {
                dyad: d,
                part: Some(parts[i]),
                span: Some(beat..beat + 2),
            }
        });
        let phrase = DyadSequence::from_events(events).unwrap();
        let readings = space.within_gap(&phrase, usize::MAX);
        assert_eq!(readings.len(), 15);
        assert!(readings.iter().all(|r| r.overlap == Some(false)));
        let expected = [
            ([1, 2], "overlap"),
            ([1, 3], "altered"),
            ([1, 4], "outside"),
            ([1, 5], "altered"),
            ([1, 6], "pure"),
            ([2, 3], "pure"),
            ([2, 4], "altered"),
            ([2, 5], "outside"),
            ([2, 6], "overlap"),
            ([3, 4], "overlap"),
            ([3, 5], "pure"),
            ([3, 6], "overlap"),
            ([4, 5], "overlap"),
            ([4, 6], "pure"),
            ([5, 6], "altered"),
        ];
        for (row, (indices, kind)) in readings.iter().zip(expected) {
            assert_eq!(row.indices.map(|i| i + 1), indices);
            let [x, y] = row.dyads;
            assert_eq!([x, y], row.indices.map(|i| dyads[i]));
            let class = if row.is_pure() {
                "pure"
            } else if row.chord.is_some() {
                "altered"
            } else if x.pcs().iter().any(|n| y.pcs().contains(n)) {
                "overlap"
            } else {
                "outside"
            };
            assert_eq!(class, kind);
        }
        let pure: Vec<_> = readings
            .iter()
            .filter(|r| r.is_pure())
            .map(|r| r.indices.map(|i| i + 1))
            .collect();
        assert_eq!(pure, [[1, 6], [2, 3], [3, 5], [4, 6]]);
        let identities: Vec<_> = readings.iter().map(|r| (r.indices, r.chord)).collect();
        assert_eq!(first.get_or_insert(identities.clone()), &identities);
        let same: Vec<_> = readings
            .iter()
            .filter(|r| r.is_pure() && r.indices[1] == 5 && parts[r.indices[0]] == parts[5])
            .map(|r| r.indices[0] + 1)
            .collect();
        assert_eq!(same, [if name == "A" { 1 } else { 4 }]);
        let candidates = space.connectors(&phrase, [0, 3]).unwrap();
        assert_eq!(candidates.len(), 7);
        assert_eq!(candidates[0].lineage.shared, da.pcs());
        assert!(candidates[0].between.is_empty());
        println!("Take {name} matches final duo with bar {}", same[0]);
        for (i, e) in phrase.events().iter().enumerate() {
            let span = e.span.as_ref().unwrap();
            println!(
                "Score {name} {} {} {} {} {}",
                span.start,
                span.end,
                e.part.unwrap(),
                notes[i][0],
                notes[i][1]
            );
        }
    }
    let reprise = DyadSequence::new([cg, da, da, eb]);
    let connectors = space.connectors(&reprise, [0, 3]).unwrap();
    assert_eq!(connectors[0].lineage.shared, da.pcs());
    assert_eq!(connectors[0].between, [1, 2]);
    println!(
        "24 cyclic generators, four windows, two alternate readings and both exercises passed"
    );
}
