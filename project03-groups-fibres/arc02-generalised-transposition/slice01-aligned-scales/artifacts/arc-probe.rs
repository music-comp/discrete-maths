//! Arc02 independent composition witness, fresh Sol High reviewer, 2026-12-27.
//! Run against the unpacked candidate, never the source checkout.
use music_comp_discrete_maths::{
    finite::CyclicSet,
    traversal::{PeriodicScale, RegisteredMove, ScaleError, VoiceError},
};

fn check(actual: &[RegisteredMove], input: &[i64], coordinates: &[i64], carries: &[i128]) {
    assert_eq!(actual.len(), input.len());
    assert_eq!(
        actual.iter().map(|m| m.coordinate).collect::<Vec<_>>(),
        coordinates
    );
    assert_eq!(actual.iter().map(|m| m.carry).collect::<Vec<_>>(), carries);
    for (m, &x) in actual.iter().zip(input) {
        assert_eq!(
            m.carry,
            i128::from(m.coordinate.div_euclid(8) - x.div_euclid(8))
        );
    }
}

fn main() {
    let a_set = CyclicSet::new(8, [0, 3, 5]).unwrap();
    let b_set = CyclicSet::new(8, [1, 4, 6]).unwrap();
    let c_set = CyclicSet::new(8, [0, 2, 7]).unwrap();
    let a = PeriodicScale::new(&a_set, -3).unwrap();
    let b = PeriodicScale::new(&b_set, 6).unwrap();
    let c = PeriodicScale::new(&c_set, 8).unwrap();
    // A degree indices [0, 6, -2, 0, 2]. B after offset -2:
    // [-2, 4, -4, -2, 0]. C after another +3: [1, 7, -1, 1, 3].
    let input = [-3, 13, -8, -3, 3];
    let middle = [1, 17, -4, 1, 6];
    let final_notes = [10, 26, 7, 10, 16];
    let ab = a.map_voices(b, &input, -2, None).unwrap();
    check(&ab, &input, &middle, &[1, 1, 0, 1, 0]);
    let bc = b.map_voices(c, &middle, 3, None).unwrap();
    check(&bc, &middle, &final_notes, &[1, 1, 1, 1, 2]);
    let ac = a.map_voices(c, &input, 1, None).unwrap();
    check(&ac, &input, &final_notes, &[2, 2, 1, 2, 2]);
    for i in 0..input.len() {
        assert_eq!(ab[i].carry + bc[i].carry, ac[i].carry);
    }
    assert_eq!(
        b.map_voices(a, &middle, 2, None)
            .unwrap()
            .iter()
            .map(|m| m.coordinate)
            .collect::<Vec<_>>(),
        input
    );
    let lower_c = PeriodicScale::new(&c_set, 0).unwrap();
    check(
        &a.map_voices(lower_c, &input, 1, None).unwrap(),
        &input,
        &[2, 18, -1, 2, 8],
        &[1, 1, 0, 1, 1],
    );

    let at_set = a_set.translated(5);
    let bt_set = b_set.translated(5);
    let at = PeriodicScale::new(&at_set, 2).unwrap();
    let bt = PeriodicScale::new(&bt_set, 11).unwrap();
    let translated = at.map_voices(bt, &input.map(|x| x + 5), -2, None).unwrap();
    assert_eq!(
        translated.iter().map(|m| m.coordinate).collect::<Vec<_>>(),
        middle.map(|x| x + 5)
    );
    let ar_set = a_set.reflected(0);
    let br_set = b_set.reflected(0);
    let ar = PeriodicScale::new(&ar_set, 3).unwrap();
    let br = PeriodicScale::new(&br_set, -6).unwrap();
    let reflected = ar.map_voices(br, &input.map(|x| -x), 2, None).unwrap();
    assert_eq!(
        reflected.iter().map(|m| m.coordinate).collect::<Vec<_>>(),
        middle.map(|x| -x)
    );
    assert!(matches!(
        a.map_voices(c, &input, 1, Some(-8..=25)),
        Err(VoiceError::OutOfBounds {
            index: 1,
            coordinate: 26,
            output: true
        })
    ));
    assert!(matches!(
        a.map_voices(c, &input, 1, Some(-7..=30)),
        Err(VoiceError::OutOfBounds {
            index: 2,
            coordinate: -8,
            output: false
        })
    ));
    assert!(matches!(a.shift(-2, 1), Err(ScaleError::NonMember(-2))));
    assert_eq!(
        a.shift(5, 1).unwrap(),
        RegisteredMove {
            coordinate: 8,
            carry: 1
        }
    );
    assert_eq!(
        a.shift(8, -1).unwrap(),
        RegisteredMove {
            coordinate: 5,
            carry: -1
        }
    );
    assert!(
        a.map_voices(b, &[], i64::MIN, Some(-8..=30))
            .unwrap()
            .is_empty()
    );
    println!(
        "Independent period-8 composition passed: [-3,13,-8,-3,3] -> [1,17,-4,1,6] -> [10,26,7,10,16]; origins, inverse, carries, equivariance, reflection, bounded failures and repeat order checked."
    );
}
