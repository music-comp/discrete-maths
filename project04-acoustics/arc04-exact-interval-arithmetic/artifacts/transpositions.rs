//! External client. Verify both open stacks over all twelve roots, C3 through B3.
use music_comp_discrete_maths::ratio::PositiveRatio as Ratio;
use music_comp_mt::{
    acoustics::{HarmonicAnalysis, HarmonicOptions},
    note::Pitch,
    oth::OthSymbol,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let fifth = Ratio::new(3, 2)?;
    let octave = Ratio::new(2, 1)?;
    let fourth = octave.checked_div(fifth)?;
    let mut current = Ratio::new(16, 1)?;
    let mut partials = vec![16];
    for step in [fifth, fifth, fifth, fourth, fourth, fourth] {
        current = current.checked_mul(step)?;
        assert_eq!(current.denominator(), 1);
        partials.push(current.numerator() as usize);
    }
    assert_eq!(partials, [16, 24, 36, 54, 72, 96, 128]);
    for base in 48_u8..60 {
        let hz = 440.0 * 2.0_f64.powf((f64::from(base) - 69.0) / 12.0);
        let result = HarmonicAnalysis::from_frequency(
            hz / 16.0,
            HarmonicOptions {
                max_partial: 128,
                ..Default::default()
            },
        )?;
        let key = |n: usize| {
            result.series[n - 1]
                .midi
                .as_ref()
                .unwrap()
                .as_ref()
                .unwrap()
                .number
        };
        for (start, stride, generator) in [(0, 7, "<7,7,7>"), (3, 5, "<5,5,5>")] {
            let keys: [u8; 4] = std::array::from_fn(|i| key(partials[start + i]));
            let low = if start == 0 { base } else { base + 21 };
            assert_eq!(
                keys,
                [low, low + stride, low + 2 * stride, low + 3 * stride]
            );
            let symbol = OthSymbol::from_pitch_order(keys.map(|k| Pitch::from_u8(k % 12))).unwrap();
            assert_eq!(symbol.interval_name(), generator);
            assert_eq!(symbol.voicing((low / 12) as i8 - 1)?.pitches(), keys);
        }
        assert_eq!((key(80), key(81)), (base + 28, base + 28));
        let cents = |n: usize| result.series[n - 1].deviation_cents;
        assert!(cents(80) < 0.0 && cents(81) > 0.0);
        assert!((cents(81) - cents(80) - 1200.0 * (81.0_f64 / 80.0).log2()).abs() < 1e-9);
    }
    println!("12 roots, 24 open voicing round trips, 12 comma comparisons passed");
    Ok(())
}
