use music_comp_discrete_maths::cyclic::CycleError;
use music_comp_discrete_maths::traversal::{
    Direction, differences, index_permutations, integrate, neighbour_displacements, uniform_shift,
    walk,
};

fn permutation_oracle<const N: usize>() -> Vec<[usize; N]> {
    fn visit<const N: usize>(
        a: &mut [usize; N],
        used: &mut [bool; N],
        i: usize,
        out: &mut Vec<[usize; N]>,
    ) {
        if i == N {
            out.push(*a);
            return;
        }
        for value in 0..N {
            if !used[value] {
                used[value] = true;
                a[i] = value;
                visit(a, used, i + 1, out);
                used[value] = false;
            }
        }
    }
    let mut out = Vec::new();
    visit(&mut [0; N], &mut [false; N], 0, &mut out);
    out
}

#[test]
fn permutations_match_independent_selection() {
    fn check<const N: usize>() {
        let mut actual = index_permutations::<N>();
        assert_eq!(actual.by_ref().collect::<Vec<_>>(), permutation_oracle());
        assert_eq!(actual.next(), None);
        assert_eq!(actual.next(), None);
    }
    check::<0>();
    check::<1>();
    check::<2>();
    check::<3>();
    check::<4>();
    check::<5>();
    check::<6>();
    check::<7>();
}

#[test]
fn signed_integrals_and_differences_use_checked_intermediates() {
    assert_eq!(integrate(0, [7, 7, 7]), Some([7, 14, 21]));
    assert_eq!(differences(21, [14, 7, 0]), Some([-7, -7, -7]));
    assert_eq!(integrate(10, [4, 3, 3, 6]), Some([14, 17, 20, 26]));
    assert_eq!(integrate(i64::MAX, [1]), None);
    assert_eq!(differences(i64::MIN, [i64::MAX]), None);
    assert_eq!(integrate(i64::MIN, []), Some([]));
    assert_eq!(differences(i64::MAX, []), Some([]));
    let values = [
        i64::MIN,
        i64::MIN + 1,
        -7,
        -1,
        0,
        1,
        7,
        i64::MAX - 1,
        i64::MAX,
    ];
    for &start in &values {
        for &a in &values {
            for &b in &values {
                let wide = i128::from(start) + i128::from(a);
                let end = wide + i128::from(b);
                let expected = match (i64::try_from(wide), i64::try_from(end)) {
                    (Ok(x), Ok(y)) => Some([x, y]),
                    _ => None,
                };
                assert_eq!(integrate(start, [a, b]), expected);
                if let Some(points) = expected {
                    assert_eq!(differences(start, points), Some([a, b]));
                }
                let d1 = i128::from(a) - i128::from(start);
                let d2 = i128::from(b) - i128::from(a);
                let expected = match (i64::try_from(d1), i64::try_from(d2)) {
                    (Ok(x), Ok(y)) => Some([x, y]),
                    _ => None,
                };
                assert_eq!(differences(start, [a, b]), expected);
            }
        }
    }
}

#[test]
fn walks_reduce_each_step_without_limiting_turns() {
    assert_eq!(walk(12, 0, [7, 7, 7]), Ok([7, 2, 9]));
    assert_eq!(walk(12, 9, [-7, -7, -7]), Ok([2, 7, 0]));
    assert_eq!(walk(0, 9, []), Err(CycleError::ZeroPeriod));
    assert_eq!(
        walk(4, 4, []),
        Err(CycleError::OutOfRange { index: 0, value: 4 })
    );
    for period in [1, 5, 12, u32::MAX] {
        for start in [0, period - 1] {
            let steps = [i64::MIN, i64::MAX, 0, -17, 17];
            let mut current = i128::from(start);
            let expected = steps.map(|step| {
                current = (current + i128::from(step)).rem_euclid(i128::from(period));
                u32::try_from(current).unwrap()
            });
            assert_eq!(walk(period, start, steps), Ok(expected));
        }
    }
}

fn check_neighbours<const N: usize>(period: u32, points: [u32; N]) {
    for direction in [Direction::Forward, Direction::Backward] {
        let expected = points.map(|p| {
            for distance in 1..=period {
                let sign = if direction == Direction::Forward {
                    1_i64
                } else {
                    -1
                };
                let q = (i64::from(p) + sign * i64::from(distance)).rem_euclid(i64::from(period))
                    as u32;
                if points.contains(&q) {
                    return sign * i64::from(distance);
                }
            }
            unreachable!()
        });
        assert_eq!(
            neighbour_displacements(period, points, direction),
            Ok(expected)
        );
    }
}

#[test]
fn neighbours_match_unit_search_and_error_precedence() {
    for period in 1..=9 {
        for mask in 1_u32..(1 << period) {
            let points: Vec<_> = (0..period).rev().filter(|p| mask & (1 << p) != 0).collect();
            match points.len() {
                1 => check_neighbours(period, [points[0]]),
                2 => check_neighbours(period, [points[0], points[1]]),
                3 => check_neighbours(period, [points[0], points[1], points[2]]),
                4 => check_neighbours(period, [points[0], points[1], points[2], points[3]]),
                5 => check_neighbours(period, <[u32; 5]>::try_from(points).unwrap()),
                6 => check_neighbours(period, <[u32; 6]>::try_from(points).unwrap()),
                7 => check_neighbours(period, <[u32; 7]>::try_from(points).unwrap()),
                8 => check_neighbours(period, <[u32; 8]>::try_from(points).unwrap()),
                9 => check_neighbours(period, <[u32; 9]>::try_from(points).unwrap()),
                _ => unreachable!(),
            }
        }
    }
    check_neighbours(9, [0, 7, 2, 5, 1, 8, 3]);
    assert_eq!(
        neighbour_displacements(12, [0, 7, 2, 9], Direction::Forward),
        Ok([2, 2, 5, 3])
    );
    assert_eq!(
        neighbour_displacements(12, [0, 7, 2, 9], Direction::Backward),
        Ok([-3, -5, -2, -2])
    );
    assert_eq!(
        neighbour_displacements(0, [], Direction::Forward),
        Err(CycleError::ZeroPeriod)
    );
    assert_eq!(
        neighbour_displacements(1, [], Direction::Forward),
        Err(CycleError::Empty)
    );
    assert_eq!(
        neighbour_displacements(4, [1, 1, 4], Direction::Forward),
        Err(CycleError::OutOfRange { index: 2, value: 4 })
    );
    assert_eq!(
        neighbour_displacements(4, [3, 1, 1], Direction::Forward),
        Err(CycleError::NotIncreasing { index: 1 })
    );
    assert_eq!(
        neighbour_displacements(u32::MAX, [0], Direction::Backward),
        Ok([-i64::from(u32::MAX)])
    );
    assert_eq!(
        neighbour_displacements(u32::MAX, [u32::MAX - 1, 0], Direction::Forward),
        Ok([1, i64::from(u32::MAX - 1)])
    );
}

#[test]
fn uniform_shift_preserves_positions_and_checks_overflow() {
    assert_eq!(uniform_shift(&[], &[]), None);
    assert_eq!(uniform_shift(&[0], &[]), None);
    assert_eq!(uniform_shift(&[4, 4, 1], &[4, 4, 1]), Some(0));
    assert_eq!(uniform_shift(&[0, 7, 2], &[3, 10, 5]), Some(3));
    assert_eq!(uniform_shift(&[0, 7, 2], &[3, 5, 10]), None);
    assert_eq!(uniform_shift(&[i64::MIN], &[i64::MAX]), None);
    assert_eq!(uniform_shift(&[0, i64::MAX], &[1, i64::MIN]), None);
    assert_eq!(uniform_shift(&[i64::MAX], &[i64::MAX - 1]), Some(-1));
}
