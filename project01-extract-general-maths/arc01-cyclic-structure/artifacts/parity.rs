use music_comp_mt::{
    chord::Chord,
    note::{Notes, Pitch},
    quintal::{self, ChordScale},
    scale::{Direction::*, Mode as M, Scale, ScaleType as T},
};
fn main() {
    let notes = [
        "C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
    ];
    for &a in &notes {
        for &b in &notes {
            for &c in &notes {
                let name = format!("{a} {b} {c}");
                println!("{name} {:?}", Chord::from_string(&name));
            }
        }
    }
    for s in [
        "", "X Y", "B D# F#", "C, E, G", "C C", "B# C", "C G D A", "C xx yy",
    ] {
        println!("{s} {:?}", Chord::from_string(s));
    }
    let mut count = 0;
    for t in [
        T::Diatonic,
        T::MelodicMinor,
        T::HarmonicMinor,
        T::PentatonicMajor,
        T::PentatonicMinor,
        T::Blues,
        T::Chromatic,
        T::WholeTone,
        T::Octatonic,
    ] {
        for m in std::iter::once(None).chain(
            [
                M::Ionian,
                M::Dorian,
                M::Phrygian,
                M::Lydian,
                M::Mixolydian,
                M::Aeolian,
                M::Locrian,
                M::HarmonicMinor,
                M::MelodicMinor,
                M::PentatonicMajor,
                M::PentatonicMinor,
                M::Blues,
                M::Chromatic,
                M::WholeTone,
            ]
            .map(Some),
        ) {
            for i in 0..12 {
                for d in [Ascending, Descending] {
                    match Scale::new(t, Pitch::from_u8(i), 4, m, d) {
                        Ok(scale) => {
                            let abs = scale.absolute_intervals();
                            assert_eq!(scale.intervals().len(), abs.len());
                            for (j, ival) in abs.iter().enumerate() {
                                assert_eq!(
                                    ival.semitone_count,
                                    scale.intervals()[..j]
                                        .iter()
                                        .map(|x| x.semitone_count)
                                        .sum::<u8>()
                                );
                            }
                            println!(
                                "{scale:?} {abs:?} {:?} {:?}",
                                scale.notes(),
                                scale.pitch_classes_in_traversal_order()
                            );
                            count += 1;
                        }
                        Err(e) => println!("{t:?} {i} {m:?} {d:?} {e:?}"),
                    }
                }
            }
        }
    }
    eprintln!("{count} valid scales of 3240 attempts");
    let mut good = 0;
    for n in 0..12usize.pow(4) {
        let a = std::array::from_fn(|i| ((n / 12usize.pow(i as u32)) % 12) as u8);
        let got = ChordScale::new(a);
        let mut sorted = a;
        sorted.sort_unstable();
        if sorted.windows(2).all(|w| w[0] != w[1]) {
            let s = got.as_ref().unwrap();
            assert_eq!(s.pcs(), sorted);
            for (j, g) in s.steps().iter().enumerate() {
                assert_eq!(
                    *g,
                    (1..=12)
                        .find(|k| (sorted[j] + k) % 12 == sorted[(j + 1) % 4])
                        .unwrap()
                );
            }
            good += 1;
        } else {
            assert!(got.is_err());
        }
        println!("{a:?} {got:?}");
    }
    assert_eq!(good, 11880);
    let modes = quintal::all_modes();
    assert_eq!(modes.len(), 14);
    println!("{modes:?}");
    assert!(quintal::verify_multiset_uniqueness().is_err());
    println!("{:?}", quintal::verify_multiset_uniqueness());
    quintal::verify_fiber_mode_connection().unwrap();
}
