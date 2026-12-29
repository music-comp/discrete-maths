use music_comp_discrete_maths::ratio::{PositiveRatio as Ratio, RatioError};
use std::{collections::BTreeSet, fs};

fn ratio(n: u64, d: u64) -> Ratio { Ratio::new(n, d).unwrap() }

// Oracle: form complete products before any cancellation; then reduce in u128.
// This deliberately does not share the implementation's cross-cancellation rule.
fn expected(n: u128, d: u128) -> Option<(u64, u64)> {
    let mut x = n;
    let mut y = d;
    while y != 0 { let remainder = x % y; x = y; y = remainder; }
    Some(((n / x).try_into().ok()?, (d / x).try_into().ok()?))
}

#[derive(Default)]
struct Counts { fits: usize, overflows: usize }

fn verify(actual: Result<Ratio, RatioError>, reference: Option<(u64,u64)>, counts: &mut Counts) {
    match (actual, reference) {
        (Ok(value), Some(pair)) => {
            assert_eq!((value.numerator(), value.denominator()), pair);
            assert!(pair.0 > 0 && pair.1 > 0);
            counts.fits += 1;
        }
        (Err(RatioError::RatioOverflow), None) => counts.overflows += 1,
        other => panic!("result/oracle disagreement: {other:?}"),
    }
}

fn check_pair(a: Ratio, b: Ratio, counts: &mut Counts) {
    let (an, ad) = (u128::from(a.numerator()), u128::from(a.denominator()));
    let (bn, bd) = (u128::from(b.numerator()), u128::from(b.denominator()));
    verify(a.checked_mul(b), expected(an * bn, ad * bd), counts);
    verify(a.checked_div(b), expected(an * bd, ad * bn), counts);
    verify(b.checked_div(a), expected(bn * ad, bd * an), counts);
}

fn witnesses() {
    let m = u64::MAX;
    let one = ratio(1,1);
    let fifth = ratio(3,2);
    let fourth = ratio(2,1).checked_div(fifth).unwrap();
    assert_eq!(fourth, ratio(4,3));
    assert_eq!(fifth.checked_mul(fourth), Ok(ratio(2,1)));
    assert_eq!(ratio(81,64).checked_div(ratio(5,4)), Ok(ratio(81,80)));
    assert_eq!(ratio(5,4).checked_div(ratio(81,64)), Ok(ratio(80,81)));
    let reverse_reduction = ratio(5,4).reduce(ratio(81,64)).unwrap();
    assert_eq!((reverse_reduction.ratio(), reverse_reduction.periods()), (ratio(5,4),0));
    let reverse_octave = ratio(80,81).reduce(ratio(2,1)).unwrap();
    assert_eq!((reverse_octave.ratio(), reverse_octave.periods()), (ratio(160,81),-1));
    let n = ratio(m,m-1);
    assert!(m.checked_mul(m-1).is_none());
    assert_eq!(n.checked_div(n), Ok(one));
    assert_eq!(n.checked_mul(ratio(m-1,m)), Ok(one));
    assert_eq!(ratio(35,33).checked_mul(ratio(22,21)), Ok(ratio(10,9)));
    assert_eq!(ratio(35,33).checked_div(ratio(21,22)), Ok(ratio(10,9)));
    let mut stack = one;
    for i in 1..=40 {
        stack = stack.checked_mul(fifth).unwrap();
        assert_eq!((stack.numerator(), stack.denominator()), (3_u64.pow(i), 2_u64.pow(i)));
    }
    assert_eq!(stack.checked_mul(fifth), Err(RatioError::RatioOverflow));
    assert_eq!(ratio(1,stack.numerator()).checked_mul(ratio(1,3)), Err(RatioError::RatioOverflow));
    let mut ascending = one;
    for expected in [(1,1),(3,2),(9,4),(27,8),(81,16)] {
        assert_eq!((ascending.numerator(),ascending.denominator()), expected);
        ascending = ascending.checked_mul(fifth).unwrap();
    }
    assert_eq!(ratio(81,16).checked_div(ratio(5,1)), Ok(ratio(81,80)));
    let explicit = ratio(81,16).reduce(ratio(2,1)).unwrap();
    assert_eq!((explicit.ratio(),explicit.periods()), (ratio(81,64),2));
}

fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    (*state).max(1)
}

fn main() {
    let mut values = BTreeSet::new();
    for n in 1..=24 { for d in 1..=24 { values.insert(ratio(n,d)); } }
    let mut seeds = BTreeSet::from([1,2,3,5,7,11,13,17,31,u64::MAX,u64::MAX-1,u64::MAX-2]);
    for bit in [16,31,32,48,62,63] {
        let v = 1_u64 << bit;
        seeds.extend([v-1,v,v+1]);
    }
    for &n in &seeds { for &d in &seeds { values.insert(ratio(n,d)); } }
    let mut counts = Counts::default();
    for &a in &values {
        assert_eq!(a.checked_mul(ratio(1,1)), Ok(a));
        assert_eq!(a.checked_div(ratio(1,1)), Ok(a));
        assert_eq!(a.checked_div(a), Ok(ratio(1,1)));
        for &b in &values { check_pair(a,b,&mut counts); }
    }
    let mut state = 0x6578_6163_746e_6573_u64;
    for _ in 0..50_000 {
        let a = ratio(next(&mut state),next(&mut state));
        let b = ratio(next(&mut state),next(&mut state));
        check_pair(a,b,&mut counts);
    }
    witnesses();
    let summary = format!("Independent u128 raw-product/GCD oracle: {} distinct boundary/small ratios; {} ordered pairs plus 50000 deterministic wide pairs; {} fitting operation results and {} true overflow results; product and both quotient directions. All explicit music, cancellation, nontrivial factors, register and reduction witnesses passed.\n",values.len(), values.len()*values.len(), counts.fits,counts.overflows);
    print!("{summary}");
    if let Ok(path) = std::env::var("SOL04_RESULT") { fs::write(path,summary).unwrap(); }
}
