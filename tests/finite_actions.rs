use music_comp_discrete_maths::cyclic::{CycleError, HalfTurn, centred_distance};
use music_comp_discrete_maths::finite::{ChainError, OrbitIndex, try_chain};

#[test]
fn signed_distances_match_integer_oracle() {
    for period in 1..=65_u32 {
        for from in 0..period {
            for to in 0..period {
                for tie in [HalfTurn::Negative, HalfTurn::Positive] {
                    let p = i64::from(period);
                    let forward = (i64::from(to) - i64::from(from)).rem_euclid(p);
                    let expected =
                        if forward * 2 < p || (forward * 2 == p && tie == HalfTurn::Positive) {
                            forward
                        } else {
                            forward - p
                        };
                    assert_eq!(centred_distance(period, from, to, tie), Ok(expected));
                }
            }
        }
    }
    for tie in [HalfTurn::Negative, HalfTurn::Positive] {
        assert_eq!(centred_distance(0, 8, 9, tie), Err(CycleError::ZeroPeriod));
        assert_eq!(
            centred_distance(4, 4, 5, tie),
            Err(CycleError::OutOfRange { index: 0, value: 4 })
        );
        assert_eq!(
            centred_distance(4, 0, 4, tie),
            Err(CycleError::OutOfRange { index: 1, value: 4 })
        );
        assert_eq!(centred_distance(u32::MAX, u32::MAX - 1, 0, tie), Ok(1));
        assert_eq!(centred_distance(u32::MAX, 0, u32::MAX - 1, tie), Ok(-1));
        assert_eq!(
            centred_distance(u32::MAX - 1, 0, (u32::MAX - 1) / 2, tie),
            Ok(if tie == HalfTurn::Negative {
                -2_147_483_647
            } else {
                2_147_483_647
            })
        );
    }
}

#[test]
fn labelled_images_have_stable_precedence_and_checked_invariants() {
    let mut calls = 0;
    let index = OrbitIndex::new([('a', 0), ('b', 1), ('a', 2), ('c', 3), ('d', 4)], |&rep| {
        calls += 1;
        match rep {
            0 => vec![0, 2, 2],
            1 => vec![2, 1, 3],
            2 => vec![4, 0],
            3 => vec![1, 0],
            _ => vec![],
        }
    });
    assert_eq!(calls, 5);
    assert_eq!(index.class_count(), 2);
    assert_eq!(index.lookup(&2), Some(&'a'));
    assert_eq!(index.lookup(&5), None);
    assert_eq!(
        index.classify([3, 0, 3, 4, 5, 1]),
        vec![(&'a', vec![0, 4]), (&'b', vec![3, 3, 1])]
    );
    assert_eq!(index.members(&'a').unwrap().len(), 3);
    assert_eq!(index.invariant(&'a', |n| n % 2), Some(0));
    assert_eq!(index.invariant(&'a', |n| *n), None);
    assert_eq!(index.invariant(&'c', |n| *n), None);
    assert!(index.classify([5]).is_empty());
    assert_eq!(OrbitIndex::<char, i32>::new([], |_| []).class_count(), 0);
}

#[test]
fn chains_preserve_state_and_first_typed_error_without_clone() {
    struct State(i32);
    struct Failure(i32);
    let mut calls = Vec::new();
    let trace = try_chain(State(1), [2, 3], |s, step| {
        Ok::<_, Failure>(State(s.0 + step))
    })
    .ok()
    .unwrap();
    assert_eq!(trace.iter().map(|s| s.0).collect::<Vec<_>>(), [1, 3, 6]);
    let result = try_chain(State(1), [2, 3, 4, 5], |s, step| {
        calls.push(step);
        if step == 4 {
            Err(Failure(42))
        } else {
            Ok(State(s.0 + step))
        }
    });
    let ChainError { index, error } = result.err().unwrap();
    assert_eq!((index, error.0), (2, 42));
    assert_eq!(calls, [2, 3, 4]);
    let empty = try_chain(State(9), [] as [i32; 0], |_, _| -> Result<State, Failure> {
        panic!("empty chain must not validate")
    })
    .ok()
    .unwrap();
    assert_eq!(empty[0].0, 9);
    let first = try_chain(State(1), [0], |_, _| Err::<State, _>(Failure(7)))
        .err()
        .unwrap();
    assert_eq!((first.index, first.error.0), (0, 7));
}
