//! Independent public-client composition probe: no assumed identity state or carrier labelling.
use music_comp_discrete_maths::{
    fibre::{FibreError, Projection, Torsor},
    group::{FiniteAction, Permutation, PermutationGroup},
};

type Label = [usize; 3];

fn product(a: Label, b: Label) -> Label {
    std::array::from_fn(|i| a[b[i]])
}

fn inverse(a: Label) -> Label {
    std::array::from_fn(|i| a.iter().position(|&x| x == i).unwrap())
}

fn source(a: Label) -> Permutation {
    Permutation::new(vec![a[0], a[1], a[2], 3]).unwrap()
}

fn action(group: &PermutationGroup, labels: &[Label]) -> FiniteAction {
    FiniteAction::new(group, labels.len(), |g| {
        let a = [g.images()[0], g.images()[1], g.images()[2]];
        Permutation::new(
            labels
                .iter()
                .map(|&x| labels.iter().position(|&y| y == product(a, x)).unwrap())
                .collect(),
        )
        .unwrap()
    })
    .unwrap()
}

fn main() {
    // The source degree is four, while the regular carrier has six points.
    // Identity is deliberately neither the first local point nor global ID zero.
    let labels = [
        [2, 1, 0],
        [1, 2, 0],
        [0, 2, 1],
        [2, 0, 1],
        [0, 1, 2],
        [1, 0, 2],
    ];
    let other_labels = [
        labels[3], labels[5], labels[0], labels[4], labels[1], labels[2],
    ];
    let group = PermutationGroup::new(4, &[source([1, 0, 2]), source([1, 2, 0])], 6).unwrap();
    assert_eq!(group.order(), 6);
    let projection = Projection::new(3, [1, 0, 2].repeat(6)).unwrap();
    let relabelled = Projection::new(3, [0, 2, 1].repeat(6)).unwrap();
    let first_action = action(&group, &labels);
    let other_action = action(&group, &other_labels);
    let torsor = Torsor::new(&projection, 0, &first_action).unwrap();
    let other = Torsor::new(&relabelled, 0, &other_action).unwrap();
    assert_eq!(torsor.states(), &[1, 4, 7, 10, 13, 16]);
    let other_id = |x| {
        let local = other_labels.iter().position(|&label| label == x).unwrap();
        other.states()[local]
    };
    let mut pairs = 0;
    let mut origins = 0;
    let mut order_traps = 0;
    for (i, &x) in labels.iter().enumerate() {
        let from = torsor.states()[i];
        for (j, &y) in labels.iter().enumerate() {
            let to = torsor.states()[j];
            let expected = source(product(y, inverse(x)));
            let movement = torsor.relative(from, to).unwrap();
            assert_eq!(movement, &expected);
            assert_eq!(movement.degree(), 4);
            assert_eq!(torsor.apply(from, movement).unwrap(), to);
            assert_eq!(other.relative(other_id(x), other_id(y)).unwrap(), movement);
            assert_eq!(other.apply(other_id(x), movement).unwrap(), other_id(y));
            pairs += 1;
            for &z in &labels {
                let origin = torsor.states()[labels.iter().position(|&v| v == z).unwrap()];
                let start = torsor.relative(origin, from).unwrap();
                let finish = torsor.relative(origin, to).unwrap();
                assert_eq!(start, &source(product(x, inverse(z))));
                assert_eq!(finish, &source(product(y, inverse(z))));
                assert_eq!(movement.compose(start).unwrap(), *finish);
                if start.compose(movement).unwrap() != *finish {
                    order_traps += 1;
                }
                origins += 1;
            }
        }
    }
    assert_eq!((pairs, origins), (36, 216));
    assert!(order_traps > 0);
    let foreign = Permutation::new(vec![0, 1, 3, 2]).unwrap();
    assert!(matches!(
        torsor.apply(1, &foreign),
        Err(FibreError::ForeignElement { .. })
    ));
    assert!(matches!(
        torsor.apply(0, &foreign),
        Err(FibreError::OutsideFibre { state: 0 })
    ));
    assert!(matches!(
        torsor.relative(usize::MAX, 0),
        Err(FibreError::OutsideFibre { state: usize::MAX })
    ));
    let sparse = Projection::new(usize::MAX, vec![usize::MAX - 1, 0]).unwrap();
    assert_eq!(sparse.fibre(usize::MAX - 1).unwrap(), &[0]);
    assert_eq!(sparse.fibre(1).unwrap(), &[]);
    assert!(matches!(
        sparse.first_section(),
        Err(FibreError::EmptyFibre { base: 1 })
    ));
    println!(
        "independent relabelled S3: {pairs} pairs, {origins} origins, {order_traps} reversed-order traps; source degree 4 retained on carrier 6; sparse boundary and foreign-element precedence passed"
    );
}
