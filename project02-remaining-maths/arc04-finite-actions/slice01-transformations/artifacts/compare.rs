//! Run unchanged against both revisions. Output is intentionally lossless for each comparison.
use music_comp_mt::{
    chord::{Chord, Number, Quality},
    neo_riemannian::{
        transform_chain,
        NROperation::{self, L, P, R},
    },
    note::{NoteLetter, Pitch},
    oth::OthSymbol,
    quartal::{verify_quartal_fiber_classes, QuartalOrbit},
    quintal::{self, BaseSpace, Orbit, PcChord},
};

fn words(c: &Chord, ops: &mut Vec<NROperation>) {
    match transform_chain(c, ops) {
        Ok(trace) => println!("ok {ops:?} {trace:?}"),
        Err(err) => println!("err {ops:?} {err}"),
    }
    if ops.len() < 3 {
        for op in [P, L, R] {
            ops.push(op);
            words(c, ops);
            ops.pop();
        }
    }
}

fn main() {
    let space = BaseSpace::new();
    for o in Orbit::all() {
        let q = QuartalOrbit::from_quintal(o);
        println!(
            "class {o:?} {o} {:?} {} {} {q:?} {:?} {} {}",
            o.representative(),
            o.size(),
            o.degree(),
            q.representative(),
            q.size(),
            q.degree()
        );
    }
    println!(
        "fibres {:?} {:?}",
        quintal::verify_fiber_classes(&space),
        verify_quartal_fiber_classes(&space)
    );
    let mut all = vec![];
    for mask in 0..4096_u16 {
        if mask.count_ones() != 4 {
            continue;
        }
        let pcs: Vec<u8> = (0..12).filter(|&p| mask & (1 << p) != 0).collect();
        let source = PcChord::new(pcs.try_into().unwrap()).unwrap();
        all.push(source);
        println!(
            "set {source:?} {:?} {:?}",
            quintal::classify_orbit(&source),
            space.degree(&source)
        );
        for n in 0..12 {
            for image in [
                quintal::transpose(&source, n),
                quintal::invert_transpose(&source, n),
            ] {
                println!("image {n} {image:?} {:?}", quintal::classify_orbit(&image));
            }
        }
        if let Some(stack) = source.quintal_stack() {
            let name = OthSymbol::from(stack);
            for side in [name, name.open_dual()] {
                println!(
                    "spell {side} {:?} {:?}",
                    side.open_pitches(),
                    side.natural_scale()
                );
            }
        }
    }
    assert_eq!(all.len(), 495);
    all.reverse();
    all.extend_from_within(13..164);
    println!("mixed {:?}", quintal::classify_all(&all));
    for letter in [
        NoteLetter::C,
        NoteLetter::D,
        NoteLetter::E,
        NoteLetter::F,
        NoteLetter::G,
        NoteLetter::A,
        NoteLetter::B,
    ] {
        for accidental in -2..=2 {
            let root = Pitch::new(letter, accidental);
            for (quality, number) in [
                (Quality::Major, Number::Triad),
                (Quality::Minor, Number::Triad),
                (Quality::Diminished, Number::Triad),
                (Quality::Augmented, Number::Triad),
                (Quality::Major, Number::Seventh),
                (Quality::Dominant, Number::Seventh),
            ] {
                let mut c = Chord::new(root, quality, number);
                c.set_octave(5);
                c.set_inversion(1);
                println!("start {c:?}");
                words(&c, &mut Vec::new());
            }
        }
    }
}
