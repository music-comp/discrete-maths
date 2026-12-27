use music_comp_discrete_maths::{
    fibre::Projection,
    graph::{CycleBasis, Graph},
    group::Permutation,
    transport::Connection,
};
use petgraph::{Undirected, algo::dijkstra, csr::Csr};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let triangle = Graph::new(3, &[(0, 1), (0, 2), (1, 2)])?;
    let mut direct: Csr<(), (), Undirected, usize> = Csr::with_nodes(3);
    for (a, b) in triangle.edges() {
        direct.add_edge(a, b, ());
    }
    for source in 0..3 {
        let distances = dijkstra(&direct, source, None, |_| 1usize);
        assert_eq!(
            triangle.distances_from(source)?,
            (0..3)
                .map(|i| distances.get(&i).copied())
                .collect::<Vec<_>>()
        );
    }
    let basis = CycleBasis::new(&triangle, Some(0))?;
    assert_eq!(basis.forest(), &[(0, 1), (0, 2)]);
    assert_eq!(basis.walk(0)?, vec![0, 1, 2, 0]);
    let one = basis.counts(0, &[1, 2, 0])?;
    let twice = basis.counts(0, &[1, 2, 0, 1, 2, 0])?;
    let reverse = basis.counts(0, &[2, 1, 0])?;
    assert_eq!(one, vec![1, -1, 1]);
    assert_eq!(twice, vec![2, -2, 2]);
    assert_eq!(reverse, vec![-1, 1, -1]);
    assert_eq!(basis.coordinates(&twice)?, vec![2]);
    assert_eq!(basis.reconstruct(&[2])?, twice);
    assert_eq!(basis.boundary(&twice)?, vec![0; 3]);
    assert_eq!(
        twice.iter().map(|x| x.rem_euclid(2)).collect::<Vec<_>>(),
        vec![0; 3]
    );
    println!(
        "Triangle: direct petgraph distances agree; integral generator {one:?}, repeated {twice:?}, reversed {reverse:?}; binary reduction loses the nonzero double loop"
    );

    let edge = Graph::new(2, &[(0, 1)])?;
    let projection = Projection::new(2, vec![0, 1])?;
    let connection = Connection::new(
        &edge,
        &projection,
        [
            (0, 1, Permutation::identity(1)),
            (1, 0, Permutation::identity(1)),
        ],
    )?;
    assert_eq!(connection.shortest_lift(0, 0, 1)?, Some(vec![0]));
    let actual = connection
        .shortest_lift_by(
            (0, 0u8),
            (0, 2u8),
            3,
            |_, k| *k <= 2,
            |_, k, _| k.checked_add(1),
        )?
        .ok_or("registered goal absent")?;
    assert_eq!(actual, vec![(0, 0), (1, 1), (0, 2)]);
    assert!(
        connection
            .shortest_lift_by(
                (0, 0u8),
                (0, 2u8),
                2,
                |_, k| *k <= 2,
                |_, k, _| k.checked_add(1)
            )
            .is_err()
    );
    println!(
        "Two-node payload witness: finite target has zero distance; full-key target requires two moves {actual:?}; exact/one-short budget distinguished"
    );
    Ok(())
}
