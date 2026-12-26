//! Musical control transcript. Exercise all four-state cycles at fixed boundary registers.
use music_comp_mt::{
    oth::OthSymbol,
    quartal::{quartal_inversion_cycle, quartal_root, QuartalVoicedChord},
    quintal::{self as q, QuintalError, VoicedChord},
};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut log = io::BufWriter::new(io::stdout().lock());
    let root = VoicedChord::new([96, 103, 110, 117]).unwrap();
    let cycle = q::inversion_cycle(&root).unwrap();
    assert_eq!(cycle[3].pitches(), [105, 110, 120, 127]);
    assert_eq!(
        q::t1(&cycle[3]),
        Err(QuintalError::MidiPitchOutOfRange {
            voice: 3,
            pitch: 129
        })
    );
    let low = VoicedChord::new([0, 7, 14, 21]).unwrap();
    assert_eq!(
        q::t_minus1(&low),
        Err(QuintalError::MidiPitchOutOfRange {
            voice: 0,
            pitch: -3
        })
    );
    let duplicate = VoicedChord::new([0, 12, 120, 127]).unwrap();
    assert_eq!(q::t1(&duplicate), Err(QuintalError::DuplicatePitchClasses));
    assert_eq!(
        q::t_minus1(&duplicate),
        Err(QuintalError::DuplicatePitchClasses)
    );
    let mut diverge = 0;
    let mut sets = 0;
    let mut words = 0;
    for mask in 0..4096_u16 {
        if mask.count_ones() != 4 {
            continue;
        }
        let points: Vec<u8> = (0..12).filter(|i| mask & (1 << i) != 0).collect();
        let set = q::PcChord::new(points.try_into().unwrap()).unwrap();
        let q5 = set.quintal_stack();
        let q4 = set.quartal_stack();
        let dual = set.quartal_stack_from_quintal();
        writeln!(log, "{set:?} {q5:?} {q4:?} {dual:?}")?;
        if q4 != dual {
            diverge += 1;
        }
        for oct in [i8::MIN, -2, -1, 0, 3, 7, 8, 9, 10, i8::MAX] {
            let a = q::quintal_root(&set, oct);
            let b = quartal_root(&set, oct);
            writeln!(log, "roots {oct} {a:?} {b:?}")?;
        }
        if !set.is_legal() {
            continue;
        }
        sets += 1;
        for stack in [q5.unwrap(), q4.unwrap(), dual.unwrap()] {
            for bass in set.pcs() {
                let symbol = OthSymbol::from(stack).with_bass(bass).unwrap();
                for oct in [-2, -1, 0, 1, 3, 6, 7, 8, 9, 10] {
                    let placed = symbol.voicing(oct);
                    writeln!(log, "{symbol} {oct} {placed:?}")?;
                    if let Ok(v) = placed {
                        let four = QuartalVoicedChord::from_voiced(v);
                        assert_eq!(q::project(&v), Ok(set));
                        symbol.check_spacing(v).unwrap();
                        writeln!(
                            log,
                            "{:?} {:?} {:?} {:?}",
                            v.pitch_classes_in_voice_order(),
                            q::inversion_cycle(&v),
                            quartal_inversion_cycle(&four),
                            q::t1_reversal_equivalence(&v)
                        )?;
                        words += 1;
                    }
                }
            }
        }
    }
    assert_eq!((sets, diverge), (228, 13));
    writeln!(
        log,
        "{sets} legal, {diverge} divergent, {words} physical checks"
    )?;
    Ok(())
}
