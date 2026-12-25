use music_comp_discrete_maths::graph::Graph;
fn main() {
    let mut graphs = 0usize;
    let mut queries = 0usize;
    for n in 0..=5 {
        let possible: Vec<_> = (0..n)
            .flat_map(|a| ((a + 1)..n).map(move |b| (a, b)))
            .collect();
        for mask in 0u32..(1 << possible.len()) {
            let edges: Vec<_> = possible
                .iter()
                .enumerate()
                .filter_map(|(i, &e)| (mask & (1 << i) != 0).then_some(e))
                .collect();
            let mut noisy = Vec::new();
            for &(a, b) in edges.iter().rev() {
                noisy.extend([(b, a), (a, b), (b, a)]);
            }
            let graph = Graph::new(n, &noisy).unwrap();
            let mut adjacency = [[false; 5]; 5];
            for &(a, b) in &edges {
                adjacency[a][b] = true;
                adjacency[b][a] = true;
            }
            for a in (0..=n).chain([usize::MAX]) {
                for b in (0..=n).chain([usize::MAX]) {
                    let expected = (a < n && b < n).then(|| {
                        (0..n)
                            .filter(|&v| adjacency[a][v] && adjacency[b][v])
                            .collect::<Vec<_>>()
                    });
                    assert_eq!(
                        graph.common_neighbors(a, b),
                        expected,
                        "n={n},mask={mask},a={a},b={b}"
                    );
                    queries += 1;
                }
            }
            graphs += 1;
        }
    }
    println!("PASS {graphs} simple graphs, {queries} endpoint queries with noisy duplicate/reversed edges");
}
