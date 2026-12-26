//! Reconstruct candidate layers and all ranked answers on the low-register frontier.
use music_comp_mt::{
    harmonize::{harmonize_melody, DualityScope, HarmonizeOptions, MelodyInput},
    quartal::quartal_orbits_by_betweenness,
    quintal::{geodesic_distribution, BaseSpace},
};
use std::{
    collections::BTreeSet,
    io::{self, Write},
};
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut duplicates = 0;
    let mut count = 0;
    for scope in [
        DualityScope::QuintalOnly,
        DualityScope::QuartalOnly,
        DualityScope::Both,
    ] {
        let run = |melody: Vec<u8>, k| {
            harmonize_melody(
                MelodyInput::Pitches(melody),
                HarmonizeOptions {
                    duality: scope,
                    k,
                    top_voice_offset: 0,
                    melody_octave: 4,
                },
            )
        };
        let mut first = None;
        for t in 0..=255u8 {
            match run(vec![t], usize::MAX) {
                Err(e) => writeln!(out, "{scope:?} {t} {e:?}")?,
                Ok(paths) => {
                    let layer: Vec<_> = paths.iter().map(|x| x.chords()[0].pitches()).collect();
                    assert!(!layer.is_empty());
                    assert!(layer.iter().all(|v| v[3] == t));
                    count += layer.len();
                    duplicates += layer.len() - layer.iter().collect::<BTreeSet<_>>().len();
                    writeln!(out, "{scope:?} {t} {layer:?}")?;
                    if first.is_none() {
                        first = Some((t, layer))
                    }
                }
            }
        }
        let (t, a) = first.unwrap();
        let b = run(vec![t + 1], usize::MAX).unwrap();
        let mut direct = Vec::new();
        for (j, next) in b.iter().enumerate() {
            let v = next.chords()[0].pitches();
            for (i, u) in a.iter().enumerate() {
                let cost: u64 = (0..4).map(|n| u64::from(v[n].abs_diff(u[n]))).sum();
                direct.push((cost, j, i, *u, v))
            }
        }
        direct.sort();
        let ranked = run(vec![t, t + 1], direct.len() + 1).unwrap();
        assert_eq!(ranked.len(), direct.len());
        for (h, (cost, _, _, u, v)) in ranked.iter().zip(&direct) {
            assert_eq!(h.total_movement() as u64, *cost);
            assert_eq!([h.chords()[0].pitches(), h.chords()[1].pitches()], [*u, *v]);
        }
        writeln!(out, "frontier {scope:?} {t} {direct:?}")?;
        for melody in [
            vec![69, 69, 69],
            vec![69, 72, 74, 79, 81],
            vec![t, 0],
            vec![0, 128],
            vec![],
        ] {
            for k in [0, 1, 8, 25] {
                let r = run(melody.clone(), k);
                writeln!(out, "{scope:?} {melody:?} {k} {r:?}")?;
            }
        }
    }
    let space = BaseSpace::new();
    let mut ties = 0;
    for chord in space.chords() {
        let dist = geodesic_distribution(&space, chord).unwrap();
        assert_eq!(dist.per_chord.len(), 227);
        ties += dist
            .buckets
            .iter()
            .filter(|b| b.max_chords.len() > 1)
            .count();
        writeln!(out, "{dist:?}")?;
    }
    for (orbit, score) in quartal_orbits_by_betweenness(&space) {
        writeln!(out, "{orbit:?} {score:.12}")?;
    }
    writeln!(
        out,
        "{count} placements {duplicates} repeated occurrences {ties} tied distance buckets"
    )?;
    Ok(())
}
