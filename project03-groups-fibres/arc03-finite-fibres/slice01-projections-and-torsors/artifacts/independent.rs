//! Independent public-API checks for Project03 Arc03 Slice01.
//! The implementation is supplied as a Cargo path dependency after pinning.
use music_comp_discrete_maths::fibre::{FibreError, Projection, Torsor};
use music_comp_discrete_maths::group::{FiniteAction, Permutation, PermutationGroup};

fn words(alphabet: usize, len: usize) -> Vec<Vec<usize>> {
    if len == 0 {
        return vec![vec![]];
    }
    let mut result = Vec::new();
    for prefix in words(alphabet, len - 1) {
        for digit in 0..alphabet {
            let mut next = prefix.clone();
            next.push(digit);
            result.push(next);
        }
    }
    result
}

fn projection_and_sections() -> (usize, usize) {
    let mut projections = 0;
    let mut sections = 0;
    for base_count in 0..=3 {
        for state_count in 0..=5 {
            for images in words(base_count, state_count) {
                let projection = Projection::new(base_count, images.clone()).unwrap();
                projections += 1;
                assert_eq!(projection.base_count(), base_count);
                assert_eq!(projection.state_count(), state_count);
                let mut expected = vec![Vec::new(); base_count];
                for (state, &base) in images.iter().enumerate() {
                    expected[base].push(state);
                    assert_eq!(projection.project(state).unwrap(), base);
                }
                for (base, fibre) in expected.iter().enumerate() {
                    assert_eq!(projection.fibre(base).unwrap(), fibre);
                }
                assert!(projection.project(state_count).is_err());
                assert!(projection.project(usize::MAX).is_err());
                assert!(projection.fibre(base_count).is_err());
                let first = projection.first_section();
                assert_eq!(first.is_ok(), expected.iter().all(|f| !f.is_empty()));
                if let Ok(first) = first {
                    let expected_first: Vec<_> = expected.iter().map(|f| f[0]).collect();
                    assert_eq!(first.states(), expected_first);
                    assert!(std::ptr::eq(first.projection(), &projection));
                }
                // Include state_count itself as an invalid global ID. Enumerate
                // candidate sections independently of the inverse-image API.
                for choice in words(state_count + 1, base_count) {
                    let valid = choice.iter().enumerate().all(|(base, &state)| {
                        images.get(state).is_some_and(|&actual| actual == base)
                    });
                    let actual = projection.section(&choice);
                    assert_eq!(actual.is_ok(), valid, "images={images:?} choice={choice:?}");
                    if let Ok(actual) = actual {
                        sections += 1;
                        assert_eq!(actual.states(), choice);
                        assert!(std::ptr::eq(actual.projection(), &projection));
                    }
                }
                assert!(projection.section(&vec![0; base_count + 1]).is_err());
            }
        }
    }
    for images in [vec![0], vec![usize::MAX]] {
        assert!(Projection::new(0, images).is_err());
    }
    assert!(Projection::new(2, vec![1, 2, 9]).is_err());
    let huge = Projection::new(usize::MAX, vec![usize::MAX - 1, 7, usize::MAX - 1]).unwrap();
    assert_eq!(huge.fibre(usize::MAX - 1).unwrap(), [0, 2]);
    assert_eq!(huge.fibre(7).unwrap(), [1]);
    assert!(huge.fibre(0).unwrap().is_empty());
    assert!(huge.fibre(usize::MAX).is_err());
    assert!(huge.first_section().is_err());
    assert!(huge.section(&[]).is_err());
    (projections, sections)
}

const S3: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

fn product(a: &[usize], b: &[usize]) -> Vec<usize> {
    b.iter().map(|&image| a[image]).collect()
}

fn inverse(a: &[usize]) -> Vec<usize> {
    let mut result = vec![0; a.len()];
    for (i, &image) in a.iter().enumerate() {
        result[image] = i;
    }
    result
}

fn index(element: &[usize]) -> usize {
    S3.iter().position(|p| p == element).unwrap()
}

fn nonabelian() -> usize {
    let group = PermutationGroup::new(
        3,
        &[
            Permutation::new(vec![1, 0, 2]).unwrap(),
            Permutation::new(vec![1, 2, 0]).unwrap(),
        ],
        6,
    )
    .unwrap();
    let action = FiniteAction::new(&group, 6, |element| {
        Permutation::new(
            S3.iter()
                .map(|point| index(&product(element.images(), point)))
                .collect(),
        )
        .unwrap()
    })
    .unwrap();
    let projection = Projection::new(3, vec![0, 1, 0, 2, 0, 1, 0, 2, 0, 1, 0]).unwrap();
    let ids = [0, 2, 4, 6, 8, 10];
    let torsor = Torsor::new(&projection, 0, &action).unwrap();
    let mut triples = 0;
    let mut reverse_traps = 0;
    let mut origin_traps = 0;
    for (x, &global_x) in ids.iter().enumerate() {
        for (y, &global_y) in ids.iter().enumerate() {
            let expected = product(&S3[y], &inverse(&S3[x]));
            let relative = torsor.relative(global_x, global_y).unwrap();
            assert_eq!(relative.images(), expected);
            assert_eq!(torsor.apply(global_x, relative).unwrap(), global_y);
            for (z, &global_z) in ids.iter().enumerate() {
                triples += 1;
                let yz = torsor.relative(global_y, global_z).unwrap();
                let xz = torsor.relative(global_x, global_z).unwrap();
                assert_eq!(xz.images(), product(yz.images(), relative.images()));
                if product(relative.images(), yz.images()) != xz.images() {
                    reverse_traps += 1;
                }
                // Coordinates of y from origin z are coordinates from x,
                // multiplied on the right by the motion z -> x.
                let zx = torsor.relative(global_z, global_x).unwrap();
                let zy = torsor.relative(global_z, global_y).unwrap();
                assert_eq!(zy.images(), product(relative.images(), zx.images()));
                if product(zx.images(), relative.images()) != zy.images() {
                    origin_traps += 1;
                }
                assert_eq!(torsor.apply(global_z, zy).unwrap(), global_y);
                assert_eq!(torsor.relative(global_x, global_y).unwrap(), relative);
                assert_eq!(xz.images(), product(&S3[z], &inverse(&S3[x])));
            }
        }
    }
    assert!(reverse_traps > 0 && origin_traps > 0);
    for invalid in [1, 3, 5, 7, 9, 11, usize::MAX] {
        assert!(torsor.relative(invalid, 0).is_err());
        assert!(torsor.relative(0, invalid).is_err());
        assert!(torsor.apply(invalid, &Permutation::identity(3)).is_err());
    }
    assert!(torsor.apply(0, &Permutation::identity(4)).is_err());
    // Relabel the local positions by a nontrivial fixed ordering and rebuild
    // the action. Source group labels must survive this carrier change.
    let order = [4, 1, 5, 0, 3, 2];
    let relabelled = FiniteAction::new(&group, 6, |element| {
        Permutation::new(
            order
                .iter()
                .map(|&old| {
                    let target = index(&product(element.images(), &S3[old]));
                    order.iter().position(|&n| n == target).unwrap()
                })
                .collect(),
        )
        .unwrap()
    })
    .unwrap();
    let other = Torsor::new(&projection, 0, &relabelled).unwrap();
    for (i, &old_i) in order.iter().enumerate() {
        for (j, &old_j) in order.iter().enumerate() {
            assert_eq!(
                other.relative(ids[i], ids[j]).unwrap(),
                torsor.relative(ids[old_i], ids[old_j]).unwrap()
            );
        }
    }
    triples
}

fn admission() {
    let c4 = PermutationGroup::new(4, &[Permutation::new(vec![1, 2, 3, 0]).unwrap()], 4).unwrap();
    let regular = FiniteAction::new(&c4, 4, Clone::clone).unwrap();
    let sparse = Projection::new(4, vec![1, 0, 1, 2, 1, 0, 1]).unwrap();
    assert!(Torsor::new(&sparse, 1, &regular).is_ok());
    assert!(Torsor::new(&sparse, 3, &regular).is_err());
    assert!(Torsor::new(&sparse, 4, &regular).is_err());
    assert!(Torsor::new(&sparse, 0, &regular).is_err());
    // C4 -> C2 retains four source elements and has a regular image but a
    // nontrivial kernel. It must not be admitted as a C4 torsor on two points.
    let quotient = FiniteAction::new(&c4, 2, |element| {
        let shift = element.images()[0] % 2;
        Permutation::new(vec![shift, 1 - shift]).unwrap()
    })
    .unwrap();
    assert_eq!(quotient.orbit(0).unwrap().len(), 2);
    assert_eq!(quotient.image_size(), 2);
    assert_eq!(quotient.group().order(), 4);
    assert!(Torsor::new(&sparse, 0, &quotient).is_err());
    let trivial_four = FiniteAction::new(&c4, 4, |_| Permutation::identity(4)).unwrap();
    assert!(Torsor::new(&sparse, 1, &trivial_four).is_err());
    let singleton_group = PermutationGroup::new(3, &[], 1).unwrap();
    let singleton_action =
        FiniteAction::new(&singleton_group, 1, |_| Permutation::identity(1)).unwrap();
    let singleton_projection = Projection::new(2, vec![0, 1, 0]).unwrap();
    let singleton = Torsor::new(&singleton_projection, 1, &singleton_action).unwrap();
    assert_eq!(singleton.relative(1, 1).unwrap(), &Permutation::identity(3));
    assert_eq!(singleton.apply(1, &Permutation::identity(3)).unwrap(), 1);
    // Same-degree nonmember must reject, even though it acts on a singleton.
    assert!(
        singleton
            .apply(1, &Permutation::new(vec![1, 0, 2]).unwrap())
            .is_err()
    );
    let empty_action =
        FiniteAction::new(&singleton_group, 0, |_| Permutation::identity(0)).unwrap();
    let empty_projection = Projection::new(1, vec![]).unwrap();
    assert!(Torsor::new(&empty_projection, 0, &empty_action).is_err());
}

fn main() {
    fn error_contract<T: std::error::Error + Send + Sync + 'static>() {}
    error_contract::<FibreError>();
    let (projections, sections) = projection_and_sections();
    let triples = nonabelian();
    admission();
    println!(
        "independent public API checks passed: {projections} projections, {sections} accepted sections, {triples} nonabelian triples; sparse usize::MAX and admission boundaries checked"
    );
}
