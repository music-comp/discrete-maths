//! All twelve chromatic tonics and all fourteen modes on each side of the pivot query.
use music_comp_mt::{harmony::pivot_chords, note::Pitch, scale::Mode::*};
use std::io::{self, Write};
fn main() -> io::Result<()> {
    let modes = [
        Ionian,
        Dorian,
        Phrygian,
        Lydian,
        Mixolydian,
        Aeolian,
        Locrian,
        HarmonicMinor,
        MelodicMinor,
        PentatonicMajor,
        PentatonicMinor,
        Blues,
        Chromatic,
        WholeTone,
    ];
    let mut out = io::BufWriter::new(io::stdout().lock());
    let keys: Vec<_> = (0..12)
        .flat_map(|pc| modes.map(|mode| (Pitch::from_u8(pc), mode)))
        .collect();
    let mut n = 0;
    for &(a, am) in &keys {
        for &(b, bm) in &keys {
            let pivots = pivot_chords(a, am, b, bm);
            n += pivots.len();
            writeln!(out, "{a:?} {am:?} {b:?} {bm:?} {pivots:?}")?;
        }
    }
    writeln!(
        out,
        "{} ordered queries, {n} returned pivots",
        keys.len() * keys.len()
    )
}
