use music_comp_discrete_maths::graph::Graph;
use music_comp_mt::oth::{DyadPair, DyadSpace, PcDyad};

fn main() {
    let example = Graph::new(5, &[(0, 1), (0, 2), (1, 3), (2, 3)]).unwrap();
    assert_eq!(example.common_neighbors(1, 2), Some(vec![0, 3]));
    let space = DyadSpace::new();
    let [cg, da, eb] = [[0, 7], [2, 9], [4, 11]].map(|p| PcDyad::new(p).unwrap());
    let middle = space.common_neighbours(cg, eb);
    assert_eq!(middle.len(), 7);
    assert!(middle.contains(&da));
    assert_eq!(space.neighbours(cg).len(), 16);
    assert!(space.chord(cg, eb).is_none());
    assert_eq!(space.chord(cg, da).unwrap().pcs(), [0, 2, 7, 9]);
    assert_eq!(space.chord(da, eb).unwrap().pcs(), [2, 4, 9, 11]);
    let pair: DyadPair = "C[5]|E[5]".parse().unwrap();
    let ranked = pair.lineages();
    assert_eq!(ranked.len(), middle.len());
    assert_eq!(ranked[0].shared, da.pcs());
    assert_eq!(ranked[0].pure_count(), 2);
    assert!(ranked[1..].iter().all(|line| line.pure_count() == 0));
    for line in &ranked {
        let bridge = PcDyad::new(line.shared).unwrap();
        assert!(middle.contains(&bridge));
        for (end, parent) in [cg, eb].into_iter().zip(line.parents) {
            assert_eq!(space.chord(end, bridge), Some(parent.stack().to_pc_chord()));
        }
    }
    println!("C–G and E–B have {} connectors.", middle.len());
    println!(
        "D–A completes {} and {}.",
        ranked[0].parents[0], ranked[0].parents[1]
    );
}
