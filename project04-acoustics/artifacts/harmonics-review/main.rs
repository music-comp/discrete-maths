//! Two open stacks and two ways to arrive at E in one harmonic series.
use music_comp_discrete_maths::{
    logarithmic::{PeriodicGrid, log2_ratio},
    ratio::PositiveRatio as Ratio,
};
use music_comp_mt::{
    acoustics::{HarmonicAnalysis, HarmonicOptions, HarmonicSeries, PeriodicTuning},
    note::Pitch,
    oth::OthSymbol,
    scale::RegisteredScale,
};

fn ratio(n: u64, d: u64) -> Ratio {
    Ratio::new(n, d).unwrap()
}

fn dual_stacks() {
    let options = HarmonicOptions {
        max_partial: 128,
        ..Default::default()
    };
    let c3 = HarmonicAnalysis::from_note("C3", options)
        .unwrap()
        .metadata
        .fundamental
        .frequency_hz;
    let analysis = HarmonicAnalysis::from_frequency(c3 / 16.0, options).unwrap();
    let row = |n: usize| &analysis.series[n - 1];
    let pitch = |n| row(n).midi.as_ref().unwrap().as_ref().unwrap().number;
    for (partials, step, name, expected) in [
        ([16, 24, 36, 54], ratio(3, 2), "C⟨5⟩", [48, 55, 62, 69]),
        ([54, 72, 96, 128], ratio(4, 3), "A⟨4⟩", [69, 74, 79, 84]),
    ] {
        for pair in partials.windows(2) {
            assert_eq!(ratio(pair[1] as u64, pair[0] as u64), step);
        }
        let notes = partials.map(pitch);
        assert_eq!(notes, expected);
        let symbol = OthSymbol::from_pitch_order(notes.map(|n| Pitch::from_u8(n % 12))).unwrap();
        assert_eq!(symbol.to_string(), name);
        println!("{symbol}  partials {partials:?}  nearest MIDI {notes:?}");
    }
    assert_eq!(row(128).frequency_hz, 8.0 * row(16).frequency_hz);
    assert_eq!(ratio(81, 54), ratio(3, 2));
    assert_eq!(ratio(80, 16), ratio(5, 1));
    for (n, octave_ratio) in [(80, ratio(5, 4)), (81, ratio(81, 64))] {
        assert_eq!(pitch(n), 76);
        let r = row(n);
        assert_eq!((r.note.name.as_str(), r.note.octave), ("E", 5));
        assert_eq!(
            ratio(r.reduced_ratio.numerator, r.reduced_ratio.denominator),
            octave_ratio
        );
        println!(
            "{n}  E5  {:.6} Hz  {:+.6} cents",
            r.frequency_hz, r.deviation_cents
        );
    }
    let cents = 1200.0 * log2_ratio(row(81).frequency_hz, row(80).frequency_hz).unwrap();
    assert!((cents - 1200.0 * (81.0_f64 / 80.0).log2()).abs() < 1e-9);
    assert!((row(81).deviation_cents - row(80).deviation_cents - cents).abs() < 1e-9);
    println!("81/80  {cents:.6} cents");
}

fn transport(pcs: &[u8], ratios: &[f64]) -> usize {
    let scale = RegisteredScale::new(pcs.iter().copied(), 48).unwrap();
    let grid = PeriodicGrid::new(100., 2., ratios).unwrap();
    let labels = vec!["degree"; pcs.len()];
    let tuning = PeriodicTuning::new(100., 2., ratios, &labels).unwrap();
    let value = |i| grid.value(i).unwrap();
    let distance = |i: i32, s: i32| 1200.0 * log2_ratio(value(i + s), value(i)).unwrap();
    let n = pcs.len() as i32;
    let key =
        |i: i32| 48 + 12 * i64::from(i.div_euclid(n)) + i64::from(pcs[i.rem_euclid(n) as usize]);
    let mut count = 0;
    for i in -8..=8 {
        let row = tuning
            .compare(&HarmonicSeries::new(value(i), 1).unwrap())
            .unwrap()
            .remove(0);
        assert_eq!(
            (row.index, row.degree, row.period_index),
            (i, i.rem_euclid(n) as usize, i.div_euclid(n))
        );
        assert!(row.deviation_cents.abs() < 1e-9);
        assert!((distance(i, n) - 1200.0).abs() < 1e-9);
        for s in -6..=6 {
            let moved = scale.shift(key(i), i64::from(s)).unwrap().coordinate;
            assert_eq!(moved, key(i + s));
            for t in -6..=6 {
                assert_eq!(
                    scale.shift(moved, i64::from(t)).unwrap().coordinate,
                    key(i + s + t)
                );
                assert!((distance(i, s + t) - distance(i, s) - distance(i + s, t)).abs() < 1e-9);
                count += 1;
            }
        }
    }
    count
}

fn main() {
    dual_stacks();
    let count = transport(&[0, 7], &[1., 1.5])
        + transport(&[0, 2, 7, 9], &[1., 9. / 8., 3. / 2., 27. / 16.])
        + transport(
            &[0, 2, 4, 5, 7, 9, 11],
            &[1., 9. / 8., 5. / 4., 4. / 3., 3. / 2., 5. / 3., 15. / 8.],
        );
    println!("{count} signed two-step compositions");
    exact_intervals();
}

// Independent reference for a proposed interface. Widen both products
// before reduction, unlike the library's private cross-cancelling helper.
fn product(x: Ratio, y: Ratio) -> Option<Ratio> {
    let n = u128::from(x.numerator()) * u128::from(y.numerator());
    let d = u128::from(x.denominator()) * u128::from(y.denominator());
    let (mut a, mut b) = (n, d);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    Some(ratio((n / a).try_into().ok()?, (d / a).try_into().ok()?))
}

fn quotient(x: Ratio, y: Ratio) -> Option<Ratio> {
    product(x, ratio(y.denominator(), y.numerator()))
}

fn exact_intervals() {
    let one = ratio(1, 1);
    let fifth = ratio(3, 2);
    let octave = ratio(2, 1);
    let fourth = quotient(octave, fifth).unwrap();
    assert_eq!(fourth, ratio(4, 3));
    assert_eq!(product(fifth, fourth), Some(octave));
    let mut interval = one;
    for n in [16, 24, 36, 54, 81] {
        assert_eq!(interval, ratio(n, 16));
        if n < 81 {
            interval = product(interval, fifth).unwrap();
        }
    }
    let e = interval.reduce(octave).unwrap();
    assert_eq!((e.ratio(), e.periods()), (ratio(81, 64), 2));
    let other = ratio(5, 1).reduce(octave).unwrap().ratio();
    assert_eq!(quotient(e.ratio(), other), Some(ratio(81, 80)));
    assert_eq!(quotient(other, e.ratio()), Some(ratio(80, 81)));
    // Reduction gives a quotient only if exactly one period is removed.
    let forward = e.ratio().reduce(other).unwrap();
    assert_eq!((forward.ratio(), forward.periods()), (ratio(81, 80), 1));
    let reverse = other.reduce(e.ratio()).unwrap();
    assert_eq!((reverse.ratio(), reverse.periods()), (other, 0));

    let x = ratio(u64::MAX, u64::MAX - 1);
    assert!(x.numerator().checked_mul(x.denominator()).is_none());
    assert_eq!(quotient(x, x), Some(one));
    assert_eq!(x.reduce(x).unwrap().ratio(), one);
    let mut power = one;
    for _ in 0..40 {
        power = product(power, fifth).unwrap();
    }
    assert_eq!(power, ratio(3_u64.pow(40), 2_u64.pow(40)));
    assert_eq!(product(power, fifth), None);
    println!("Exact reference: fourth, stacked fifths, both comma directions and overflow checked");
}
