use music_comp_discrete_maths::cyclic::{CycleError, cyclic_gaps, forward_gap, points_from_gaps};

#[test]
fn positive_ordered_gaps() {
    assert_eq!(forward_gap(12, 7, 2), Ok(7));
    assert_eq!(forward_gap(12, 4, 4), Ok(12));
    assert_eq!(forward_gap(1, 0, 0), Ok(1));
    let stack = [0, 7, 2, 9];
    let gaps: Vec<_> = stack
        .windows(2)
        .map(|w| forward_gap(12, w[0], w[1]))
        .collect();
    assert_eq!(gaps, [Ok(7), Ok(7), Ok(7)]);
    assert_eq!(
        cyclic_gaps(12, &stack),
        Err(CycleError::NotIncreasing { index: 2 })
    );
    assert_eq!(stack, [0, 7, 2, 9]);
}

#[test]
fn partitions_and_traversals() {
    let chord = [0, 2, 7, 9];
    let gaps = [2, 5, 2, 3];
    assert_eq!(cyclic_gaps(12, &chord), Ok(gaps));
    assert_eq!(points_from_gaps(12, 0, &gaps), Ok(chord));
    assert_eq!(cyclic_gaps(12, &[3, 8]), Ok([5, 7]));
    assert_eq!(cyclic_gaps(16, &[1, 4, 10, 14]), Ok([3, 6, 4, 3]));
    assert_eq!(points_from_gaps(16, 10, &[4, 3, 3, 6]), Ok([10, 14, 1, 4]));
    assert_eq!(cyclic_gaps(12, &[7]), Ok([12]));
    assert_eq!(points_from_gaps(12, 7, &[12]), Ok([7]));
    assert_eq!(chord, [0, 2, 7, 9]);
    assert_eq!(gaps, [2, 5, 2, 3]);
}

fn classify(error: CycleError) -> &'static str {
    match error {
        CycleError::ZeroPeriod => "period",
        CycleError::Empty => "empty",
        CycleError::OutOfRange { .. } => "coordinate",
        CycleError::NotIncreasing { .. } => "order",
        CycleError::ZeroGap { .. } => "gap",
        CycleError::WrongTotal => "total",
        _ => "future error",
    }
}

#[test]
fn invalid_inputs_and_precedence() {
    use CycleError::*;
    assert_eq!(forward_gap(0, 12, 13), Err(ZeroPeriod));
    assert_eq!(
        forward_gap(12, 12, 13),
        Err(OutOfRange {
            index: 0,
            value: 12
        })
    );
    assert_eq!(
        forward_gap(12, 2, 12),
        Err(OutOfRange {
            index: 1,
            value: 12
        })
    );
    assert_eq!(cyclic_gaps(0, &[]), Err(ZeroPeriod));
    assert_eq!(cyclic_gaps(12, &[]), Err(Empty));
    assert_eq!(points_from_gaps(0, 12, &[]), Err(ZeroPeriod));
    assert_eq!(points_from_gaps(12, 12, &[]), Err(Empty));
    let invalid = [2, 2, 12];
    assert_eq!(
        cyclic_gaps(12, &invalid),
        Err(OutOfRange {
            index: 2,
            value: 12
        })
    );
    assert_eq!(cyclic_gaps(12, &[2, 2, 7]), Err(NotIncreasing { index: 1 }));
    assert_eq!(
        cyclic_gaps(12, &[3, 7, 6, 5]),
        Err(NotIncreasing { index: 2 })
    );
    assert_eq!(
        points_from_gaps(12, 12, &[0]),
        Err(OutOfRange {
            index: 0,
            value: 12
        })
    );
    assert_eq!(points_from_gaps(12, 0, &[13, 0]), Err(ZeroGap { index: 1 }));
    assert_eq!(points_from_gaps(12, 0, &[0, 0]), Err(ZeroGap { index: 0 }));
    for gaps in [[5, 6], [5, 8], [12, 12], [u32::MAX, u32::MAX]] {
        assert_eq!(points_from_gaps(12, 0, &gaps), Err(WrongTotal));
    }
    assert_eq!(invalid, [2, 2, 12]);
    assert_eq!(classify(WrongTotal), "total");
    assert!(
        OutOfRange {
            index: 2,
            value: 12
        }
        .to_string()
        .contains("12")
    );
}

#[test]
fn maximum_period() {
    let m = u32::MAX;
    assert_eq!(forward_gap(m, m - 1, 1), Ok(2));
    assert_eq!(forward_gap(m, 0, 0), Ok(m));
    assert_eq!(cyclic_gaps(m, &[1, m - 1]), Ok([m - 2, 2]));
    assert_eq!(points_from_gaps(m, m - 1, &[2, m - 2]), Ok([m - 1, 1]));
    assert_eq!(points_from_gaps(m, 0, &[m, m]), Err(CycleError::WrongTotal));
}

fn walk_distance(period: u32, from: u32, to: u32) -> u32 {
    let mut position = from;
    for steps in 1..=period {
        position = if position + 1 == period {
            0
        } else {
            position + 1
        };
        if position == to {
            return steps;
        }
    }
    unreachable!("a valid coordinate is reached within one turn")
}

fn check_subset<const N: usize>(points: [u32; N]) -> usize {
    let gaps = cyclic_gaps(7, &points).expect("sorted nonempty subset");
    for i in 0..N {
        assert_eq!(gaps[i], walk_distance(7, points[i], points[(i + 1) % N]));
    }
    for cut in 0..N {
        let mut rotated_gaps = gaps;
        rotated_gaps.rotate_left(cut);
        let mut expected = points;
        expected.rotate_left(cut);
        assert_eq!(
            points_from_gaps(7, points[cut], &rotated_gaps),
            Ok(expected)
        );
    }
    N
}

#[test]
fn every_seven_pulse_subset_and_cut() {
    let mut subsets = 0;
    let mut cuts = 0;
    for mask in 1_u32..128 {
        let points: Vec<_> = (0..7).filter(|i| mask & (1 << i) != 0).collect();
        macro_rules! check_length {
            ($n:literal) => {
                check_subset::<$n>(points.as_slice().try_into().expect("matching length"))
            };
        }
        cuts += match points.len() {
            1 => check_length!(1),
            2 => check_length!(2),
            3 => check_length!(3),
            4 => check_length!(4),
            5 => check_length!(5),
            6 => check_length!(6),
            7 => check_length!(7),
            _ => unreachable!("nonempty subset of seven pulses"),
        };
        subsets += 1;
    }
    assert_eq!(subsets, 127);
    assert_eq!(cuts, 448);
}

#[test]
fn signed_translation_examples_and_errors() {
    use music_comp_discrete_maths::cyclic::translate_with_carry as translate;

    for (period, start, displacement, expected) in [
        (12, 11, 1, (1, 0)),
        (12, 0, -1, (-1, 11)),
        (12, 4, 0, (0, 4)),
        (12, 4, -12, (-1, 4)),
        (12, 2, 35, (3, 1)),
        (16, 1, -3, (-1, 14)),
        (7, 0, -15, (-3, 6)),
    ] {
        assert_eq!(translate(period, start, displacement), Ok(expected));
    }
    assert_eq!(forward_gap(12, 4, 4), Ok(12));
    assert_eq!(
        translate(0, u32::MAX, i64::MIN),
        Err(CycleError::ZeroPeriod)
    );
    for start in [12, 13, u32::MAX] {
        for displacement in [i64::MIN, 0, i64::MAX] {
            assert_eq!(
                translate(12, start, displacement),
                Err(CycleError::OutOfRange {
                    index: 0,
                    value: start
                })
            );
        }
    }
}

#[test]
fn signed_translation_integer_extremes() {
    use music_comp_discrete_maths::cyclic::translate_with_carry as translate;

    for period in [1, 2, 12, u32::MAX] {
        for start in [0, period - 1] {
            for displacement in [i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX - 1, i64::MAX] {
                let (carry, position) = translate(period, start, displacement).unwrap();
                assert!(position < period);
                assert_eq!(
                    i128::from(start) + i128::from(displacement),
                    i128::from(period) * i128::from(carry) + i128::from(position)
                );
                if period == 1 {
                    assert_eq!((carry, position), (displacement, 0));
                }
            }
        }
    }
    assert_eq!(translate(2, 1, i64::MAX), Ok((4611686018427387904, 0)));
}

fn walk_translation(period: u32, start: u32, displacement: i64) -> (i64, u32) {
    let mut position = start;
    let mut carry = 0;
    for _ in 0..displacement.unsigned_abs() {
        if displacement >= 0 {
            if position == period - 1 {
                position = 0;
                carry += 1;
            } else {
                position += 1;
            }
        } else if position == 0 {
            position = period - 1;
            carry -= 1;
        } else {
            position -= 1;
        }
    }
    (carry, position)
}

#[test]
fn signed_translation_matches_walk_and_composition() {
    use music_comp_discrete_maths::cyclic::translate_with_carry as translate;

    let mut cases = 0;
    for period in 1..=16 {
        let limit = 2 * i64::from(period);
        for start in 0..period {
            for displacement in -limit..=limit {
                let actual = translate(period, start, displacement).unwrap();
                assert_eq!(actual, walk_translation(period, start, displacement));
                assert!(actual.1 < period);
                assert_eq!(
                    i128::from(start) + i128::from(displacement),
                    i128::from(period) * i128::from(actual.0) + i128::from(actual.1)
                );
                cases += 1;
                for second in -limit..=limit {
                    let (second_carry, end) = translate(period, actual.1, second).unwrap();
                    let combined = translate(period, start, displacement + second).unwrap();
                    assert_eq!(combined, (actual.0 + second_carry, end));
                }
            }
        }
    }
    assert_eq!(cases, 6120);
}

#[test]
fn canonical_distances_and_complements() {
    use music_comp_discrete_maths::cyclic::{forward_distance, translate_with_carry};

    let mut pairs = 0;
    for period in 1..=32_u32 {
        for from in 0..period {
            for to in 0..period {
                // Widen before subtraction. The oracle is independent of the
                // branch-based positive-gap implementation.
                let expected =
                    (i64::from(to) - i64::from(from)).rem_euclid(i64::from(period)) as u32;
                let actual = forward_distance(period, from, to).unwrap();
                assert_eq!(actual, expected, "period={period}, {from} -> {to}");
                assert_eq!(
                    forward_gap(period, from, to),
                    Ok(if expected == 0 { period } else { expected })
                );
                let reverse = forward_distance(period, to, from).unwrap();
                assert_eq!(actual + reverse, if from == to { 0 } else { period });
                let (_, position) =
                    translate_with_carry(period, from, i64::from(expected)).unwrap();
                assert_eq!(position, to);
                pairs += 1;
            }
        }
    }
    assert_eq!(pairs, 11440);
}

#[test]
fn canonical_distance_bounds_and_error_order() {
    use CycleError::*;
    use music_comp_discrete_maths::cyclic::forward_distance;

    assert_eq!(forward_distance(0, u32::MAX, u32::MAX), Err(ZeroPeriod));
    assert_eq!(
        forward_distance(12, 12, 13),
        Err(OutOfRange {
            index: 0,
            value: 12
        })
    );
    assert_eq!(
        forward_distance(12, 11, 12),
        Err(OutOfRange {
            index: 1,
            value: 12
        })
    );
    assert_eq!(forward_distance(1, 0, 0), Ok(0));
    let m = u32::MAX;
    for from in [0, 1, m / 2, m - 2, m - 1] {
        for to in [0, 1, m / 2, m - 2, m - 1] {
            let expected = (u64::from(to) + u64::from(m) - u64::from(from)) % u64::from(m);
            assert_eq!(forward_distance(m, from, to), Ok(expected as u32));
            assert_eq!(
                forward_gap(m, from, to),
                Ok(if expected == 0 { m } else { expected as u32 })
            );
        }
    }
    assert_eq!(
        forward_distance(m, m, 0),
        Err(OutOfRange { index: 0, value: m })
    );
    assert_eq!(
        forward_distance(m, 0, m),
        Err(OutOfRange { index: 1, value: m })
    );
}

#[test]
fn signed_complements_without_narrow_negation() {
    use music_comp_discrete_maths::cyclic::{forward_distance, translate_with_carry};

    for period in [1, 2, 7, 12, 16, u32::MAX] {
        for displacement in [i64::MIN, i64::MIN + 1, -17, -1, 0, 1, 17, i64::MAX] {
            let (_, position) = translate_with_carry(period, 0, displacement).unwrap();
            let complement = forward_distance(period, position, 0).unwrap();
            let expected = (-i128::from(displacement)).rem_euclid(i128::from(period));
            assert_eq!(i128::from(complement), expected);
            assert_eq!(forward_distance(period, 0, position), Ok(position));
        }
    }
    for byte in 0..=u8::MAX {
        let displacement = -i64::from(byte);
        let (_, position) = translate_with_carry(12, 0, displacement).unwrap();
        let reverse = forward_distance(12, position, 0).unwrap();
        assert_eq!(reverse, u32::from(byte) % 12);
    }
}

#[test]
fn translation_orbits_match_wide_reference() {
    use music_comp_discrete_maths::cyclic::index_orbits;
    fn gcd(a: usize, b: usize) -> usize {
        if b == 0 { a } else { gcd(b, a % b) }
    }
    for len in 0..=40 {
        for step in (0..=50).chain([usize::MAX, usize::MAX - 1]) {
            let orbits = index_orbits(len, step);
            if len == 0 {
                assert!(orbits.is_empty());
                continue;
            }
            let count = gcd(len, step);
            assert_eq!(orbits.len(), count);
            let mut covered = Vec::new();
            for (start, orbit) in orbits.iter().enumerate() {
                assert_eq!(orbit.len(), len / count);
                assert_eq!(orbit[0], start);
                assert_eq!(orbit.iter().min(), Some(&start));
                for (i, &position) in orbit.iter().enumerate() {
                    let next = ((position as u128 + step as u128) % len as u128) as usize;
                    assert_eq!(orbit[(i + 1) % orbit.len()], next);
                    covered.push(position);
                }
            }
            covered.sort_unstable();
            assert_eq!(covered, (0..len).collect::<Vec<_>>());
        }
    }
}
