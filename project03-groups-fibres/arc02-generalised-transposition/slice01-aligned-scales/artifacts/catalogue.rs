//! Compare against real mt-rs without patching its released dependency.
use music_comp_discrete_maths::{
    finite::CyclicSet,
    group::{Permutation, PermutationGroup},
    traversal::PeriodicScale,
};
use music_comp_mt::{
    quartal::{quartal_inversion_cycle, quartal_root},
    quintal::*,
};

fn mapped(a: PeriodicScale<'_>, b: PeriodicScale<'_>, v: [i64; 4], k: i64) -> [i64; 4] {
    let moves = a.map_voices(b, &v, k, None).unwrap();
    assert_eq!(moves.len(), 4);
    std::array::from_fn(|j| {
        let y = moves[j].coordinate;
        assert_eq!(
            moves[j].carry,
            i128::from(y.div_euclid(12)) - i128::from(v[j].div_euclid(12))
        );
        y
    })
}
fn main() {
    let generators = [
        Permutation::new((0..12).map(|x| (x + 1) % 12).collect()).unwrap(),
        Permutation::new((0..12).map(|x| (12 - x) % 12).collect()).unwrap(),
    ];
    let ti = PermutationGroup::new(12, &generators, 24).unwrap();
    assert_eq!(ti.order(), 24);
    let mut scalar = 0;
    let mut transformed = 0;
    let mut bounded = 0;
    let mut rejected = 0;
    for chord in enumerate_all() {
        let set = CyclicSet::new(12, chord.pcs().map(u32::from)).unwrap();
        let q = inversion_cycle(&quintal_root(&chord, 3).unwrap()).unwrap();
        let f = quartal_inversion_cycle(&quartal_root(&chord, 3).unwrap())
            .unwrap()
            .map(|v| v.into_voiced());
        for voiced in q.into_iter().chain(f) {
            let input = voiced.pitches().map(i64::from);
            let scale = PeriodicScale::new(&set, input[0]).unwrap();
            for sign in [-1_i64, 1] {
                let mut reference = voiced;
                for n in 1..=8 {
                    reference = if sign == 1 {
                        t1(&reference)
                    } else {
                        t_minus1(&reference)
                    }
                    .unwrap();
                    let actual = mapped(scale, scale, input, sign * n);
                    assert_eq!(actual, reference.pitches().map(i64::from));
                    assert_eq!(mapped(scale, scale, actual, -sign * n), input);
                    scalar += 1;
                }
                for oct in -8..=8 {
                    let notes = input.map(|x| x + 12 * oct);
                    if notes.iter().any(|x| !(0..=127).contains(x)) {
                        continue;
                    }
                    let legal = VoicedChord::new(notes.map(|x| x as u8)).unwrap();
                    let reference = if sign == 1 {
                        t1(&legal)
                    } else {
                        t_minus1(&legal)
                    };
                    let result = scale.map_voices(scale, &notes, sign, Some(0..=127));
                    match reference {
                        Ok(v) => assert_eq!(
                            result
                                .unwrap()
                                .iter()
                                .map(|m| m.coordinate)
                                .collect::<Vec<_>>(),
                            v.pitches().map(i64::from)
                        ),
                        Err(_) => {
                            assert!(result.is_err());
                            rejected += 1;
                        }
                    }
                    bounded += 1;
                }
            }
            let next = t1(&voiced).unwrap().pitches().map(i64::from);
            for g in ti.elements() {
                let shift = g.images()[0] as i64;
                let sign = if g.images()[1] == (g.images()[0] + 1) % 12 {
                    1
                } else {
                    -1
                };
                let target =
                    CyclicSet::new(12, chord.pcs().map(|x| g.images()[x as usize] as u32)).unwrap();
                let transform = |x: i64| shift + sign * x;
                let dest = PeriodicScale::new(&target, transform(input[0])).unwrap();
                assert_eq!(
                    mapped(dest, dest, input.map(transform), sign),
                    next.map(transform)
                );
                transformed += 1;
            }
        }
    }
    assert_eq!((scalar, transformed), (228 * 8 * 16, 228 * 8 * 24));
    assert!(rejected > 0 && rejected < bounded);
    println!(
        "{scalar} signed shifts and inverse returns, {transformed} T/I checks, {bounded} bounded steps including {rejected} rejected"
    );

    // Two alignments of the actual Four Returns midpoint.
    let opening = CyclicSet::new(12, [0, 2, 7, 9]).unwrap();
    let middle = CyclicSet::new(12, [0, 5, 8, 11]).unwrap();
    let a = PeriodicScale::new(&opening, 48).unwrap();
    let b = PeriodicScale::new(&middle, 48).unwrap();
    let c = PeriodicScale::new(&middle, 47).unwrap();
    let start = [48, 55, 62, 69];
    let upper = mapped(a, b, start, 0);
    let lower = mapped(a, c, start, 0);
    assert_eq!(upper, [48, 56, 65, 71]);
    assert_eq!(lower, [47, 53, 60, 68]);
    assert_eq!(mapped(c, b, lower, 0), upper);
    assert_eq!(mapped(c, c, lower, 1), upper);
    assert_eq!(mapped(b, a, upper, 0), start);
    for k in -10..=10 {
        for j in -10..=10 {
            assert_eq!(
                mapped(c, a, mapped(a, c, start, k), j),
                mapped(a, a, start, k + j)
            );
        }
    }
    let mut current = start;
    for expected in [
        [50, 57, 67, 72],
        [55, 60, 69, 74],
        [57, 62, 72, 79],
        [60, 67, 74, 81],
    ] {
        current = mapped(c, a, mapped(a, b, current, 0), 0);
        assert_eq!(current, expected);
        println!("Return {current:?}");
    }
}
