use music_comp_discrete_maths::graph::Graph;
use music_comp_mt::quintal::{enumerate_all, is_adjacent};
use std::collections::{BTreeMap, BTreeSet};
fn main() {
    let mut by = BTreeMap::new();
    for chord in enumerate_all() {
        let [u, v, w, x] = chord.pcs();
        for (h, y) in [([u, w], [v, x]), ([v, x], [u, w])] {
            by.entry(h).or_insert_with(Vec::new).push((y, chord));
        }
    }
    let mut totals = BTreeMap::new();
    let mut all_edges = BTreeSet::new();
    for (h, mut pairs) in by {
        pairs.sort();
        let g = Graph::from_predicate(pairs.len(), |i, j| is_adjacent(&pairs[i].1, &pairs[j].1));
        let d = h[1] - h[0];
        *totals
            .entry((
                d.min(12 - d),
                g.vertex_count(),
                g.edge_count(),
                g.is_connected(),
                g.diameter(),
            ))
            .or_insert(0) += 1;
        for (i, j) in g.edges() {
            let mut l = [pairs[i].1.pcs(), pairs[j].1.pcs()];
            l.sort();
            assert!(all_edges.insert(l));
        }
        if h == [0, 7] {
            let start = pairs.iter().position(|p| p.0 == [2, 9]).unwrap();
            println!(
                "C G, partners & distances from D A: {:?}",
                pairs
                    .iter()
                    .map(|p| p.0)
                    .zip(g.distances_from(start).unwrap())
                    .collect::<Vec<_>>()
            );
            let target = pairs.iter().position(|p| p.0 == [6, 11]).unwrap();
            let all = g.shortest_paths(start, target).unwrap();
            for path in &all {
                println!("{:?}", path.iter().map(|&i| pairs[i].0).collect::<Vec<_>>());
            }
            println!(
                "total {} mandatory {:?}",
                all.len(),
                all[0]
                    .iter()
                    .filter(|i| all.iter().all(|p| p.contains(i)))
                    .map(|&i| pairs[i].0)
                    .collect::<Vec<_>>()
            );
            for i in 0..pairs.len() {
                let minus = Graph::from_predicate(pairs.len(), |a, b| {
                    a != i && b != i && is_adjacent(&pairs[a].1, &pairs[b].1)
                });
                if minus.distance(start, target).unwrap().is_none() {
                    println!("mandatory for connectivity {:?}", pairs[i].0);
                }
            }
        }
    }
    println!("{totals:?} unique edges {}", all_edges.len());
}
