//! Independent Arc02 slice verification by Sol, CDC reviewer.
//! Small-domain oracle scans coordinates, never using production ranks.
//! Extreme shift oracle skips whole turns then walks at most n-1 neighbours.
use music_comp_discrete_maths::finite::CyclicSet;
use music_comp_discrete_maths::traversal::{
    Direction, PeriodicScale, ScaleError, VoiceError, neighbour_displacements,
};

fn member(points: &[u32], period: i128, x: i128) -> bool {
    points
        .iter()
        .any(|&r| i128::from(r) == x.rem_euclid(period))
}

fn walk(points: &[u32], period: i128, mut x: i128, degrees: i64) -> i128 {
    let direction = if degrees < 0 { -1 } else { 1 };
    for _ in 0..degrees.unsigned_abs() {
        loop {
            x += direction;
            if member(points, period, x) {
                break;
            }
        }
    }
    x
}

fn walking_map(a: &[u32], b: &[u32], m: i128, oa: i64, ob: i64, x: i64, k: i64) -> i128 {
    let direction = if x < oa { -1 } else { 1 };
    let mut degree = 0;
    let mut cursor = i128::from(oa);
    while cursor != i128::from(x) {
        cursor = walk(a, m, cursor, direction);
        degree += direction;
    }
    walk(b, m, i128::from(ob), degree + k)
}

fn sparse_forward_walk(points: &[u32], m: i128, mut x: i128, degrees: i64) -> i128 {
    assert!(degrees >= 0);
    for _ in 0..degrees {
        let residue = x.rem_euclid(m);
        let next = points
            .iter()
            .copied()
            .map(i128::from)
            .filter(|&r| r > residue)
            .min();
        let delta = next.map_or_else(
            || m - residue + i128::from(*points.iter().min().unwrap()),
            |r| r - residue,
        );
        x += delta;
    }
    x
}

fn check_move(
    scale: PeriodicScale<'_>,
    target: PeriodicScale<'_>,
    x: i64,
    k: i64,
    expected: i128,
    period: i128,
) {
    let actual = scale.map_to(target, x, k);
    match i64::try_from(expected) {
        Ok(expected) => {
            let actual =
                actual.unwrap_or_else(|e| panic!("x={x}, k={k}, expected={expected}: {e}"));
            assert_eq!(actual.coordinate, expected, "x={x}, k={k}");
            assert_eq!(
                actual.carry,
                i128::from(expected).div_euclid(period) - i128::from(x).div_euclid(period)
            );
        }
        Err(_) => assert!(
            actual.is_err(),
            "expected overflow x={x}, k={k}, expected={expected}, got={actual:?}"
        ),
    }
}

fn exhaustive_walking() -> u64 {
    let mut checks = 0;
    for period in 1..=6_u32 {
        let m = i64::from(period);
        let sets: Vec<Vec<u32>> = (1..(1_u32 << period))
            .map(|mask| (0..period).filter(|i| mask & (1 << i) != 0).collect())
            .collect();
        for a in &sets {
            let sa = CyclicSet::new(period, a.iter().copied()).unwrap();
            for b in &sets {
                if a.len() != b.len() {
                    continue;
                }
                let sb = CyclicSet::new(period, b.iter().copied()).unwrap();
                for oa in [i64::from(a[0]) - m, i64::from(*a.last().unwrap()) + m] {
                    let source = PeriodicScale::new(&sa, oa).unwrap();
                    for ob in [
                        i64::from(b[0]) - 2 * m,
                        i64::from(*b.last().unwrap()) + 2 * m,
                    ] {
                        let target = PeriodicScale::new(&sb, ob).unwrap();
                        for x in -2 * m..=2 * m {
                            if !member(a, i128::from(period), i128::from(x)) {
                                continue;
                            }
                            for k in -(2 * a.len() as i64 + 1)..=(2 * a.len() as i64 + 1) {
                                let expected = walking_map(a, b, i128::from(period), oa, ob, x, k);
                                check_move(source, target, x, k, expected, i128::from(period));
                                checks += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    checks
}

fn extreme_shifts() -> u64 {
    let mut checks = 0;
    for period in [1, 2, 3, 8, 12, u32::MAX] {
        for points in [
            vec![0],
            vec![period - 1],
            vec![0, period - 1],
            vec![0, period / 2, period - 1],
        ] {
            let set = CyclicSet::new(period, points).unwrap();
            let m = i128::from(period);
            let n = set.points().len() as i128;
            let scale = PeriodicScale::new(&set, i64::from(set.points()[0])).unwrap();
            for near in [i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX - 1, i64::MAX] {
                for &residue in set.points() {
                    let x = i128::from(near) - i128::from(near).rem_euclid(m) + i128::from(residue);
                    let Ok(x) = i64::try_from(x) else {
                        continue;
                    };
                    for k in [
                        i64::MIN,
                        i64::MIN + 1,
                        -13,
                        -1,
                        0,
                        1,
                        13,
                        i64::MAX - 1,
                        i64::MAX,
                    ] {
                        let turns = i128::from(k).div_euclid(n);
                        let tail = i128::from(k).rem_euclid(n) as i64;
                        let expected =
                            sparse_forward_walk(set.points(), m, i128::from(x) + turns * m, tail);
                        check_move(scale, scale, x, k, expected, m);
                        checks += 1;
                    }
                }
            }
        }
    }
    // Aligned singleton maps reduce to one affine formula without ranks.
    for period in [1, 2, 8, u32::MAX] {
        let a = CyclicSet::new(period, [0]).unwrap();
        let b = CyclicSet::new(period, [period - 1]).unwrap();
        let m = i128::from(period);
        for near_a in [i64::MIN, 0, i64::MAX] {
            let oa = i128::from(near_a) - i128::from(near_a).rem_euclid(m);
            let Ok(oa) = i64::try_from(oa) else {
                continue;
            };
            for near_b in [i64::MIN, 0, i64::MAX] {
                let ob = i128::from(near_b) - i128::from(near_b).rem_euclid(m) + m - 1;
                let Ok(ob) = i64::try_from(ob) else {
                    continue;
                };
                let sa = PeriodicScale::new(&a, oa).unwrap();
                let sb = PeriodicScale::new(&b, ob).unwrap();
                for near_x in [i64::MIN, -1, 0, 1, i64::MAX] {
                    let x = i128::from(near_x) - i128::from(near_x).rem_euclid(m);
                    let Ok(x) = i64::try_from(x) else {
                        continue;
                    };
                    for k in [i64::MIN, -1, 0, 1, i64::MAX] {
                        check_move(
                            sa,
                            sb,
                            x,
                            k,
                            i128::from(ob) + i128::from(x) - i128::from(oa) + i128::from(k) * m,
                            m,
                        );
                        checks += 1;
                    }
                }
            }
        }
    }
    checks
}

fn laws() -> u64 {
    let mut checks = 0;
    for period in [3, 8, 12, 17] {
        let m = i64::from(period);
        let a = CyclicSet::new(period, [0, period / 2, period - 1]).unwrap();
        let b = CyclicSet::new(period, [0, 1, period - 1]).unwrap();
        let c = CyclicSet::new(period, [1, period / 2, period - 1]).unwrap();
        // Period three deduplicates the third collection differently; skip it.
        if a.points().len() != c.points().len() {
            continue;
        }
        let oa = -m;
        let ob = 1 - 2 * m;
        let oc = 1 + m;
        let sa = PeriodicScale::new(&a, oa).unwrap();
        let sb = PeriodicScale::new(&b, ob).unwrap();
        let sc = PeriodicScale::new(&c, oc).unwrap();
        for x in -3 * m..=3 * m {
            if !member(a.points(), i128::from(period), i128::from(x)) {
                continue;
            }
            for k in -8..=8 {
                let ab = sa.map_to(sb, x, k).unwrap();
                assert_eq!(sb.map_to(sa, ab.coordinate, -k).unwrap().coordinate, x);
                let twice = sb.map_to(sc, ab.coordinate, -3).unwrap();
                let direct = sa.map_to(sc, x, k - 3).unwrap();
                assert_eq!(twice.coordinate, direct.coordinate);
                assert_eq!(ab.carry + twice.carry, direct.carry);
                let shifted_anchor = PeriodicScale::new(&b, ob + m).unwrap();
                assert_eq!(
                    sa.map_to(shifted_anchor, x, k).unwrap().coordinate,
                    ab.coordinate + m
                );
                let shifted_source_anchor = PeriodicScale::new(&a, oa + m).unwrap();
                assert_eq!(
                    shifted_source_anchor.map_to(sb, x, k).unwrap().coordinate,
                    ab.coordinate - m
                );
                for t in [-m - 1, -1, 0, 1, m + 1] {
                    let at = a.translated(t);
                    let bt = b.translated(t);
                    let a_t = PeriodicScale::new(&at, oa + t).unwrap();
                    let b_t = PeriodicScale::new(&bt, ob + t).unwrap();
                    let moved = a_t.map_to(b_t, x + t, k).unwrap();
                    assert_eq!(moved.coordinate, ab.coordinate + t);
                    // Carry need not be translation invariant at a seam.
                    assert_eq!(
                        moved.carry,
                        i128::from(moved.coordinate).div_euclid(i128::from(period))
                            - i128::from(x + t).div_euclid(i128::from(period))
                    );
                    let ar = a.reflected(t);
                    let br = b.reflected(t);
                    let a_r = PeriodicScale::new(&ar, t - oa).unwrap();
                    let b_r = PeriodicScale::new(&br, t - ob).unwrap();
                    assert_eq!(
                        a_r.map_to(b_r, t - x, -k).unwrap().coordinate,
                        t - ab.coordinate
                    );
                    checks += 2;
                }
                checks += 5;
            }
        }
    }
    let set = CyclicSet::new(12, [0, 7, 2, 9]).unwrap();
    let scale = PeriodicScale::new(&set, 0).unwrap();
    for (direction, k) in [(Direction::Forward, 1), (Direction::Backward, -1)] {
        let expected = neighbour_displacements(12, [0, 7, 2, 9], direction).unwrap();
        for (point, displacement) in [0, 7, 2, 9].into_iter().zip(expected) {
            assert_eq!(
                scale.shift(point, k).unwrap().coordinate,
                point + displacement
            );
            checks += 1;
        }
    }
    let input = [69, 48, 55, 55, 62, 48];
    let got = scale.map_voices(scale, &input, 1, Some(0..=127)).unwrap();
    assert_eq!(
        got.iter().map(|m| m.coordinate).collect::<Vec<_>>(),
        [72, 50, 57, 57, 67, 50]
    );
    assert_eq!(
        got.iter().map(|m| m.carry).collect::<Vec<_>>(),
        [1, 0, 0, 0, 0, 0]
    );
    let midpoint = CyclicSet::new(12, [0, 5, 8, 11]).unwrap();
    let midscale = PeriodicScale::new(&midpoint, 0).unwrap();
    assert_eq!(
        midscale
            .map_voices(midscale, &[47, 53, 60, 68], 1, None)
            .unwrap()
            .iter()
            .map(|m| m.coordinate)
            .collect::<Vec<_>>(),
        [48, 56, 65, 71]
    );
    checks + 3
}

fn negatives() -> u64 {
    let empty = CyclicSet::new(8, []).unwrap();
    assert!(PeriodicScale::new(&empty, 0).is_err());
    let a = CyclicSet::new(8, [0, 3, 5, 3]).unwrap();
    assert!(PeriodicScale::new(&a, -2).is_err());
    let sa = PeriodicScale::new(&a, -3).unwrap();
    assert!(sa.shift(1, 0).is_err());
    let different_period = CyclicSet::new(9, [0, 3, 5]).unwrap();
    let sp = PeriodicScale::new(&different_period, 0).unwrap();
    let different_size = CyclicSet::new(8, [0, 3]).unwrap();
    let sn = PeriodicScale::new(&different_size, 0).unwrap();
    for target in [sp, sn] {
        assert!(sa.map_to(target, 0, 0).is_err());
        assert!(sa.map_voices(target, &[], 0, None).is_err());
    }
    assert!(sa.map_voices(sa, &[], 0, Some(8..=7)).is_err());
    assert!(
        sa.map_voices(sa, &[], i64::MAX, Some(7..=7))
            .unwrap()
            .is_empty()
    );
    assert!(sa.map_voices(sa, &[0], 0, Some(0..=0)).is_ok());
    assert!(sa.map_voices(sa, &[0], 1, Some(0..=0)).is_err());
    assert!(sa.map_voices(sa, &[-3], 1, Some(0..=127)).is_err());
    assert!(sa.map_voices(sa, &[0, 3, 1, 5], 1, None).is_err());
    assert!(sa.map_voices(sa, &[0, 3, 128], 1, Some(0..=127)).is_err());
    let all = CyclicSet::new(1, [0]).unwrap();
    let allscale = PeriodicScale::new(&all, 0).unwrap();
    assert!(
        allscale
            .map_voices(allscale, &[1, i64::MAX], 1, None)
            .is_err()
    );
    assert!(
        allscale
            .map_voices(allscale, &[1, i64::MIN], -1, None)
            .is_err()
    );
    assert!(
        allscale
            .map_voices(allscale, &[1, 127], 1, Some(0..=127))
            .is_err()
    );
    assert!(
        allscale
            .map_voices(allscale, &[1, 0], -1, Some(0..=127))
            .is_err()
    );
    let originals = [0, 3, 1, 5];
    let saved = originals;
    let _ = sa.map_voices(sa, &originals, 1, None);
    assert_eq!(originals, saved);
    19
}

fn typed_errors() -> u64 {
    let empty = CyclicSet::new(8, []).unwrap();
    assert_eq!(
        PeriodicScale::new(&empty, 0).unwrap_err(),
        ScaleError::Empty
    );
    let a = CyclicSet::new(8, [0, 3, 5]).unwrap();
    assert_eq!(
        PeriodicScale::new(&a, -2).unwrap_err(),
        ScaleError::InvalidOrigin(-2)
    );
    let sa = PeriodicScale::new(&a, -3).unwrap();
    assert_eq!(sa.shift(1, 0).unwrap_err(), ScaleError::NonMember(1));
    let p = CyclicSet::new(9, [0, 3]).unwrap();
    let sp = PeriodicScale::new(&p, 0).unwrap();
    let n = CyclicSet::new(8, [0, 3]).unwrap();
    let sn = PeriodicScale::new(&n, 0).unwrap();
    // Both map errors precede invalid bounds and any per-voice validation.
    for (target, expected) in [
        (sp, ScaleError::PeriodMismatch),
        (sn, ScaleError::SizeMismatch),
    ] {
        assert_eq!(sa.map_to(target, 1, i64::MAX).unwrap_err(), expected);
        assert_eq!(
            sa.map_voices(target, &[], 0, Some(8..=7)).unwrap_err(),
            VoiceError::Map(expected)
        );
        assert_eq!(
            sa.map_voices(target, &[1], i64::MAX, None).unwrap_err(),
            VoiceError::Map(expected)
        );
    }
    assert_eq!(
        sa.map_voices(sa, &[1], 0, Some(8..=7)).unwrap_err(),
        VoiceError::InvalidBounds
    );
    assert_eq!(
        sa.map_voices(sa, &[0, 3, 1, 5], 1, None).unwrap_err(),
        VoiceError::Voice {
            index: 2,
            error: ScaleError::NonMember(1)
        }
    );
    assert_eq!(
        sa.map_voices(sa, &[0, -3, 1], 1, Some(0..=127))
            .unwrap_err(),
        VoiceError::OutOfBounds {
            index: 1,
            coordinate: -3,
            output: false
        }
    );
    assert_eq!(
        sa.map_voices(sa, &[0, 125], 1, Some(0..=127)).unwrap_err(),
        VoiceError::OutOfBounds {
            index: 1,
            coordinate: 128,
            output: true
        }
    );
    let full = CyclicSet::new(1, [0]).unwrap();
    let sf = PeriodicScale::new(&full, 0).unwrap();
    assert_eq!(sf.shift(i64::MAX, 1).unwrap_err(), ScaleError::Overflow);
    assert_eq!(sf.shift(i64::MIN, -1).unwrap_err(), ScaleError::Overflow);
    for (coordinate, k) in [(i64::MAX, 1), (i64::MIN, -1)] {
        assert_eq!(
            sf.map_voices(sf, &[0, coordinate, 1], k, None).unwrap_err(),
            VoiceError::Voice {
                index: 1,
                error: ScaleError::Overflow
            }
        );
    }
    for error in [
        VoiceError::Map(ScaleError::Empty),
        VoiceError::InvalidBounds,
        VoiceError::Voice {
            index: 0,
            error: ScaleError::Overflow,
        },
        VoiceError::OutOfBounds {
            index: 0,
            coordinate: 128,
            output: true,
        },
    ] {
        let public_error: &(dyn std::error::Error + Send + Sync) = &error;
        assert!(!public_error.to_string().is_empty());
    }
    21
}

fn main() {
    let walking = exhaustive_walking();
    let extreme = extreme_shifts();
    let laws = laws();
    let negative = negatives();
    let typed = typed_errors();
    println!(
        "Sol independent Arc02: walking={walking}, extreme={extreme}, laws={laws}, negative={negative}, typed={typed}; all passed"
    );
}
