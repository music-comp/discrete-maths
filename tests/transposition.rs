use music_comp_discrete_maths::{
    finite::CyclicSet,
    traversal::{
        Direction, PeriodicScale, RegisteredMove, ScaleError, VoiceError, neighbour_displacements,
    },
};

fn scale(set: &CyclicSet, origin: i64) -> PeriodicScale<'_> {
    PeriodicScale::new(set, origin).unwrap()
}

// Deliberately search coordinates one at a time, independently of rank arithmetic.
fn walk(set: &CyclicSet, mut x: i64, degrees: i64) -> i64 {
    let direction = degrees.signum();
    for _ in 0..degrees.unsigned_abs() {
        loop {
            x += direction;
            if set
                .points()
                .contains(&(x.rem_euclid(i64::from(set.period())) as u32))
            {
                break;
            }
        }
    }
    x
}

fn expected(set: &CyclicSet, input: i64, output: i64) -> RegisteredMove {
    let m = i64::from(set.period());
    RegisteredMove {
        coordinate: output,
        carry: i128::from(output.div_euclid(m)) - i128::from(input.div_euclid(m)),
    }
}

#[test]
fn domains_and_validation() {
    let empty = CyclicSet::new(8, []).unwrap();
    assert!(matches!(
        PeriodicScale::new(&empty, 0),
        Err(ScaleError::Empty)
    ));
    let a = CyclicSet::new(8, [0, 3, 5, 8, 11]).unwrap();
    assert!(matches!(
        PeriodicScale::new(&a, -1),
        Err(ScaleError::InvalidOrigin(-1))
    ));
    let s = scale(&a, -3);
    assert_eq!(s.shift(-3, 1), Ok(expected(&a, -3, 0)));
    assert_eq!(s.shift(-1, 0), Err(ScaleError::NonMember(-1)));
    let b = CyclicSet::new(9, [0, 3, 5]).unwrap();
    let c = CyclicSet::new(8, [0]).unwrap();
    assert_eq!(
        s.map_to(scale(&b, 0), -1, 0),
        Err(ScaleError::PeriodMismatch)
    );
    assert_eq!(s.map_to(scale(&c, 0), -1, 0), Err(ScaleError::SizeMismatch));
    assert_eq!(
        s.map_voices(
            scale(&b, 0),
            &[],
            0,
            Some(std::ops::RangeInclusive::new(9, 2))
        ),
        Err(VoiceError::Map(ScaleError::PeriodMismatch))
    );
    assert_eq!(
        s.map_voices(s, &[], 0, Some(std::ops::RangeInclusive::new(9, 2))),
        Err(VoiceError::InvalidBounds)
    );
    let mut exhausted = 0..=0;
    assert_eq!(exhausted.next(), Some(0));
    assert_eq!(
        s.map_voices(s, &[], 0, Some(exhausted)),
        Err(VoiceError::InvalidBounds)
    );
    assert_eq!(s.map_voices(s, &[], i64::MIN, None), Ok(vec![]));
}

#[test]
fn small_domain_walks_and_carries() {
    for period in 1..=8 {
        for mask in 1_u32..(1 << period) {
            let set = CyclicSet::new(period, (0..period).filter(|p| mask & (1 << p) != 0)).unwrap();
            let origin = i64::from(set.points()[0]) - i64::from(period);
            let s = scale(&set, origin);
            for &p in set.points() {
                for turn in -2..=2 {
                    let x = i64::from(p) + turn * i64::from(period);
                    for degrees in -9..=9 {
                        let y = walk(&set, x, degrees);
                        assert_eq!(
                            s.shift(x, degrees),
                            Ok(expected(&set, x, y)),
                            "period {period}, mask {mask}, x {x}, degrees {degrees}"
                        );
                        assert_eq!(s.shift(y, -degrees).unwrap().coordinate, x);
                    }
                }
            }
        }
    }
    let set = CyclicSet::new(8, [0, 3, 5]).unwrap();
    let s = scale(&set, 0);
    assert_eq!(
        s.shift(5, 1),
        Ok(RegisteredMove {
            coordinate: 8,
            carry: 1
        })
    );
    assert_eq!(
        s.shift(8, -1),
        Ok(RegisteredMove {
            coordinate: 5,
            carry: -1
        })
    );
}

#[test]
fn alignment_inverse_composition_and_register() {
    let a = CyclicSet::new(8, [0, 3, 5]).unwrap();
    let b = CyclicSet::new(8, [1, 4, 6]).unwrap();
    let c = CyclicSet::new(8, [0, 2, 7]).unwrap();
    let sa = scale(&a, -3);
    let sb = scale(&b, 4);
    let sb_high = scale(&b, 12);
    let sc = scale(&c, -1);
    assert_eq!(sa.map_to(sb, -3, 0).unwrap().coordinate, 4);
    assert_eq!(sa.map_to(sb_high, -3, 0).unwrap().coordinate, 12);
    for &p in a.points() {
        for turn in -2..=2 {
            let x = i64::from(p) + 8 * turn;
            for k in -4..=4 {
                let y = sa.map_to(sb, x, k).unwrap();
                assert_eq!(sb.map_to(sa, y.coordinate, -k).unwrap().coordinate, x);
                assert_eq!(
                    sa.map_to(sb_high, x, k).unwrap().coordinate,
                    y.coordinate + 8
                );
                for j in -4..=4 {
                    let z = sb.map_to(sc, y.coordinate, j).unwrap();
                    let direct = sa.map_to(sc, x, k + j).unwrap();
                    assert_eq!(z.coordinate, direct.coordinate);
                    assert_eq!(y.carry + z.carry, direct.carry);
                }
            }
        }
    }
}

#[test]
fn extreme_sparse_and_cancellation() {
    let unit = CyclicSet::new(1, [0]).unwrap();
    let low = scale(&unit, i64::MIN);
    let high = scale(&unit, i64::MAX);
    let move_all = low.map_to(high, i64::MIN, 0).unwrap();
    assert_eq!(move_all.coordinate, i64::MAX);
    assert_eq!(move_all.carry, i128::from(i64::MAX) - i128::from(i64::MIN));
    assert_eq!(low.map_to(high, i64::MIN, i64::MIN).unwrap().coordinate, -1);
    assert_eq!(high.shift(i64::MAX, 1), Err(ScaleError::Overflow));
    assert_eq!(low.shift(i64::MIN, -1), Err(ScaleError::Overflow));
    assert_eq!(high.shift(i64::MAX, i64::MIN).unwrap().coordinate, -1);
    assert_eq!(low.shift(i64::MIN, i64::MAX).unwrap().coordinate, -1);
    let sparse = CyclicSet::new(u32::MAX, [0, u32::MAX - 1]).unwrap();
    let s = scale(&sparse, 0);
    assert_eq!(s.shift(-1, 1).unwrap().coordinate, 0);
    assert_eq!(s.shift(0, -1).unwrap().coordinate, -1);
    assert_eq!(s.shift(0, i64::MAX), Err(ScaleError::Overflow));
    assert_eq!(s.shift(0, i64::MIN), Err(ScaleError::Overflow));
}

#[test]
fn ordered_voices_and_bounds() {
    let set = CyclicSet::new(12, [0, 2, 7, 9]).unwrap();
    let s = scale(&set, 48);
    let voices = [69, 48, 48, 62, 55];
    let moves = s.map_voices(s, &voices, 1, None).unwrap();
    assert_eq!(
        moves.iter().map(|m| m.coordinate).collect::<Vec<_>>(),
        [72, 50, 50, 67, 57]
    );
    assert_eq!(
        moves.iter().map(|m| m.carry).collect::<Vec<_>>(),
        [1, 0, 0, 0, 0]
    );
    assert_eq!(
        s.map_voices(s, &[0, 2, 1], 1, None),
        Err(VoiceError::Voice {
            index: 2,
            error: ScaleError::NonMember(1)
        })
    );
    assert_eq!(
        s.map_voices(s, &[0, 127], 1, Some(0..=127)),
        Err(VoiceError::OutOfBounds {
            index: 1,
            coordinate: 129,
            output: true
        })
    );
    assert_eq!(
        s.map_voices(s, &[0, 2], -1, Some(0..=127)),
        Err(VoiceError::OutOfBounds {
            index: 0,
            coordinate: -3,
            output: true
        })
    );
    assert_eq!(
        s.map_voices(s, &[0, -3], 0, Some(0..=127)),
        Err(VoiceError::OutOfBounds {
            index: 1,
            coordinate: -3,
            output: false
        })
    );
    assert_eq!(
        s.map_voices(s, &[0, 129], 0, Some(0..=127)),
        Err(VoiceError::OutOfBounds {
            index: 1,
            coordinate: 129,
            output: false
        })
    );
    let unit = CyclicSet::new(1, [0]).unwrap();
    let u = scale(&unit, 0);
    assert_eq!(
        u.map_voices(u, &[0, i64::MAX], 1, None),
        Err(VoiceError::Voice {
            index: 1,
            error: ScaleError::Overflow
        })
    );
}

#[test]
fn musical_and_equivariance_laws() {
    let a = CyclicSet::new(12, [0, 2, 7, 9]).unwrap();
    let s = scale(&a, 48);
    let voices = [48, 55, 62, 69];
    let one = s.map_voices(s, &voices, 1, None).unwrap();
    assert_eq!(
        one.iter().map(|m| m.coordinate).collect::<Vec<_>>(),
        [50, 57, 67, 72]
    );
    assert_eq!(
        s.map_voices(s, &voices, 4, None)
            .unwrap()
            .iter()
            .map(|m| m.coordinate)
            .collect::<Vec<_>>(),
        [60, 67, 74, 81]
    );
    let b = CyclicSet::new(12, [0, 5, 8, 11]).unwrap();
    assert_eq!(
        scale(&b, 47)
            .map_voices(scale(&b, 47), &[47, 53, 60, 68], 1, None)
            .unwrap()
            .iter()
            .map(|m| m.coordinate)
            .collect::<Vec<_>>(),
        [48, 56, 65, 71]
    );
    let residues = [0, 7, 2, 9];
    for (direction, k) in [(Direction::Forward, 1), (Direction::Backward, -1)] {
        let displacements = neighbour_displacements(12, residues, direction).unwrap();
        for (x, delta) in residues.into_iter().zip(displacements) {
            assert_eq!(
                s.shift(i64::from(x), k).unwrap().coordinate,
                i64::from(x) + delta
            );
        }
    }
    for h in -15..=15 {
        let translated = a.translated(h);
        let reflected = a.reflected(h);
        let t = scale(&translated, 48 + h);
        let r = scale(&reflected, h - 48);
        for x in voices {
            for k in -5..=5 {
                let y = s.shift(x, k).unwrap().coordinate;
                assert_eq!(t.shift(x + h, k).unwrap().coordinate, y + h);
                assert_eq!(r.shift(h - x, -k).unwrap().coordinate, h - y);
            }
        }
    }
}
