use music_comp_discrete_maths::graph::Graph;
use music_comp_mt::{
    note::Pitch,
    oth::{DyadPair, OthSymbol},
    quintal::enumerate_all,
};
use std::collections::{BTreeMap, BTreeSet};
fn main() {
    let chords = enumerate_all();
    let mut verts = BTreeSet::new();
    let mut parents = BTreeMap::new();
    for c in chords {
        let [a, b, c1, d] = c.pcs();
        let (s, t) = ([a, c1], [b, d]);
        verts.extend([s, t]);
        let parent = OthSymbol::from(c.quintal_stack().unwrap());
        assert!(parents.insert((s, t), parent).is_none());
        parents.insert((t, s), parent);
    }
    let es = parents
        .iter()
        .filter(|((s, t), _)| s < t)
        .map(|(&(s, t), p)| ([s, t], p.stack().to_pc_chord()))
        .collect::<Vec<_>>();
    let mut shared = 0;
    let mut adjacent = 0;
    let mut overlap = 0;
    for (i, (a, c)) in es.iter().enumerate() {
        for (b, d) in &es[..i] {
            let hit = a.iter().any(|v| b.contains(v));
            let edge = music_comp_mt::quintal::is_adjacent(c, d);
            shared += hit as usize;
            adjacent += edge as usize;
            overlap += (hit && edge) as usize;
        }
    }
    println!(
        "{} dyad edges, {} pairs of edges sharing a dyad, {} chord edges, {} both",
        es.len(),
        shared,
        adjacent,
        overlap
    );
    let v: Vec<_> = verts.into_iter().collect();
    let idx = |p| v.binary_search(&p).unwrap();
    let edges = parents
        .keys()
        .map(|&(a, b)| (idx(a), idx(b)))
        .collect::<Vec<_>>();
    let g = Graph::new(v.len(), &edges).unwrap();
    println!(
        "vertices {} edges {} degree {:?}",
        g.vertex_count(),
        g.edge_count(),
        g.degree_distribution()
    );
    let mut count = 0;
    let mut total = 0;
    let mut empty = 0;
    for (i, &x) in v.iter().enumerate() {
        for (j, &y) in v.iter().enumerate() {
            if x.iter().any(|p| y.contains(p)) {
                continue;
            }
            let pair =
                DyadPair::from_pitch_order([x[0], x[1], y[0], y[1]].map(Pitch::from_u8)).unwrap();
            let actual = pair.lineages();
            let mut calc = Vec::new();
            for [_, mid, to] in g.two_step_walks(i).unwrap() {
                if to != j {
                    continue;
                }
                let z = v[mid];
                let ps = [parents[&(x, z)], parents[&(y, z)]];
                let pure = ps
                    .iter()
                    .filter(|p| p.stack().intervals_upward_mod12() == [7, 7, 7])
                    .count();
                calc.push((z, ps, pure));
            }
            calc.sort_by_key(|p| (std::cmp::Reverse(p.2), p.0));
            let expected: Vec<_> = actual
                .iter()
                .map(|p| (p.shared, p.parents, p.pure_count()))
                .collect();
            assert_eq!(calc, expected);
            count += 1;
            total += calc.len();
            if calc.is_empty() {
                empty += 1;
            }
            if x == [4, 11] && y == [0, 7] {
                for (z, ps, pure) in calc {
                    println!("E B | C G via {z:?} -> {} and {} pure {pure}", ps[0], ps[1]);
                }
            }
        }
    }
    println!("pairs {count}, lineages {total}, no common neighbours {empty}");
}
