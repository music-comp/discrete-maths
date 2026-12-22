//! Independent archived consumer. No mt-rs or third-party dependency.
use music_comp_discrete_maths::traversal::{
    Direction::{Backward, Forward},
    differences, index_permutations, integrate, neighbour_displacements, uniform_shift, walk,
};
use std::collections::BTreeSet;
fn permutations<const N: usize>() {
    let mut expected = BTreeSet::<[usize; N]>::new();
    fn visit<const N: usize>(arr: &mut [usize; N], n: usize, store: &mut BTreeSet<[usize; N]>) {
        if n == N {
            store.insert(*arr);
            return;
        }
        for j in n..N {
            arr.swap(n, j);
            visit(arr, n + 1, store);
            arr.swap(n, j);
        }
    }
    visit(&mut std::array::from_fn(|i| i), 0, &mut expected);
    let mut actual = index_permutations::<N>();
    for p in expected {
        assert_eq!(actual.next(), Some(p));
    }
    assert!(actual.next().is_none() && actual.next().is_none());
}
fn check<const N: usize>() -> usize {
    let mut count = 0;
    for period in 1u32..=8 {
        for mut n in 0..period.pow(N as u32) {
            let points = std::array::from_fn::<_, N, _>(|_| {
                let x = n % period;
                n /= period;
                x
            });
            let distinct = points.iter().copied().collect::<BTreeSet<_>>().len() == N;
            for (kind, sign) in [(Forward, 1i64), (Backward, -1)] {
                let got = neighbour_displacements(period, points, kind);
                if !distinct || N == 0 {
                    assert!(got.is_err());
                    continue;
                }
                let expected = points.map(|x| {
                    let mut delta = sign;
                    while !points
                        .contains(&((i64::from(x) + delta).rem_euclid(i64::from(period)) as u32))
                    {
                        delta += sign;
                    }
                    delta
                });
                assert_eq!(got.unwrap(), expected);
                assert_eq!(expected.iter().sum::<i64>(), sign * i64::from(period));
            }
            count += 1;
        }
    }
    count
}
fn main() {
    permutations::<0>();
    permutations::<1>();
    permutations::<2>();
    permutations::<3>();
    permutations::<4>();
    permutations::<5>();
    permutations::<6>();
    permutations::<7>();
    let tested = check::<0>() + check::<1>() + check::<2>() + check::<3>() + check::<4>();
    let mut walks = 0;
    for period in [1u32, 2, 3, 7, 12, 16, u32::MAX] {
        for root in [0, period - 1] {
            for a in [i64::MIN, -13, -1, 0, 15, i64::MAX] {
                for b in [i64::MIN, -9, 0, 1, i64::MAX] {
                    let steps = [a, b, a, b];
                    let mut total = i128::from(root);
                    let expected = steps.map(|step| {
                        total += i128::from(step);
                        total.rem_euclid(i128::from(period)) as u32
                    });
                    assert_eq!(walk(period, root, steps).unwrap(), expected);
                    walks += 1;
                    let mut total = i128::from(root);
                    let offsets = steps.map(|s| {
                        total += i128::from(s);
                        i64::try_from(total)
                    });
                    let got = integrate(i64::from(root), steps);
                    if offsets.iter().all(Result::is_ok) {
                        let vals = offsets.map(Result::unwrap);
                        assert_eq!(got, Some(vals));
                        assert_eq!(differences(i64::from(root), vals), Some(steps));
                    } else {
                        assert_eq!(got, None);
                    }
                }
            }
        }
    }
    assert_eq!(walk(12, 0, [7, 7, 7]).unwrap(), [7, 2, 9]);
    assert_eq!(
        walk(16, 14, [3, 3, 2, 3, 3, 2]).unwrap(),
        [1, 4, 6, 9, 12, 14]
    );
    assert_eq!(
        neighbour_displacements(16, [14, 1, 6, 9], Forward).unwrap(),
        [3, 5, 3, 5]
    );
    assert_eq!(
        uniform_shift(&[14, 17, 22, 25], &[30, 33, 38, 41]),
        Some(16)
    );
    assert_eq!(uniform_shift(&[14, 17, 22, 25], &[30, 33, 38, 57]), None);
    assert_eq!(uniform_shift(&[i64::MIN], &[i64::MAX]), None);
    assert_eq!(differences(i64::MAX, [i64::MIN]), None);
    assert!(walk(1, 1, []).is_err() && walk(0, 0, []).is_err());
    assert_eq!(
        neighbour_displacements(u32::MAX, [0], Backward).unwrap(),
        [-i64::from(u32::MAX)]
    );
    println!(
        "PASS 5914 permutations, {tested} coordinate tuples in both directions, {walks} signed walks, pulse and translation controls"
    );
}
