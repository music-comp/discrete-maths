use music_comp_discrete_maths::graph::Graph;
use music_comp_mt::oth::{DyadSpace, HeldDyadError, PcDyad};

fn main() {
    // On the shortest path 1 is mandatory, but 0–3–4–2 bypasses it.
    let g = Graph::new(6, &[(0, 1), (1, 2), (0, 3), (3, 4), (4, 2)]).unwrap();
    assert_eq!(g.separators_between(0, 2).unwrap(), Some(vec![]));
    assert_eq!(g.separators_between(0, 5).unwrap(), None);
    let small = g.induced_subgraph(&[5, 4, 2, 3, 0, 0]).unwrap();
    assert_eq!(small.parent_vertices(), [0, 2, 3, 4, 5]);
    assert_eq!(small.local_index(1), None);
    assert_eq!(
        small.graph().separators_between(0, 1).unwrap(),
        Some(vec![2, 3])
    );

    let space = DyadSpace::new();
    let [cg, da, b_fs, f_bb] = [[0, 7], [2, 9], [6, 11], [5, 10]].map(|p| PcDyad::new(p).unwrap());
    let held = space.holding(cg);
    assert_eq!(held.held(), cg);
    assert_eq!(held.partners().len(), 16);
    assert_eq!(
        held.shortest_paths(cg, da),
        Err(HeldDyadError::NotPartner(cg))
    );
    assert_eq!(held.shortest_paths(da, da).unwrap(), [vec![da]]);
    // A shortest-only way point. E-flat–A can be bypassed via B-flat.
    let [ea, eb_a] = [[4, 9], [3, 9]].map(|v| PcDyad::new(v).unwrap());
    assert_eq!(held.shortest_paths(da, ea).unwrap(), [vec![da, eb_a, ea]]);
    assert!(held.separators_between(da, ea).unwrap().is_empty());
    let around = [[2, 9], [2, 10], [3, 10], [4, 10], [4, 9]].map(|v| PcDyad::new(v).unwrap());
    assert!(!around.contains(&eb_a));
    for step in around.windows(2) {
        assert!(held.neighbours(step[0]).unwrap().contains(&step[1]));
    }
    let paths = held.shortest_paths(da, b_fs).unwrap();
    assert_eq!(paths.len(), 8);
    assert_eq!(held.separators_between(da, b_fs).unwrap(), [f_bb]);
    for route in &paths {
        assert_eq!(
            (route.len(), route[0], route[4], route[6]),
            (7, da, f_bb, b_fs)
        );
        for step in route.windows(2) {
            assert!(held.neighbours(step[0]).unwrap().contains(&step[1]));
            assert!(space.chord(cg, step[1]).is_some());
        }
    }
    let played = [[2, 9], [3, 9], [4, 9], [5, 9], [5, 10], [5, 11], [6, 11]];
    assert!(paths
        .iter()
        .any(|route| route.iter().map(|d| d.pcs()).eq(played)));
    println!("Route {:?}", [da.pcs(), eb_a.pcs(), ea.pcs()]);
    println!("Route {:?}", around.map(|d| d.pcs()));
    println!("Route {played:?}");
    println!("Eight routes over C–G. F–B♭ alone separates D–A from B–F♯.");
}
