use music_comp_discrete_maths::cyclic::CycleError;
use music_comp_discrete_maths::finite::{CyclicSet, distinct_rotation_indices, rooted_steps};
use std::collections::{BTreeMap, BTreeSet};

fn action(points: &[u32], period: u32, shift: i64, reflection: bool) -> Vec<u32> {
    let mut result: Vec<_> = points
        .iter()
        .map(|&point| {
            let x = if reflection {
                -i128::from(point)
            } else {
                i128::from(point)
            };
            (x + i128::from(shift)).rem_euclid(i128::from(period)) as u32
        })
        .collect();
    result.sort_unstable();
    result
}

// Independent exhaustive rotation oracle, using the supplied sorted coordinates.
fn normal(points: &[u32], period: u32) -> Vec<u32> {
    (0..points.len())
        .map(|index| {
            let order: Vec<_> = points[index..]
                .iter()
                .chain(&points[..index])
                .copied()
                .collect();
            let offsets: Vec<_> = order
                .iter()
                .map(|&point| (point + period - order[0]) % period)
                .collect();
            ((*offsets.last().unwrap(), offsets, order[0]), order)
        })
        .min_by(|a, b| a.0.cmp(&b.0))
        .map_or_else(Vec::new, |(_, order)| order)
}

#[test]
fn all_twelve_point_sets_against_independent_oracles() {
    for mask in 0..4096_u32 {
        let points: Vec<_> = (0..12).filter(|point| mask & (1 << point) != 0).collect();
        let set = CyclicSet::new(12, points.iter().copied()).unwrap();
        assert_eq!(set.normal_order(), normal(&points, 12), "normal {mask}");
        let mut images = BTreeSet::new();
        let mut primes = Vec::new();
        for shift in 0..12 {
            for reflection in [false, true] {
                let image = action(&points, 12, shift, reflection);
                let actual = if reflection {
                    set.reflected(shift)
                } else {
                    set.translated(shift)
                };
                assert_eq!(actual.points(), image, "action {mask} {shift} {reflection}");
                let order = normal(&image, 12);
                let zero: Vec<_> = order.iter().map(|&p| (p + 12 - order[0]) % 12).collect();
                primes.push(zero);
                images.insert(image);
            }
        }
        assert_eq!(
            set.prime_form().points(),
            primes.iter().min().unwrap(),
            "prime {mask}"
        );
        let orbit: Vec<_> = set
            .orbit()
            .iter()
            .map(|image| image.points().to_vec())
            .collect();
        assert_eq!(
            orbit,
            images.into_iter().collect::<Vec<_>>(),
            "orbit {mask}"
        );
        let mut counts = BTreeMap::new();
        for (i, &a) in points.iter().enumerate() {
            for &b in &points[i + 1..] {
                let delta = b - a;
                *counts.entry(delta.min(12 - delta)).or_insert(0_u64) += 1;
            }
        }
        assert_eq!(set.interval_class_counts(), counts, "histogram {mask}");
    }
}

#[test]
fn constructors_membership_and_ambient_periods() {
    assert_eq!(CyclicSet::new(0, []), Err(CycleError::ZeroPeriod));
    let set = CyclicSet::new(5, [12, 2, 5, 10, 7]).unwrap();
    assert_eq!(set.points(), [0, 2]);
    assert!(set.contains(17));
    assert!(!set.contains(18));
    assert!(CyclicSet::new(5, []).unwrap().is_subset(&set));
    assert!(!CyclicSet::new(6, []).unwrap().is_subset(&set));
    assert!(set.is_subset(&set));
    assert!(!set.is_subset(&CyclicSet::new(5, [0]).unwrap()));
    assert!(CyclicSet::new(4, [0, 1]).unwrap() < CyclicSet::new(5, [0]).unwrap());
}

#[test]
fn extremes_do_not_require_period_sized_storage() {
    for period in [1, 5, 6, u32::MAX] {
        let points = [0, 1, 2, u32::MAX - 1, u32::MAX];
        let set = CyclicSet::new(period, points).unwrap();
        for shift in [i64::MIN, -13, 0, 13, i64::MAX] {
            for reflected in [false, true] {
                let actual = if reflected {
                    set.reflected(shift)
                } else {
                    set.translated(shift)
                };
                assert_eq!(
                    actual.points(),
                    action(set.points(), period, shift, reflected)
                );
            }
        }
        assert_eq!(set.prime_form().period(), period);
        assert!(
            set.interval_class_counts()
                .keys()
                .all(|&class| class > 0 && class <= period / 2)
        );
        let empty = CyclicSet::new(period, []).unwrap();
        assert_eq!(empty.orbit().as_slice(), std::slice::from_ref(&empty));
        assert!(empty.normal_order().is_empty());
        assert!(empty.prime_form().points().is_empty());
        assert!(empty.interval_class_counts().is_empty());
        assert_eq!(
            empty
                .translated_containing(&empty)
                .take(3)
                .collect::<Vec<_>>(),
            (0..period.min(3)).collect::<Vec<_>>()
        );
    }
    let antipodes = CyclicSet::new(6, [0, 3]).unwrap();
    assert_eq!(antipodes.interval_class_counts(), BTreeMap::from([(3, 1)]));
    assert_eq!(antipodes.normal_order(), [0, 3]);
    assert_eq!(CyclicSet::new(5, [1, 3]).unwrap().normal_order(), [1, 3]);
}

#[test]
fn rotation_root_and_template_controls() {
    #[derive(PartialEq, Eq)]
    struct NotClone(u8);
    assert!(distinct_rotation_indices::<u8>(&[]).is_empty());
    assert_eq!(
        distinct_rotation_indices(&[NotClone(1), NotClone(2), NotClone(1), NotClone(2)]),
        [0, 1]
    );
    assert_eq!(distinct_rotation_indices(&[1, 1, 1]), [0]);
    assert_eq!(distinct_rotation_indices(&[1, 2, 3]), [0, 1, 2]);
    assert_eq!(rooted_steps(0, 0, &[]), Err(CycleError::ZeroPeriod));
    assert_eq!(
        rooted_steps(12, 22, &[14, 5, 10, 22, 2]).unwrap(),
        [0, 0, 4, 0, 3]
    );
    assert_eq!(rooted_steps(1, u32::MAX, &[0, 1]).unwrap(), [0, 0]);
    assert_eq!(rooted_steps(7, 1, &[]).unwrap(), []);
    let template = CyclicSet::new(12, [0, 3, 6, 9]).unwrap();
    let target = CyclicSet::new(12, [1, 7]).unwrap();
    let roots: Vec<_> = template.translated_containing(&target).collect();
    assert_eq!(roots, [1, 4, 7, 10]);
    for root in 0..12 {
        assert_eq!(
            roots.contains(&root),
            target.is_subset(&template.translated(i64::from(root)))
        );
    }
    let mismatch = CyclicSet::new(11, []).unwrap();
    assert_eq!(template.translated_containing(&mismatch).next(), None);
    let too_large = CyclicSet::new(12, 0..12).unwrap();
    assert_eq!(template.translated_containing(&too_large).next(), None);
    let empty = CyclicSet::new(12, []).unwrap();
    assert_eq!(
        template.translated_containing(&empty).collect::<Vec<_>>(),
        (0..12).collect::<Vec<_>>()
    );
    assert_eq!(empty.translated_containing(&target).next(), None);
}

#[test]
fn combinations_match_bitmasks_and_boundaries() {
    use music_comp_discrete_maths::finite::combinations;
    fn check<const N: usize>() {
        for bound in 0..=8_u32 {
            let mut expected: Vec<[u32; N]> = (0..1_u32 << bound)
                .filter(|mask| mask.count_ones() as usize == N)
                .map(|mask| {
                    (0..bound)
                        .filter(|point| mask & (1 << point) != 0)
                        .collect::<Vec<_>>()
                        .try_into()
                        .unwrap()
                })
                .collect();
            expected.sort();
            assert_eq!(combinations::<N>(bound).collect::<Vec<_>>(), expected);
        }
    }
    check::<0>();
    check::<1>();
    check::<2>();
    check::<3>();
    check::<4>();
    check::<5>();
    assert_eq!(combinations::<4>(12).count(), 495);
    assert_eq!(combinations::<0>(0).collect::<Vec<_>>(), [[]]);
    assert_eq!(combinations::<3>(2).next(), None);
    assert_eq!(
        combinations::<2>(u32::MAX).take(2).collect::<Vec<_>>(),
        [[0, 1], [0, 2]]
    );
}

#[test]
fn exchange_checks_domain_and_canonical_inputs() {
    use music_comp_discrete_maths::finite::single_exchange;
    assert_eq!(single_exchange(&[0, 2, 5], &[0, 3, 5]), Some((2, 3)));
    assert_eq!(single_exchange(&[0, 3, 5], &[0, 2, 5]), Some((3, 2)));
    assert_eq!(single_exchange(&[0, 2], &[0, 2]), None);
    assert_eq!(single_exchange(&[0, 2], &[1, 3]), None);
    assert_eq!(single_exchange(&[0, 2], &[0]), None);
    assert_eq!(single_exchange(&[2, 0], &[0, 3]), None);
    assert_eq!(single_exchange(&[0, 0], &[0, 3]), None);
    assert_eq!(single_exchange(&[0, 2], &[3, 0]), None);
    assert_eq!(single_exchange(&[0, 2], &[3, 3]), None);
    assert_eq!(single_exchange::<u32>(&[], &[]), None);
    let first = CyclicSet::new(16, [1, 4, 10]).unwrap();
    let second = CyclicSet::new(16, [1, 5, 10]).unwrap();
    let other = CyclicSet::new(17, [1, 5, 10]).unwrap();
    assert_eq!(first.single_exchange(&second), Some((4, 5)));
    assert_eq!(second.single_exchange(&first), Some((5, 4)));
    assert_eq!(first.single_exchange(&other), None);
}
