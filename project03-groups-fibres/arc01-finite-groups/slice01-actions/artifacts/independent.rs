//! Independent finite-action oracles. Prepared before the candidate is pinned.
//! Raw vector composition is the oracle; production composition is never used
//! to decide whether an assignment is an action or a returned result is correct.

use music_comp_discrete_maths::group::{FiniteAction, GroupError, Permutation, PermutationGroup};
use std::collections::{BTreeMap, BTreeSet};

fn raw_product(left: &[usize], right: &[usize]) -> Vec<usize> {
    right.iter().map(|&image| left[image]).collect()
}

fn raw_inverse(images: &[usize]) -> Vec<usize> {
    let mut result = vec![0; images.len()];
    for (point, &image) in images.iter().enumerate() {
        result[image] = point;
    }
    result
}

fn raw_permutations(degree: usize) -> Vec<Vec<usize>> {
    fn extend(prefix: &mut Vec<usize>, degree: usize, output: &mut Vec<Vec<usize>>) {
        if prefix.len() == degree {
            output.push(prefix.clone());
            return;
        }
        for image in 0..degree {
            if !prefix.contains(&image) {
                prefix.push(image);
                extend(prefix, degree, output);
                prefix.pop();
            }
        }
    }
    let mut output = Vec::new();
    extend(&mut Vec::new(), degree, &mut output);
    output
}

fn checked(images: &[usize]) -> Permutation {
    Permutation::new(images.to_vec()).expect("oracle supplied a valid permutation")
}

fn raw_closure(degree: usize, generators: &[Vec<usize>]) -> BTreeSet<Vec<usize>> {
    let identity: Vec<usize> = (0..degree).collect();
    let mut found = BTreeSet::from([identity]);
    loop {
        let previous = found.clone();
        for element in &previous {
            for generator in generators {
                found.insert(raw_product(generator, element));
            }
        }
        if found == previous {
            return found;
        }
    }
}

fn element_set(elements: &[Permutation]) -> BTreeSet<Vec<usize>> {
    elements
        .iter()
        .map(|element| element.images().to_vec())
        .collect()
}

fn symmetric_three() -> PermutationGroup {
    PermutationGroup::new(3, &[checked(&[1, 2, 0]), checked(&[1, 0, 2])], 6)
        .expect("S3 is generated within the exact six-element bound")
}

#[test]
fn exhaustive_permutation_laws_and_invalid_images() {
    for degree in 0..=5 {
        let identity: Vec<usize> = (0..degree).collect();
        let permutations = raw_permutations(degree);
        assert_eq!(Permutation::identity(degree).images(), identity);
        for left in &permutations {
            let p = checked(left);
            assert_eq!(p.degree(), degree);
            assert_eq!(p.inverse().images(), raw_inverse(left));
            assert_eq!(p.apply(degree), None);
            assert_eq!(p.apply(usize::MAX), None);
            for (point, &expected) in left.iter().enumerate() {
                assert_eq!(p.apply(point), Some(expected));
            }
            for right in &permutations {
                assert_eq!(
                    p.compose(&checked(right)).unwrap().images(),
                    raw_product(left, right)
                );
            }
        }
    }
    for degree in 1..=4_usize {
        let radix = degree + 1;
        for mut encoded in 0..radix.pow(degree as u32) {
            let mut images = vec![0; degree];
            for image in &mut images {
                *image = encoded % radix;
                encoded /= radix;
            }
            let in_range = images.iter().all(|&image| image < degree);
            let distinct = images.iter().copied().collect::<BTreeSet<_>>().len() == degree;
            assert_eq!(
                Permutation::new(images.clone()).is_ok(),
                in_range && distinct,
                "{images:?}"
            );
        }
    }
    assert!(matches!(
        Permutation::new(vec![usize::MAX]),
        Err(GroupError::ImageOutOfRange { .. })
    ));
    assert!(matches!(
        Permutation::new(vec![0, 0]),
        Err(GroupError::DuplicateImage { .. })
    ));
    assert!(matches!(
        checked(&[0]).compose(&checked(&[])),
        Err(GroupError::DegreeMismatch { .. })
    ));
    assert!(matches!(
        checked(&[]).compose(&checked(&[0])),
        Err(GroupError::DegreeMismatch { .. })
    ));
}

#[test]
fn all_s3_generator_subsets_and_capacity_boundaries() {
    let universe = raw_permutations(3);
    let mut subgroup_sets = BTreeSet::new();
    for subset in 0..(1_usize << universe.len()) {
        let generators: Vec<Vec<usize>> = universe
            .iter()
            .enumerate()
            .filter(|(index, _)| subset & (1 << index) != 0)
            .map(|(_, images)| images.clone())
            .collect();
        let expected = raw_closure(3, &generators);
        subgroup_sets.insert(expected.clone());
        let checked_generators: Vec<Permutation> =
            generators.iter().map(|images| checked(images)).collect();
        for limit in 0..=7 {
            match PermutationGroup::new(3, &checked_generators, limit) {
                Ok(group) => {
                    assert!(
                        limit >= expected.len(),
                        "accepted incomplete closure at {limit}"
                    );
                    assert_eq!(group.degree(), 3);
                    assert_eq!(group.order(), expected.len());
                    assert_eq!(element_set(group.elements()), expected);
                    for element in &universe {
                        assert_eq!(
                            group.contains(&checked(element)),
                            expected.contains(element)
                        );
                    }
                    assert!(!group.contains(&checked(&[0])));
                }
                Err(error) => {
                    assert!(
                        limit < expected.len(),
                        "rejected complete closure: {error:?}"
                    );
                    assert!(
                        matches!(error, GroupError::LimitExceeded { limit: actual } if actual == limit)
                    );
                }
            }
        }
        let unbounded_hint = PermutationGroup::new(3, &checked_generators, usize::MAX).unwrap();
        assert_eq!(element_set(unbounded_hint.elements()), expected);
        let mut redundant = checked_generators.clone();
        redundant.extend_from_slice(&checked_generators);
        redundant.push(Permutation::identity(3));
        let first = PermutationGroup::new(3, &redundant, expected.len()).unwrap();
        let second = PermutationGroup::new(3, &redundant, expected.len()).unwrap();
        assert_eq!(first.elements(), second.elements());
        assert_eq!(element_set(first.elements()), expected);
    }
    assert_eq!(subgroup_sets.len(), 6);
    for degree in [0, 1, 5] {
        assert!(matches!(
            PermutationGroup::new(degree, &[], 0),
            Err(GroupError::LimitExceeded { limit: 0 })
        ));
        assert_eq!(PermutationGroup::new(degree, &[], 1).unwrap().order(), 1);
        assert_eq!(
            PermutationGroup::new(degree, &[], usize::MAX)
                .unwrap()
                .order(),
            1
        );
    }
    assert!(matches!(
        PermutationGroup::new(3, &[checked(&[0, 1])], 10),
        Err(GroupError::DegreeMismatch { .. })
    ));
}

#[test]
fn exhaustive_s3_assignments_distinguish_maps_from_homomorphisms() {
    let group = symmetric_three();
    let source: Vec<Vec<usize>> = group
        .elements()
        .iter()
        .map(|element| element.images().to_vec())
        .collect();
    let targets = raw_permutations(3);
    let identity = vec![0, 1, 2];
    let identity_index = source
        .iter()
        .position(|element| *element == identity)
        .unwrap();
    let nonidentity: Vec<usize> = (0..source.len())
        .filter(|&index| index != identity_index)
        .collect();
    let products: Vec<Vec<usize>> = source
        .iter()
        .map(|left| {
            source
                .iter()
                .map(|right| {
                    let raw = raw_product(left, right);
                    source.iter().position(|element| *element == raw).unwrap()
                })
                .collect()
        })
        .collect();
    let mut accepted = 0;
    let mut attempted = 0;
    for mut encoding in 0..targets.len().pow(nonidentity.len() as u32) {
        let mut assignment = vec![0; source.len()];
        for &index in &nonidentity {
            assignment[index] = encoding % targets.len();
            encoding /= targets.len();
        }
        let expected = (0..source.len()).all(|left| {
            (0..source.len()).all(|right| {
                raw_product(&targets[assignment[left]], &targets[assignment[right]])
                    == targets[assignment[products[left][right]]]
            })
        });
        let mut visits = vec![0; source.len()];
        let result = FiniteAction::new(&group, 3, |element| {
            let index = source
                .iter()
                .position(|images| images.as_slice() == element.images())
                .unwrap();
            visits[index] += 1;
            checked(&targets[assignment[index]])
        });
        assert_eq!(visits, vec![1; source.len()]);
        assert_eq!(result.is_ok(), expected, "assignment={assignment:?}");
        if expected {
            accepted += 1;
            let action = result.unwrap();
            let expected_image: BTreeSet<Vec<usize>> = assignment
                .iter()
                .map(|&target| targets[target].clone())
                .collect();
            assert_eq!(action.image_size(), expected_image.len());
            let expected_kernel: BTreeSet<Vec<usize>> = source
                .iter()
                .enumerate()
                .filter(|(index, _)| targets[assignment[*index]] == identity)
                .map(|(_, images)| images.clone())
                .collect();
            assert_eq!(element_set(&action.kernel()), expected_kernel);
            for (index, element) in group.elements().iter().enumerate() {
                assert_eq!(
                    action.induced(element).unwrap().images(),
                    targets[assignment[index]]
                );
            }
        } else {
            assert!(matches!(
                result,
                Err(GroupError::MultiplicationViolation { .. })
            ));
        }
        attempted += 1;
    }
    assert_eq!(attempted, 7_776);
    assert_eq!(accepted, 10);
    for nonidentity_target in targets.iter().skip(1) {
        assert!(matches!(
            FiniteAction::new(&group, 3, |_| checked(nonidentity_target)),
            Err(GroupError::IdentityViolation)
        ));
    }
    // Inversion fixes identity and sends every element to a bijection, but
    // reverses the multiplication order in S3. Abelian examples cannot catch it.
    assert!(matches!(
        FiniteAction::new(&group, 3, |element| checked(&raw_inverse(element.images()))),
        Err(GroupError::MultiplicationViolation { .. })
    ));
    assert!(matches!(
        FiniteAction::new(&group, 4, |element| element.clone()),
        Err(GroupError::DegreeMismatch { .. })
    ));
}

type Pairing = [[usize; 2]; 2];

const PAIRINGS: [Pairing; 3] = [[[0, 1], [2, 3]], [[0, 2], [1, 3]], [[0, 3], [1, 2]]];

fn pairing_image(images: &[usize], pairing: Pairing) -> Pairing {
    let mut transformed = pairing.map(|pair| pair.map(|label| images[label]));
    for pair in &mut transformed {
        pair.sort_unstable();
    }
    transformed.sort_unstable();
    transformed
}

fn pairing_map(images: &[usize]) -> Vec<usize> {
    PAIRINGS
        .iter()
        .map(|&pairing| {
            let target = pairing_image(images, pairing);
            PAIRINGS
                .iter()
                .position(|&candidate| candidate == target)
                .unwrap()
        })
        .collect()
}

#[test]
fn s4_pairings_keep_all_source_elements_and_check_every_query() {
    let group =
        PermutationGroup::new(4, &[checked(&[1, 2, 3, 0]), checked(&[1, 0, 2, 3])], 24).unwrap();
    assert_eq!(
        element_set(group.elements()),
        raw_permutations(4).into_iter().collect()
    );
    let mut visits = BTreeMap::<Vec<usize>, usize>::new();
    let action = FiniteAction::new(&group, 3, |element| {
        *visits.entry(element.images().to_vec()).or_default() += 1;
        checked(&pairing_map(element.images()))
    })
    .unwrap();
    assert_eq!(visits.len(), 24);
    assert!(visits.values().all(|&count| count == 1));
    assert_eq!(action.points(), 3);
    assert_eq!(action.group().order(), 24);
    assert_eq!(action.image_size(), 6);
    let mut fibres = BTreeMap::<Vec<usize>, usize>::new();
    for element in group.elements() {
        let expected = pairing_map(element.images());
        assert_eq!(action.induced(element).unwrap().images(), expected);
        *fibres.entry(expected).or_default() += 1;
    }
    assert_eq!(fibres.len(), 6);
    assert!(fibres.values().all(|&count| count == 4));
    let expected_kernel: BTreeSet<Vec<usize>> = raw_permutations(4)
        .into_iter()
        .filter(|images| pairing_map(images) == [0, 1, 2])
        .collect();
    assert_eq!(expected_kernel.len(), 4);
    assert_eq!(element_set(&action.kernel()), expected_kernel);
    for from in 0..3 {
        let orbit = action.orbit(from).unwrap();
        assert_eq!(
            orbit.iter().copied().collect::<BTreeSet<_>>(),
            BTreeSet::from([0, 1, 2])
        );
        assert_eq!(orbit.len(), 3);
        let expected_stabilizer: BTreeSet<Vec<usize>> = raw_permutations(4)
            .into_iter()
            .filter(|images| pairing_map(images)[from] == from)
            .collect();
        assert_eq!(expected_stabilizer.len(), 8);
        assert_eq!(
            element_set(&action.stabilizer(from).unwrap()),
            expected_stabilizer
        );
        for to in 0..3 {
            let witness = action.witness(from, to).unwrap().unwrap();
            assert!(group.contains(witness));
            assert_eq!(pairing_map(witness.images())[from], to);
            assert_eq!(action.witness(from, to).unwrap(), Some(witness));
        }
    }
    assert_eq!(visits.values().sum::<usize>(), 24);
    assert!(action.induced(&checked(&[0, 1, 2])).is_none());
}

#[test]
fn empty_carrier_disconnected_actions_and_checked_indices() {
    let group = symmetric_three();
    let mut evaluations = 0;
    let empty = FiniteAction::new(&group, 0, |_| {
        evaluations += 1;
        checked(&[])
    })
    .unwrap();
    assert_eq!(evaluations, group.order());
    assert_eq!(empty.points(), 0);
    assert_eq!(empty.image_size(), 1);
    assert_eq!(element_set(&empty.kernel()), element_set(group.elements()));
    for bad in [0, usize::MAX] {
        assert!(matches!(
            empty.orbit(bad),
            Err(GroupError::PointOutOfRange { .. })
        ));
        assert!(matches!(
            empty.stabilizer(bad),
            Err(GroupError::PointOutOfRange { .. })
        ));
        assert!(matches!(
            empty.witness(bad, bad),
            Err(GroupError::PointOutOfRange { .. })
        ));
    }
    let cyclic = PermutationGroup::new(3, &[checked(&[1, 2, 0])], 3).unwrap();
    let faithful = FiniteAction::new(&cyclic, 3, |element| element.clone()).unwrap();
    assert!(faithful.induced(&checked(&[1, 0, 2])).is_none());
    assert_eq!(faithful.kernel().len(), 1);
    let c2 = PermutationGroup::new(2, &[checked(&[1, 0])], 2).unwrap();
    let disconnected = FiniteAction::new(&c2, 4, |element| {
        if element.images() == [0, 1] {
            checked(&[0, 1, 2, 3])
        } else {
            checked(&[1, 0, 2, 3])
        }
    })
    .unwrap();
    assert_eq!(
        disconnected
            .orbit(0)
            .unwrap()
            .into_iter()
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([0, 1])
    );
    assert_eq!(disconnected.orbit(2).unwrap(), [2]);
    assert_eq!(disconnected.stabilizer(2).unwrap().len(), 2);
    assert!(disconnected.witness(0, 2).unwrap().is_none());
    for bad in [4, usize::MAX] {
        assert!(matches!(
            disconnected.orbit(bad),
            Err(GroupError::PointOutOfRange { .. })
        ));
        assert!(matches!(
            disconnected.stabilizer(bad),
            Err(GroupError::PointOutOfRange { .. })
        ));
        assert!(matches!(
            disconnected.witness(bad, 0),
            Err(GroupError::PointOutOfRange { .. })
        ));
        assert!(matches!(
            disconnected.witness(0, bad),
            Err(GroupError::PointOutOfRange { .. })
        ));
    }
    let trivial = PermutationGroup::new(0, &[], 1).unwrap();
    let fixed = FiniteAction::new(&trivial, 3, |_| checked(&[0, 1, 2])).unwrap();
    assert_eq!(fixed.orbit(1).unwrap(), [1]);
    assert_eq!(fixed.image_size(), 1);
    assert_eq!(fixed.kernel().len(), 1);
    assert!(fixed.witness(0, 1).unwrap().is_none());
}

#[test]
fn impossible_materialisation_is_rejected_before_indexing_or_allocation() {
    assert!(matches!(
        PermutationGroup::new(usize::MAX, &[], 1),
        Err(GroupError::DegreeTooLarge { degree: usize::MAX })
    ));
    assert!(matches!(
        PermutationGroup::new(usize::MAX, &[], 0),
        Err(GroupError::LimitExceeded { limit: 0 })
    ));
    let trivial = PermutationGroup::new(0, &[], 1).unwrap();
    assert!(matches!(
        FiniteAction::new(&trivial, usize::MAX, |_| checked(&[])),
        Err(GroupError::DegreeMismatch {
            expected: usize::MAX,
            actual: 0
        })
    ));
}
