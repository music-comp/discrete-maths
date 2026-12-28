use music_comp_discrete_maths::group::{FiniteAction, GroupError, Permutation, PermutationGroup};
use std::collections::{BTreeMap, BTreeSet};

fn permutation(images: &[usize]) -> Permutation {
    Permutation::new(images.to_vec()).unwrap()
}

fn all_permutations(n: usize) -> Vec<Permutation> {
    fn visit(prefix: &mut Vec<usize>, n: usize, result: &mut Vec<Permutation>) {
        if prefix.len() == n {
            result.push(permutation(prefix));
            return;
        }
        for i in 0..n {
            if !prefix.contains(&i) {
                prefix.push(i);
                visit(prefix, n, result);
                prefix.pop();
            }
        }
    }
    let mut result = Vec::new();
    visit(&mut Vec::new(), n, &mut result);
    result
}

#[test]
fn permutation_laws_and_invalid_images() {
    for n in 0..=5 {
        let all = all_permutations(n);
        let identity = Permutation::identity(n);
        for a in &all {
            assert_eq!(a.compose(&a.inverse()).unwrap(), identity);
            assert_eq!(a.inverse().compose(a).unwrap(), identity);
            assert_eq!(a.apply(n), None);
            for b in &all {
                let product = a.compose(b).unwrap();
                assert!(all.contains(&product));
                for i in 0..n {
                    assert_eq!(product.apply(i), b.apply(i).and_then(|j| a.apply(j)));
                }
            }
        }
    }
    assert_eq!(
        Permutation::new(vec![0, 0]),
        Err(GroupError::DuplicateImage { image: 0 })
    );
    assert_eq!(
        Permutation::new(vec![2, 0]),
        Err(GroupError::ImageOutOfRange {
            index: 0,
            image: 2,
            degree: 2
        })
    );
    let a = permutation(&[1, 0, 2]);
    let b = permutation(&[1, 2, 0]);
    assert_eq!(a.compose(&b).unwrap().images(), [0, 2, 1]);
    assert_eq!(b.compose(&a).unwrap().images(), [2, 1, 0]);
    assert_eq!(
        a.compose(&Permutation::identity(2)),
        Err(GroupError::DegreeMismatch {
            expected: 3,
            actual: 2
        })
    );
}

fn symmetric_four() -> PermutationGroup {
    PermutationGroup::new(
        4,
        &[permutation(&[1, 2, 3, 0]), permutation(&[1, 0, 2, 3])],
        24,
    )
    .unwrap()
}

#[test]
fn bounded_closure_and_determinism() {
    assert!(matches!(
        PermutationGroup::new(usize::MAX, &[], 1),
        Err(GroupError::DegreeTooLarge { degree: usize::MAX })
    ));
    let identity = Permutation::identity(0);
    let trivial = PermutationGroup::new(0, &[], 1).unwrap();
    assert_eq!(trivial.elements(), [identity]);
    assert!(matches!(
        PermutationGroup::new(0, &[], 0),
        Err(GroupError::LimitExceeded { limit: 0 })
    ));
    assert!(matches!(
        PermutationGroup::new(3, &[Permutation::identity(2)], 10),
        Err(GroupError::DegreeMismatch {
            expected: 3,
            actual: 2
        })
    ));
    let generators = [permutation(&[1, 2, 3, 0]), permutation(&[1, 0, 2, 3])];
    assert!(matches!(
        PermutationGroup::new(4, &generators, 23),
        Err(GroupError::LimitExceeded { limit: 23 })
    ));
    let group = symmetric_four();
    let redundant = PermutationGroup::new(
        4,
        &[
            generators[0].clone(),
            generators[1].clone(),
            generators[0].clone(),
            Permutation::identity(4),
        ],
        24,
    )
    .unwrap();
    assert_eq!(group.order(), 24);
    assert_eq!(group.elements(), redundant.elements());
    for p in all_permutations(4) {
        assert!(group.contains(&p));
    }
    assert!(!group.contains(&Permutation::identity(3)));
    assert_eq!(group.elements()[0], Permutation::identity(4));
}

#[test]
fn action_validation_and_disconnected_queries() {
    let cycle = permutation(&[1, 2, 0]);
    let group = PermutationGroup::new(3, std::slice::from_ref(&cycle), 3).unwrap();
    assert!(matches!(
        FiniteAction::new(&group, 2, |_| Permutation::identity(3)),
        Err(GroupError::DegreeMismatch {
            expected: 2,
            actual: 3
        })
    ));
    assert!(matches!(
        FiniteAction::new(&group, 3, |_| cycle.clone()),
        Err(GroupError::IdentityViolation)
    ));
    // Assign the two nonidentity elements of C3 to distinct transpositions.
    // This fixes identity and is bijective onto the chosen three permutations,
    // but fails the multiplication law.
    let bad = |p: &Permutation| {
        if p == &cycle {
            permutation(&[1, 0, 2])
        } else if p == &cycle.inverse() {
            permutation(&[0, 2, 1])
        } else {
            Permutation::identity(3)
        }
    };
    assert!(matches!(
        FiniteAction::new(&group, 3, bad),
        Err(GroupError::MultiplicationViolation { .. })
    ));
    let mut calls = 0;
    let action = FiniteAction::new(&group, 4, |p| {
        calls += 1;
        let mut images = p.images().to_vec();
        images.push(3);
        permutation(&images)
    })
    .unwrap();
    assert_eq!(calls, 3);
    assert_eq!(action.orbit(0).unwrap(), [0, 1, 2]);
    assert_eq!(action.orbit(3).unwrap(), [3]);
    assert_eq!(action.stabilizer(3).unwrap().len(), 3);
    assert_eq!(action.witness(0, 3).unwrap(), None);
    assert_eq!(action.witness(0, 2).unwrap(), Some(&cycle.inverse()));
    assert_eq!(
        action.orbit(4),
        Err(GroupError::PointOutOfRange {
            point: 4,
            points: 4
        })
    );
    assert!(action.stabilizer(4).is_err());
    assert!(action.witness(0, 4).is_err());
    assert_eq!(action.induced(&Permutation::identity(2)), None);
    let empty = FiniteAction::new(&group, 0, |_| Permutation::identity(0)).unwrap();
    assert_eq!(empty.kernel().len(), 3);
    assert_eq!(empty.image_size(), 1);
    assert!(empty.orbit(0).is_err());
    assert!(empty.witness(0, 0).is_err());
}

#[test]
fn transporter_validation_order_and_borrowed_group_order() {
    let cycle = permutation(&[1, 2, 0]);
    let group = PermutationGroup::new(3, std::slice::from_ref(&cycle), 3).unwrap();
    let action = FiniteAction::new(&group, 4, |p| {
        let mut images = p.images().to_vec();
        images.push(3);
        permutation(&images)
    })
    .unwrap();
    for from in 0..4 {
        for to in 0..4 {
            let expected: Vec<_> = action
                .group()
                .elements()
                .iter()
                .filter(|g| action.induced(g).unwrap().apply(from) == Some(to))
                .collect();
            let actual: Vec<_> = action.transporters(from, to).unwrap().collect();
            assert_eq!(actual, expected);
            for (a, b) in actual.iter().zip(&expected) {
                assert!(std::ptr::eq(*a, *b));
            }
            match (action.witness(from, to).unwrap(), actual.first()) {
                (Some(a), Some(b)) => assert!(std::ptr::eq(a, *b)),
                (None, None) => {}
                _ => panic!("witness and transporter disagree"),
            }
            if from == to {
                assert_eq!(
                    actual.into_iter().cloned().collect::<Vec<_>>(),
                    action.stabilizer(from).unwrap()
                );
            }
        }
    }
    assert_eq!(action.transporters(0, 3).unwrap().count(), 0);
    for (from, to, point) in [(4, 5, 4), (5, 0, 5), (0, 4, 4), (3, 5, 5)] {
        let error = GroupError::PointOutOfRange { point, points: 4 };
        assert_eq!(action.transporters(from, to).err(), Some(error.clone()));
        assert_eq!(action.witness(from, to).err(), Some(error));
    }
    let empty = FiniteAction::new(&group, 0, |_| Permutation::identity(0)).unwrap();
    assert_eq!(
        empty.transporters(0, 1).err(),
        Some(GroupError::PointOutOfRange {
            point: 0,
            points: 0
        })
    );
    let trivial = PermutationGroup::new(0, &[], 1).unwrap();
    let singleton = FiniteAction::new(&trivial, 1, |_| Permutation::identity(1)).unwrap();
    let only = singleton.transporters(0, 0).unwrap().next().unwrap();
    assert!(std::ptr::eq(only, &singleton.group().elements()[0]));
    assert_eq!(singleton.transporters(0, 0).unwrap().count(), 1);
    let reverse = PermutationGroup::new(3, &[cycle.inverse(), cycle.clone()], 3).unwrap();
    let forward = PermutationGroup::new(3, &[cycle.clone(), cycle.inverse()], 3).unwrap();
    assert_ne!(reverse.elements(), forward.elements());
    for group in [reverse, forward] {
        let action = FiniteAction::new(&group, 3, |_| Permutation::identity(3)).unwrap();
        let actual: Vec<_> = action.transporters(0, 0).unwrap().collect();
        assert_eq!(actual, action.group().elements().iter().collect::<Vec<_>>());
        for (a, b) in actual.iter().zip(action.group().elements()) {
            assert!(std::ptr::eq(*a, b));
        }
    }
}

type Pairing = [[usize; 2]; 2];

fn canonical(mut pairs: Pairing) -> Pairing {
    for pair in &mut pairs {
        pair.sort_unstable();
    }
    pairs.sort_unstable();
    pairs
}

#[test]
fn all_dyad_pairings_retain_acting_elements() {
    let pairings = [[[0, 1], [2, 3]], [[0, 2], [1, 3]], [[0, 3], [1, 2]]];
    let group = symmetric_four();
    let action = FiniteAction::new(&group, 3, |p| {
        let images = pairings
            .iter()
            .map(|pairs| {
                let mapped = pairs.map(|pair| pair.map(|i| p.images()[i]));
                let mapped = canonical(mapped);
                pairings.iter().position(|&q| q == mapped).unwrap()
            })
            .collect();
        Permutation::new(images).unwrap()
    })
    .unwrap();
    assert_eq!(group.order(), 24);
    assert_eq!(action.image_size(), 6);
    assert_eq!(action.kernel().len(), 4);
    // A pairing is independently represented by the partner of each slot.
    let partners = [[1, 0, 3, 2], [2, 3, 0, 1], [3, 2, 1, 0]];
    let mut wrong_side_detected = false;
    for x in 0..3 {
        assert_eq!(action.orbit(x).unwrap(), [0, 1, 2]);
        assert_eq!(action.stabilizer(x).unwrap().len(), 8);
        for y in 0..3 {
            let expected: Vec<_> = action
                .group()
                .elements()
                .iter()
                .filter(|g| {
                    (0..4).all(|i| g.images()[partners[x][i]] == partners[y][g.images()[i]])
                })
                .collect();
            let actual: Vec<_> = action.transporters(x, y).unwrap().collect();
            assert_eq!(actual.len(), 8);
            assert_eq!(actual, expected);
            for (a, b) in actual.iter().zip(&expected) {
                assert!(std::ptr::eq(*a, *b));
            }
            let target: BTreeSet<_> = actual.iter().map(|g| (*g).clone()).collect();
            for w in &actual {
                let left: BTreeSet<_> = action
                    .stabilizer(x)
                    .unwrap()
                    .iter()
                    .map(|s| w.compose(s).unwrap())
                    .collect();
                let right: BTreeSet<_> = action
                    .stabilizer(y)
                    .unwrap()
                    .iter()
                    .map(|s| s.compose(w).unwrap())
                    .collect();
                assert_eq!(left, target);
                assert_eq!(right, target);
                let wrong: BTreeSet<_> = action
                    .stabilizer(x)
                    .unwrap()
                    .iter()
                    .map(|s| s.compose(w).unwrap())
                    .collect();
                wrong_side_detected |= wrong != target;
            }
            let witness = action.witness(x, y).unwrap().unwrap();
            assert!(group.contains(witness));
            assert_eq!(action.induced(witness).unwrap().apply(x), Some(y));
            let first = group
                .elements()
                .iter()
                .find(|g| action.induced(g).unwrap().apply(x) == Some(y));
            assert_eq!(Some(witness), first);
        }
    }
    assert!(wrong_side_detected);
    // Swapping slots 1 and 2 carries pairing 0 to 1. Swapping slots
    // 0 and 1 fixes pairing 0 but moves pairing 1 to pairing 2.
    let w = permutation(&[0, 2, 1, 3]);
    let s = permutation(&[1, 0, 2, 3]);
    let wrong = s.compose(&w).unwrap();
    assert!(action.transporters(0, 1).unwrap().any(|g| g == &w));
    assert!(action.stabilizer(0).unwrap().contains(&s));
    assert!(!action.transporters(0, 1).unwrap().any(|g| g == &wrong));
}

// Four pitches are reconstructed from the first three cyclic intervals.
const Q_SEEDS: [[usize; 3]; 14] = [
    [7, 7, 7],
    [7, 6, 7],
    [7, 8, 7],
    [6, 7, 6],
    [6, 8, 6],
    [8, 7, 8],
    [8, 6, 8],
    [7, 7, 6],
    [8, 7, 7],
    [8, 6, 7],
    [8, 7, 6],
    [7, 8, 8],
    [7, 8, 6],
    [6, 8, 8],
];

fn seed_set(steps: [usize; 3]) -> [usize; 4] {
    let mut pitches = [0; 4];
    for i in 0..3 {
        pitches[i + 1] = (pitches[i] + steps[i]) % 12;
    }
    pitches.sort_unstable();
    pitches
}

fn arithmetic_image(set: [usize; 4], shift: usize, reflection: bool) -> [usize; 4] {
    let mut image = set.map(|x| {
        if reflection {
            (shift + 12 - x) % 12
        } else {
            (x + shift) % 12
        }
    });
    image.sort_unstable();
    image
}

#[test]
fn complete_ti_catalogue_matches_direct_arithmetic() {
    let mut catalogue = BTreeSet::new();
    let mut sizes = BTreeMap::new();
    for seed in Q_SEEDS {
        let base = seed_set(seed);
        let mut orbit = BTreeSet::new();
        for shift in 0..12 {
            for reflection in [false, true] {
                orbit.insert(arithmetic_image(base, shift, reflection));
            }
        }
        *sizes.entry(orbit.len()).or_insert(0) += 1;
        for set in orbit {
            assert!(catalogue.insert(set), "seed orbits must be disjoint");
        }
    }
    assert_eq!(sizes, BTreeMap::from([(6, 2), (12, 6), (24, 6)]));
    let sets: Vec<_> = catalogue.into_iter().collect();
    assert_eq!(sets.len(), 228);
    let indices: BTreeMap<_, _> = sets
        .iter()
        .copied()
        .enumerate()
        .map(|(i, s)| (s, i))
        .collect();
    let plus_one = Permutation::new((0..12).map(|x| (x + 1) % 12).collect()).unwrap();
    let negate = Permutation::new((0..12).map(|x| (12 - x) % 12).collect()).unwrap();
    let group = PermutationGroup::new(12, &[plus_one, negate], 24).unwrap();
    assert_eq!(group.order(), 24);
    let action = FiniteAction::new(&group, sets.len(), |p| {
        let images = sets
            .iter()
            .map(|set| {
                let mut image = set.map(|x| p.images()[x]);
                image.sort_unstable();
                indices[&image]
            })
            .collect();
        Permutation::new(images).unwrap()
    })
    .unwrap();
    assert_eq!(action.image_size(), 24);
    assert_eq!(action.kernel().len(), 1);
    let mut checked = 0;
    for g in group.elements() {
        let shift = g.images()[0];
        let reflection = g.images()[1] == (shift + 11) % 12;
        for x in 0..12 {
            assert_eq!(
                g.images()[x],
                if reflection {
                    (shift + 12 - x) % 12
                } else {
                    (x + shift) % 12
                }
            );
        }
        for (i, &set) in sets.iter().enumerate() {
            let expected = arithmetic_image(set, shift, reflection);
            assert_eq!(
                action.induced(g).unwrap().apply(i),
                Some(indices[&expected])
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 5472);
    let mut multiplicities = BTreeMap::new();
    let mut orbit_representatives = BTreeSet::new();
    let mut total = 0;
    for (i, &set) in sets.iter().enumerate() {
        // Compute each image by arithmetic, independently of the action's
        // induced permutations. Keep the original group order and references.
        let images: Vec<_> = action
            .group()
            .elements()
            .iter()
            .map(|g| {
                let shift = g.images()[0];
                let reflection = g.images()[1] == (shift + 11) % 12;
                (g, arithmetic_image(set, shift, reflection))
            })
            .collect();
        for (j, &target) in sets.iter().enumerate() {
            let expected: Vec<_> = images
                .iter()
                .filter(|(_, image)| *image == target)
                .map(|(g, _)| *g)
                .collect();
            let actual: Vec<_> = action.transporters(i, j).unwrap().collect();
            assert_eq!(actual, expected, "source {i}, target {j}");
            for (a, b) in actual.iter().zip(&expected) {
                assert!(std::ptr::eq(*a, *b));
            }
            assert_eq!(action.witness(i, j).unwrap(), actual.first().copied());
            *multiplicities.entry(actual.len()).or_insert(0usize) += 1;
            total += actual.len();
        }
        let mut orbit = BTreeSet::new();
        let mut stabilizers = BTreeSet::new();
        for shift in 0..12 {
            for reflection in [false, true] {
                let image = arithmetic_image(set, shift, reflection);
                orbit.insert(indices[&image]);
                if image == set {
                    let images: Vec<_> = (0..12)
                        .map(|x| {
                            if reflection {
                                (shift + 12 - x) % 12
                            } else {
                                (x + shift) % 12
                            }
                        })
                        .collect();
                    stabilizers.insert(Permutation::new(images).unwrap());
                }
            }
        }
        orbit_representatives.insert(*orbit.first().unwrap());
        assert_eq!(
            action.orbit(i).unwrap(),
            orbit.into_iter().collect::<Vec<_>>()
        );
        assert_eq!(
            action
                .stabilizer(i)
                .unwrap()
                .into_iter()
                .collect::<BTreeSet<_>>(),
            stabilizers
        );
    }
    assert_eq!(
        multiplicities,
        BTreeMap::from([(0, 47_592), (1, 3_456), (2, 864), (4, 72)])
    );
    assert_eq!(total, 5_472);
    assert_eq!(orbit_representatives.len(), 14);
    let c_g_d_a = [0, 2, 7, 9];
    let i9 = Permutation::new((0..12).map(|x| (9 + 12 - x) % 12).collect()).unwrap();
    let index = indices[&c_g_d_a];
    assert_eq!(
        action
            .transporters(index, index)
            .unwrap()
            .cloned()
            .collect::<Vec<_>>(),
        [Permutation::identity(12), i9.clone()]
    );
    assert_eq!(action.induced(&i9).unwrap().apply(index), Some(index));
    assert_eq!([0, 7, 2, 9].map(|x| i9.images()[x]), [9, 2, 7, 0]);
}
