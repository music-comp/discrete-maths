//! Export the two seeds for each pitch-class set in mt-rs catalogue order.
use music_comp_mt::{
    quartal::quartal_root,
    quintal::{BaseSpace, quintal_root},
};

fn main() {
    let space = BaseSpace::new();
    assert_eq!(space.len(), 228);
    for chord in space.chords() {
        let fifths = quintal_root(chord, 3).unwrap().pitches();
        let fourths = quartal_root(chord, 3).unwrap().into_voiced().pitches();
        let row = chord
            .pcs()
            .into_iter()
            .chain(fifths)
            .chain(fourths)
            .map(|v| v.to_string())
            .collect::<Vec<_>>();
        println!("{}", row.join(" "));
    }
}
