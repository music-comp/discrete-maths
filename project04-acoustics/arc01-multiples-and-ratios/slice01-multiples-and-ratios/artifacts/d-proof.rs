//! Coordinator's integer oracle. Run in the unpacked provider client.
use music_comp_discrete_maths::ratio::{PositiveRatio, multiples};
use std::num::NonZeroU32;
fn check(q: PositiveRatio, p: PositiveRatio) -> bool {
    let (a, b, c, d) = (
        q.numerator() as u128,
        q.denominator() as u128,
        p.numerator() as u128,
        p.denominator() as u128,
    );
    let mut top = a;
    let mut bottom = b;
    let mut k = 0i64;
    while top < bottom {
        top *= c;
        bottom *= d;
        k -= 1;
    }
    while top * d >= bottom * c {
        top *= d;
        bottom *= c;
        k += 1;
    }
    let got = q.reduce(p).unwrap();
    let r = got.ratio();
    assert_eq!(got.periods(), k);
    assert_eq!(
        u128::from(r.numerator()) * bottom,
        u128::from(r.denominator()) * top
    );
    let (mut u, mut v) = (r.numerator(), r.denominator());
    while v != 0 {
        (u, v) = (v, u % v);
    }
    assert_eq!(u, 1);
    k < 0
}
fn main() {
    let ratio = |a, b| PositiveRatio::new(a, b).unwrap();
    let mut count = 0;
    let mut below = 0;
    for a in 1..=20 {
        for b in 1..=20 {
            for c in 2..=8 {
                for d in 1..c {
                    if 3 * c < 4 * d {
                        continue;
                    }
                    below += u32::from(check(ratio(a, b), ratio(c, d)));
                    count += 1;
                }
            }
        }
    }
    let mut extremes = multiples(1.0, u32::MAX).unwrap();
    assert_eq!(extremes.next_back(), Some((u32::MAX, f64::from(u32::MAX))));
    assert_eq!(
        extremes.nth(u32::MAX as usize - 2),
        Some((u32::MAX - 1, f64::from(u32::MAX - 1)))
    );
    assert!(extremes.next().is_none());
    let mut indices = 0;
    for n in (1..=4096u32)
        .chain((1..=31).flat_map(|k| [(1 << k) - 1, 1 << k, (1 << k) + 1]))
        .chain([u32::MAX])
    {
        let mut period = 0;
        let mut base = 1u64;
        while base * 2 <= u64::from(n) {
            period += 1;
            base *= 2;
        }
        let reduced = PositiveRatio::octave(NonZeroU32::new(n).unwrap());
        let expected = ratio(u64::from(n), 1).reduce(ratio(2, 1)).unwrap();
        assert_eq!(expected.periods(), period);
        assert_eq!(expected.ratio(), reduced.ratio());
        assert_eq!(reduced.periods(), period);
        let mut num = u64::from(n);
        while base % 2 == 0 && num % 2 == 0 {
            base /= 2;
            num /= 2;
        }
        assert_eq!(
            (reduced.ratio().numerator(), reduced.ratio().denominator()),
            (num, base)
        );
        indices += 1;
    }
    let big = u64::MAX;
    let p = ratio(big, big - 1);
    assert_eq!(p.reduce(p).unwrap().periods(), 1);
    assert!(ratio(2, 1).reduce(p).is_err());
    assert_eq!(ratio(big - 1, big).reduce(p).unwrap().ratio(), ratio(1, 1));
    assert!(multiples(f64::MAX, 2).is_err());
    for base in [f64::from_bits(1), 0.1, 110., 415.123456789] {
        for (i, (n, x)) in multiples(base, 4096).unwrap().enumerate() {
            assert_eq!(n as usize, i + 1);
            assert_eq!(x, base * (i + 1) as f64);
        }
    }
    println!(
        "{count} rational cases, including {below} negative carries, {indices} octave indices and 16384 products passed."
    );
}
