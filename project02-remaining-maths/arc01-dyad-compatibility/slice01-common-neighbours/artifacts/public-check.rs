use music_comp_mt::{
    note::Pitch,
    oth::{Dyad, DyadPair, DyadSpace, OthSymbol, PcDyad, SymbolError},
    quintal::{PcChord, PcStack, QuintalError, StackKind},
};
use std::collections::{BTreeMap, BTreeSet};
fn selected(pcs: [u8; 4]) -> Option<[u8; 4]> {
    for &a in &pcs {
        for &b in &pcs {
            if b == a {
                continue;
            }
            for &c in &pcs {
                if c == a || c == b {
                    continue;
                }
                for &d in &pcs {
                    if d == a || d == b || d == c {
                        continue;
                    }
                    let order = [a, b, c, d];
                    if order
                        .windows(2)
                        .all(|w| (6..=8).contains(&((w[1] + 12 - w[0]) % 12)))
                    {
                        return Some(order);
                    }
                }
            }
        }
    }
    None
}
fn pure(s: OthSymbol) -> bool {
    matches!(s.stack().intervals_upward_mod12(), [7, 7, 7] | [5, 5, 5])
}
fn main() {
    for a in 0..=u8::MAX {
        for b in 0..=u8::MAX {
            let expected = if a > 11 {
                Err(SymbolError::Voice(QuintalError::PitchClassOutOfRange(a)))
            } else if b > 11 {
                Err(SymbolError::Voice(QuintalError::PitchClassOutOfRange(b)))
            } else if a == b {
                Err(SymbolError::Voice(QuintalError::DuplicatePitchClasses))
            } else {
                let gap = a.abs_diff(b);
                if !(4..=8).contains(&gap) {
                    Err(SymbolError::DyadStep(gap))
                } else {
                    Ok([a.min(b), a.max(b)])
                }
            };
            assert_eq!(
                PcDyad::new([a, b]).map(PcDyad::pcs),
                expected,
                "input={a},{b}"
            );
        }
    }
    let mut edges = BTreeMap::new();
    let mut vertices = BTreeSet::new();
    let mut catalogue = BTreeSet::new();
    for a in 0..12 {
        for b in a + 1..12 {
            for c in b + 1..12 {
                for d in c + 1..12 {
                    let pcs = [a, b, c, d];
                    if let Some(order) = selected(pcs) {
                        catalogue.insert(pcs);
                        let s = OthSymbol::from(PcStack::new(StackKind::Quintal, order).unwrap());
                        let x = PcDyad::new([a, c]).unwrap();
                        let y = PcDyad::new([b, d]).unwrap();
                        assert!(edges.insert((x, y), s).is_none());
                        assert!(edges.insert((y, x), s).is_none());
                        vertices.extend([x, y]);
                    }
                }
            }
        }
    }
    let v: Vec<_> = vertices.into_iter().collect();
    let space = DyadSpace::new();
    let default = DyadSpace::default();
    assert_eq!(space.dyads(), v);
    assert_eq!(default.dyads(), v);
    assert_eq!(v.len(), 30);
    assert_eq!(edges.len(), 456);
    assert_eq!(catalogue.len(), 228);
    let mut partition = [0usize; 3];
    let mut ordered_disjoint = 0;
    let mut total_lineages = 0;
    for &x in &v {
        let expected_neighbours: Vec<_> = v
            .iter()
            .copied()
            .filter(|&y| edges.contains_key(&(x, y)))
            .collect();
        assert_eq!(space.neighbours(x), expected_neighbours);
        for &y in &v {
            let expected_chord = edges.get(&(x, y)).map(|s| s.stack().to_pc_chord());
            assert_eq!(space.chord(x, y), expected_chord, "chord {x:?},{y:?}");
            let expected_common: Vec<_> = v
                .iter()
                .copied()
                .filter(|&z| edges.contains_key(&(x, z)) && edges.contains_key(&(y, z)))
                .collect();
            assert_eq!(
                space.common_neighbours(x, y),
                expected_common,
                "common {x:?},{y:?}"
            );
            let [a, b] = x.pcs();
            let [c, d] = y.pcs();
            if a == c || a == d || b == c || b == d {
                continue;
            }
            ordered_disjoint += 1;
            let pair = DyadPair::from_pitch_order([a, b, c, d].map(Pitch::from_u8)).unwrap();
            let mut expected_lineages: Vec<_> = expected_common
                .iter()
                .map(|&z| (z.pcs(), [edges[&(x, z)], edges[&(y, z)]]))
                .collect();
            expected_lineages
                .sort_by_key(|(_, ss)| std::cmp::Reverse(ss.iter().filter(|s| pure(**s)).count()));
            assert_eq!(
                pair.lineages()
                    .iter()
                    .map(|p| (p.shared, p.parents))
                    .collect::<Vec<_>>(),
                expected_lineages
            );
            total_lineages += expected_lineages.len();
            if x < y {
                let union = PcChord::new([a, b, c, d]).unwrap();
                partition[if expected_chord.is_some() {
                    0
                } else if catalogue.contains(&union.pcs()) {
                    1
                } else {
                    2
                }] += 1;
            }
        }
    }
    assert_eq!(partition, [228, 48, 39]);
    assert_eq!(ordered_disjoint, 630);
    assert_eq!(total_lineages, 4260);
    for root in 0..12 {
        for suffix in ["4 b2", "4", "4 #2", "5 b2", "5", "5 #2"] {
            let dyad: Dyad = format!("{}[{suffix}]", Pitch::from_u8(root))
                .parse()
                .unwrap();
            let x = PcDyad::from(dyad);
            let mut pcs = dyad.pitches().map(|p| p.as_u8());
            pcs.sort_unstable();
            assert_eq!(x.pcs(), pcs);
            let mut expected: Vec<_> = v
                .iter()
                .filter_map(|&z| edges.get(&(x, z)))
                .copied()
                .collect();
            expected.sort_by_key(|s| !pure(*s));
            assert_eq!(dyad.parents(), expected);
        }
    }
    let x = PcDyad::new([0, 7]).unwrap();
    let y = PcDyad::new([4, 11]).unwrap();
    assert_eq!(space.common_neighbours(x, y).len(), 7);
    assert_eq!(space.chord(x, y), None);
    let pair: DyadPair = "C[5]|E[5]".parse().unwrap();
    let paths = pair.lineages();
    assert_eq!(paths[0].shared, [2, 9]);
    assert_eq!(paths[0].pure_count(), 2);
    println!("PASS 65,536 constructor inputs; 900 ordered graph pairs; 72 oriented parents; partition {partition:?}; {ordered_disjoint} disjoint queries and {total_lineages} exact ranked lineages");
}
