use music_comp_mt::oth::{DyadSpace, PcDyad};
use std::collections::{BTreeMap, BTreeSet};

fn image(d: PcDyad, sign: i16, shift: i16) -> PcDyad {
    let pcs = d
        .pcs()
        .map(|x| (sign * i16::from(x) + shift).rem_euclid(12) as u8);
    PcDyad::new(pcs).unwrap()
}

fn main() {
    let space = DyadSpace::new();
    let mut data = BTreeMap::new();
    let mut count = 0;
    let mut shortest_only = 0;
    let mut separated = 0;
    let mut example = None;
    let cg = PcDyad::new([0, 7]).unwrap();
    for &h in space.dyads() {
        let view = space.holding(h);
        for &x in &space.neighbours(h) {
            for &y in &space.neighbours(h) {
                let routes = view.shortest_paths(x, y).unwrap();
                let cuts = view.separators_between(x, y).unwrap();
                let all_shortest: BTreeSet<_> = routes[0]
                    .iter()
                    .copied()
                    .filter(|v| *v != x && *v != y && routes.iter().all(|p| p.contains(v)))
                    .collect();
                let separators: BTreeSet<_> = cuts.iter().copied().collect();
                assert_eq!(cuts.len(), separators.len());
                assert!(separators.is_subset(&all_shortest));
                if !cuts.is_empty() {
                    separated += 1;
                }
                if all_shortest != separators {
                    shortest_only += 1;
                    if h == cg && x.pcs() == [2, 9] && cuts.is_empty() && example.is_none() {
                        example = Some((y, routes.clone(), all_shortest));
                    }
                }
                let distinct: BTreeSet<_> = routes.iter().cloned().collect();
                assert_eq!(distinct.len(), routes.len());
                assert!(data.insert((h, x, y), (distinct, separators)).is_none());
            }
        }
    }
    assert_eq!(data.len(), 7044);
    for (&(h, x, y), (paths, cuts)) in &data {
        for sign in [1, -1] {
            for shift in 0..12 {
                let map = |&v: &PcDyad| image(v, sign, shift);
                let key = (map(&h), map(&x), map(&y));
                let (other_paths, other_cuts) = &data[&key];
                assert_eq!(paths.len(), other_paths.len());
                for path in paths {
                    let mapped: Vec<_> = path.iter().map(map).collect();
                    assert!(other_paths.contains(&mapped));
                }
                assert_eq!(cuts.len(), other_cuts.len());
                assert!(cuts.iter().map(map).all(|v| other_cuts.contains(&v)));
                count += 1;
            }
        }
    }
    assert_eq!(count, 169056);
    println!("{} ordered queries, {count} T/I comparisons", data.len());
    println!("{separated} have internal separators, {shortest_only} have additional shortest-only vertices");
    println!("C–G held from D–A, illustrative shortest-only case {example:?}");
}
