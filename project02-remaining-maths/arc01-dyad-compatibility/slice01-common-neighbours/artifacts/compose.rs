use music_comp_discrete_maths::graph::Graph;
use music_comp_mt::{
    note::Pitch,
    oth::{Dyad, DyadPair, DyadSpace, PcDyad},
};
use std::collections::BTreeSet;

fn oriented(d: PcDyad) -> Dyad {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
    ];
    let [a, b] = d
        .pcs()
        .map(|pc| Pitch::try_parse(NAMES[usize::from(pc)]).unwrap());
    Dyad::from_pitch_order([a, b]).unwrap()
}
fn main() {
    let s = DyadSpace::new();
    let ds = s.dyads();
    let edges: Vec<_> = ds
        .iter()
        .enumerate()
        .flat_map(|(i, &a)| {
            ds.iter()
                .enumerate()
                .filter_map(move |(j, &b)| (i < j && s.chord(a, b).is_some()).then_some((i, j)))
        })
        .collect();
    assert_eq!((ds.len(), edges.len()), (30, 228));
    let g = Graph::new(ds.len(), &edges).unwrap();
    let mut queries = 0;
    let mut records = 0;
    for (i, &a) in ds.iter().enumerate() {
        let mut legacy_parents: Vec<_> = oriented(a)
            .parents()
            .into_iter()
            .map(|p| p.stack().to_pc_chord())
            .collect();
        let mut direct_parents: Vec<_> = s
            .neighbours(a)
            .into_iter()
            .map(|b| s.chord(a, b).unwrap())
            .collect();
        legacy_parents.sort_by_key(|c| c.pcs());
        direct_parents.sort_by_key(|c| c.pcs());
        assert_eq!(legacy_parents, direct_parents);
        for (j, &b) in ds.iter().enumerate() {
            let common = s.common_neighbours(a, b);
            assert_eq!(
                common,
                g.common_neighbors(i, j)
                    .unwrap()
                    .into_iter()
                    .map(|k| ds[k])
                    .collect::<Vec<_>>()
            );
            if a.pcs().iter().any(|pc| b.pcs().contains(pc)) {
                continue;
            }
            let lineages = DyadPair::new(oriented(a), oriented(b)).unwrap().lineages();
            assert_eq!(
                lineages.iter().map(|l| l.shared).collect::<BTreeSet<_>>(),
                common.iter().map(|d| d.pcs()).collect()
            );
            assert_eq!(lineages.len(), common.len());
            for l in &lineages {
                let bridge = PcDyad::new(l.shared).unwrap();
                assert_eq!(s.chord(a, bridge), Some(l.parents[0].stack().to_pc_chord()));
                assert_eq!(s.chord(b, bridge), Some(l.parents[1].stack().to_pc_chord()));
            }
            assert!(lineages.windows(2).all(|w| (
                std::cmp::Reverse(w[0].pure_count()),
                w[0].shared
            ) <= (
                std::cmp::Reverse(w[1].pure_count()),
                w[1].shared
            )));
            queries += 1;
            records += lineages.len();
        }
    }
    assert_eq!((queries, records), (630, 4260));
    let pair: DyadPair = "C[5]|E[5]".parse().unwrap();
    let ranked = pair.lineages();
    assert_eq!(ranked.len(), 7);
    assert_eq!(ranked[0].shared, [2, 9]);
    assert_eq!(ranked[0].pure_count(), 2);
    assert!(ranked[1..].iter().all(|l| l.pure_count() == 0));
    println!("PASS: 30 vertices / 228 labels; 900 provider-public intersections; 30 parent families; {queries} ordered disjoint queries / {records} ranked lineages.");
    println!(
        "C–G / E–B: 7 connectors; D–A uniquely supplies {} and {}.",
        ranked[0].parents[0], ranked[0].parents[1]
    );
}
