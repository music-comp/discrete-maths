//! Independent packaged public-client review, Sol pair gate, 27 December 2026.
use music_comp_discrete_maths::ratio::{multiples, PositiveRatio, RatioError};
use std::num::NonZeroU32;

fn fraction(n: u64, d: u64) -> PositiveRatio { PositiveRatio::new(n, d).unwrap() }
fn gcd(mut n: u128, mut d: u128) -> u128 {
    while d != 0 { (n,d) = (d,n%d); }
    n
}

// Search exact powers, independently of the implementation's stepwise reducer.
// Bounds below ensure every power and comparison fits u128.
fn oracle(n: u64, d: u64, a: u64, b: u64) -> (u128,u128,i64) {
    for magnitude in 0..=40_u32 {
        for sign in [1_i64,-1] {
            if magnitude == 0 && sign < 0 { continue; }
            let Some(pa) = u128::from(a).checked_pow(magnitude) else { continue; };
            let Some(pb) = u128::from(b).checked_pow(magnitude) else { continue; };
            let (p,q) = if sign > 0 { (pa,pb) } else { (pb,pa) };
            let Some(rn) = u128::from(n).checked_mul(q) else { continue; };
            let Some(rd) = u128::from(d).checked_mul(p) else { continue; };
            let Some(left) = rn.checked_mul(u128::from(b)) else { continue; };
            let Some(right) = rd.checked_mul(u128::from(a)) else { continue; };
            if rn >= rd && left < right {
                let g = gcd(rn,rd);
                return (rn/g,rd/g,i64::from(magnitude)*sign);
            }
        }
    }
    panic!("oracle bounds exceeded {n}/{d} period {a}/{b}");
}

fn main() {
    let mut cases=0;
    for a in 2..=8_u64 {
        for b in 1..a {
            for n in 1..=32_u64 {
                for d in 1..=32_u64 {
                    let (rn,rd,k) = oracle(n,d,a,b);
                    let actual = fraction(n,d).reduce(fraction(a,b));
                    if rn <= u128::from(u64::MAX) && rd <= u128::from(u64::MAX) {
                        let actual = actual.unwrap();
                        assert_eq!((u128::from(actual.ratio().numerator()),u128::from(actual.ratio().denominator()),actual.periods()),(rn,rd,k),"{n}/{d} period {a}/{b}");
                    } else { assert_eq!(actual,Err(RatioError::RatioOverflow)); }
                    cases+=1;
                }
            }
        }
    }
    let mut integers=0;
    for n in (1..=100_000_u32).chain((1..32).flat_map(|bit| {let p=1_u32<<bit; [p-1,p,p+1]})).chain([u32::MAX]) {
        let r=PositiveRatio::octave(NonZeroU32::new(n).unwrap());
        let f=r.ratio();
        assert!(f.numerator()>=f.denominator() && f.numerator()<2*f.denominator());
        assert_eq!(gcd(u128::from(f.numerator()),u128::from(f.denominator())),1);
        assert_eq!(u128::from(n)*u128::from(f.denominator()),u128::from(f.numerator())*(1_u128<<r.periods()));
        assert_eq!(fraction(u64::from(n),1).reduce(fraction(2,1)).unwrap(),r);
        integers+=1;
    }
    for (n,d) in [(u64::MAX,1),(1,u64::MAX),(u64::MAX,u64::MAX-1),(u64::MAX-1,u64::MAX)] {
        for (a,b) in [(2,1),(3,1),(3,2)] {
            if let Ok(r)=fraction(n,d).reduce(fraction(a,b)) {
                let f=r.ratio();
                assert!(f>=fraction(1,1) && f<fraction(a,b));
                assert_eq!(gcd(u128::from(f.numerator()),u128::from(f.denominator())),1);
            }
        }
    }
    let m=u64::MAX;
    let near=fraction(m,m-1);
    assert_eq!(near.reduce(near).unwrap().ratio(),fraction(1,1));
    assert_eq!(fraction(m-1,m).reduce(near).unwrap().periods(),-1);
    assert_eq!(fraction(2,1).reduce(near),Err(RatioError::RatioOverflow));
    assert_eq!(fraction(1,2).reduce(near),Err(RatioError::RatioOverflow));
    assert_eq!(PositiveRatio::new(0,1),Err(RatioError::ZeroComponent));
    assert_eq!(PositiveRatio::new(1,0),Err(RatioError::ZeroComponent));
    for p in [fraction(1,1),fraction(1,2)] { assert_eq!(fraction(2,1).reduce(p),Err(RatioError::InvalidPeriod)); }
    let choices=[1,u64::MAX,u64::MAX-1,1_u64<<63];
    for a in choices { for b in choices {for c in choices {for d in choices {
        assert_eq!(fraction(a,b).cmp(&fraction(c,d)),(u128::from(a)*u128::from(d)).cmp(&(u128::from(c)*u128::from(b))));
    }}}}
    for base in [110.0,0.1,110.125,f64::from_bits(1)] {
        let mut it=multiples(base,4096).unwrap();
        for i in 1..=4096 { assert_eq!(it.next(),Some((i,f64::from(i)*base))); }
        assert_eq!(it.next(),None); assert_eq!(it.next_back(),None);
    }
    let mut terminal=multiples(0.5,u32::MAX).unwrap();
    assert_eq!(terminal.nth((u32::MAX-1) as usize),Some((u32::MAX,f64::from(u32::MAX)*0.5)));
    assert_eq!(terminal.next(),None); assert_eq!(terminal.next_back(),None);
    let mut reverse=multiples(1.0,u32::MAX).unwrap();
    assert_eq!(reverse.nth_back((u32::MAX-1) as usize),Some((1,1.0)));
    assert_eq!(reverse.next_back(),None); assert_eq!(reverse.next(),None);
    for base in [0.0,-0.0,-1.0,f64::NAN,f64::INFINITY,f64::NEG_INFINITY] {
        assert_eq!(multiples(base,1).unwrap_err(),RatioError::InvalidBase);
    }
    assert_eq!(multiples(1.0,0).unwrap_err(),RatioError::ZeroMaximum);
    assert_eq!(multiples(f64::MAX,2).unwrap_err(),RatioError::ProductOverflow);
    assert_eq!(multiples(f64::MAX,1).unwrap().next(),Some((1,f64::MAX)));
    println!("independent provider oracle: {cases} rational power searches; {integers} integer reconstructions; ordering, cancellation, overflow and terminal iterators passed");
}
