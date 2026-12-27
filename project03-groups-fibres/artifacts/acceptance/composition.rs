use midly::{MidiMessage, Smf, Timing, TrackEventKind};
use music_comp_discrete_maths::{
    fibre::{Projection, Torsor},
    finite::CyclicSet,
    graph::{CycleBasis, Graph},
    group::{FiniteAction, Permutation, PermutationGroup},
    transport::Connection,
    traversal::PeriodicScale,
};
use std::{env, fs, path::PathBuf};

type Voice = [i64; 4];
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn verify_midi(bytes: &[u8], replay: &[Voice]) -> Result<()> {
    let midi = Smf::parse(bytes)?;
    assert!(matches!(midi.header.timing, Timing::Metrical(ticks) if ticks.as_int() == 480));
    assert_eq!(midi.tracks.len(), 5);
    for (slot, track) in midi.tracks.iter().skip(1).enumerate() {
        // The change at the end of each lap lands on beat 16, after the wait.
        let mut expected = Vec::new();
        let mut previous = None;
        for (i, row) in replay.iter().enumerate() {
            if previous != Some(row[slot]) {
                let tick = ((i / 12 * 16 + i % 12) * 480) as u32;
                if let Some(key) = previous {
                    expected.push((tick, false, key));
                }
                expected.push((tick, true, row[slot]));
                previous = Some(row[slot]);
            }
        }
        expected.push((68 * 480, false, previous.ok_or("empty replay")?));
        let mut actual = Vec::new();
        let mut tick = 0;
        let mut active = None;
        for event in track {
            tick += event.delta.as_int();
            if let TrackEventKind::Midi { channel, message } = event.kind {
                assert_eq!(channel.as_int() as usize, slot);
                match message {
                    MidiMessage::NoteOn { key, vel } => {
                        assert_ne!(vel.as_int(), 0);
                        assert!(active.replace(key.as_int()).is_none());
                        actual.push((tick, true, i64::from(key.as_int())));
                    }
                    MidiMessage::NoteOff { key, .. } => {
                        assert_eq!(active.take(), Some(key.as_int()));
                        actual.push((tick, false, i64::from(key.as_int())));
                    }
                    _ => {}
                }
            }
        }
        assert!(active.is_none());
        assert_eq!(tick, 68 * 480);
        assert_eq!(actual, expected);
        assert_eq!(actual.iter().filter(|e| e.1).count(), 13);
    }
    println!("MIDI matches replay: 13 attacks and matched timed releases per part");
    Ok(())
}

fn quotient(v: Voice) -> Voice {
    let octave = v[0].div_euclid(12) * 12;
    v.map(|x| x - octave)
}
fn classes(v: Voice) -> [i64; 4] {
    let mut pcs = v.map(|x| x.rem_euclid(12));
    pcs.sort();
    pcs
}
fn scalar(set: [i64; 4], v: Voice, k: i64) -> Result<Voice> {
    let s = CyclicSet::new(12, set.map(|x| x as u32))?;
    let scale = PeriodicScale::new(&s, set[0])?;
    let mut result = v;
    for x in &mut result {
        *x = scale.shift(*x, k)?.coordinate;
    }
    Ok(result)
}
// Carry the moving player's slot across a common-tone edge.
fn carry(v: Voice, target: [i64; 4]) -> Option<(Voice, i64)> {
    let before = classes(v);
    let removed: Vec<_> = before
        .iter()
        .filter(|x| !target.contains(x))
        .copied()
        .collect();
    let added: Vec<_> = target
        .iter()
        .filter(|x| !before.contains(x))
        .copied()
        .collect();
    if removed.len() != 1 || added.len() != 1 {
        return None;
    }
    let delta = match (added[0] - removed[0]).rem_euclid(12) {
        1 => 1,
        11 => -1,
        _ => return None,
    };
    let mut next = v;
    let slot = v.iter().position(|x| x.rem_euclid(12) == removed[0])?;
    next[slot] += delta;
    Some((next, delta))
}
fn main() -> Result<()> {
    let dir = PathBuf::from(
        env::args_os()
            .nth(1)
            .ok_or("supply four_returns directory")?,
    );
    let catalogue = fs::read_to_string(dir.join("catalogue.txt"))?;
    let rows: Vec<Vec<i64>> = catalogue
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.split_whitespace().map(str::parse).collect())
        .collect::<std::result::Result<_, _>>()?;
    assert!(rows.iter().all(|r| r.len() == 12));
    let sets: Vec<[i64; 4]> = rows.iter().map(|r| r[..4].try_into().unwrap()).collect();
    assert_eq!(sets.len(), 228);
    let locate = |pcs: [i64; 4]| sets.iter().position(|s| *s == pcs);
    let transform = |pcs: [i64; 4], p: &Permutation| {
        let mut image = pcs.map(|x| p.images()[x as usize] as i64);
        image.sort();
        image
    };
    let rotation = Permutation::new((0..12).map(|x| (x + 1) % 12).collect())?;
    let inversion = Permutation::new((0..12).map(|x| (12 - x) % 12).collect())?;
    let group = PermutationGroup::new(12, &[rotation, inversion], 24)?;
    let action = FiniteAction::new(&group, sets.len(), |p| {
        Permutation::new(
            sets.iter()
                .map(|s| locate(transform(*s, p)).unwrap())
                .collect(),
        )
        .unwrap()
    })?;
    let wanted = locate([0, 2, 7, 9]).ok_or("opening absent")?;
    let origin = *action.orbit(wanted)?.iter().min().unwrap();
    let witness = action
        .witness(origin, wanted)?
        .ok_or("opening unreachable")?;
    let opening = action.induced(witness).unwrap().apply(origin).unwrap();
    assert_eq!(opening, wanted);
    println!(
        "T/I witness {:?}: catalogue {origin} -> {opening}; orbit {}, stabilizer {}",
        witness.images(),
        action.orbit(opening)?.len(),
        action.stabilizer(opening)?.len()
    );

    // Each seed defines an independent family modulo a common octave.
    // Successor order is used for both families, even for the quartal seed.
    let mut voices = Vec::new();
    for (pcs, row) in sets.iter().zip(&rows) {
        for seed in [&row[4..8], &row[8..12]] {
            let seed: Voice = seed.try_into()?;
            for k in 0..4 {
                let v = quotient(scalar(*pcs, seed, k)?);
                assert_eq!(classes(v), *pcs);
                voices.push(v);
            }
        }
    }
    let projection = Projection::new(sets.len(), (0..sets.len()).flat_map(|i| [i; 8]).collect())?;
    let opening_voice = [48, 55, 62, 69];
    let start = projection
        .fibre(opening)?
        .iter()
        .copied()
        .find(|i| voices[*i] == quotient(opening_voice))
        .ok_or("opening seed absent")?;
    let section_ids: Vec<_> = (0..sets.len()).map(|i| 8 * i).collect();
    let section = projection.section(&section_ids)?;
    assert_eq!(section.states()[opening], start);
    let cycle = Permutation::new(vec![1, 2, 3, 0])?;
    let cyclic = PermutationGroup::new(4, &[cycle], 4)?;
    let cyclic_action = FiniteAction::new(&cyclic, 4, Clone::clone)?;
    let local = Projection::new(1, vec![0; 4])?;
    let torsor = Torsor::new(&local, 0, &cyclic_action)?;
    let target_voice = scalar(sets[opening], opening_voice, 1)?;
    let target = projection
        .fibre(opening)?
        .iter()
        .copied()
        .find(|i| voices[*i] == quotient(target_voice))
        .unwrap();
    let movement = torsor.relative(start % 4, target % 4)?;
    assert_eq!(torsor.apply(start % 4, movement)?, target % 4);

    let graph = Graph::from_predicate(sets.len(), |a, b| carry(sets[a], sets[b]).is_some());
    assert_eq!((graph.edge_count(), graph.vertex_count()), (600, 228));
    let mut edges = Vec::new();
    for (a, b) in graph.arcs() {
        let images = (0..8)
            .map(|rank| {
                let v = voices[8 * a + rank];
                let next = quotient(carry(v, sets[b]).unwrap().0);
                let matches: Vec<_> = (0..8).filter(|r| voices[8 * b + r] == next).collect();
                assert_eq!(matches.len(), 1);
                matches[0]
            })
            .collect();
        edges.push((a, b, Permutation::new(images)?));
    }
    let connection = Connection::new(&graph, &projection, edges)?;
    let transcript = fs::read_to_string(dir.join("walk.txt"))?;
    let rows: Vec<Voice> = transcript
        .lines()
        .filter_map(|line| {
            let (_, rest) = line.split_once('[')?;
            let (numbers, _) = rest.split_once(']')?;
            let v: Vec<i64> = numbers
                .split(',')
                .map(|x| x.trim().parse())
                .collect::<std::result::Result<_, _>>()
                .ok()?;
            v.try_into().ok()
        })
        .collect();
    assert_eq!(rows.len(), 49);
    assert_eq!(rows[0], opening_voice);
    let lap: Vec<usize> = rows[..=12]
        .iter()
        .map(|v| locate(classes(*v)).unwrap())
        .collect();
    assert_eq!(lap[0], opening);
    assert_eq!(lap[12], opening);
    let forward = &lap[1..=6];
    let backward: Vec<_> = lap[6..12].iter().rev().copied().collect();
    let arrive_a = connection.lift(start, forward)?;
    let arrive_b = connection.lift(start, &backward)?;
    let a = *arrive_a.last().unwrap();
    let b = *arrive_b.last().unwrap();
    let physical_route = |destinations: &[usize]| -> Result<Voice> {
        let mut v = opening_voice;
        for &destination in destinations {
            v = carry(v, sets[destination])
                .ok_or("invalid midpoint edge")?
                .0;
        }
        Ok(v)
    };
    assert_eq!(physical_route(forward)?, [48, 56, 65, 71]);
    assert_eq!(physical_route(&backward)?, [47, 53, 60, 68]);
    assert_eq!(voices[a], quotient([48, 56, 65, 71]));
    assert_eq!(voices[b], quotient([47, 53, 60, 68]));
    assert_eq!(
        quotient(scalar(sets[lap[6]], [47, 53, 60, 68], 1)?),
        voices[a]
    );
    let comparison = connection.compare(opening, forward, &backward)?;
    println!(
        "Midpoint {:?} / {:?}, relative {:?}",
        voices[a],
        voices[b],
        comparison.images()
    );

    let basis = CycleBasis::new(&graph, Some(opening))?;
    assert_eq!(basis.chords().len(), 373);
    let frames = connection.tree_frames(&basis)?;
    let flat = connection.reframe(&frames)?;
    let mut sums = Vec::new();
    for i in 0..basis.chords().len() {
        let walk = basis.walk(i)?;
        let sum: i64 = walk
            .windows(2)
            .map(|e| carry(sets[e[0]], sets[e[1]]).unwrap().1)
            .sum();
        assert_eq!(sum % 12, 0);
        let map = connection.loop_map(walk[0], &walk[1..])?;
        for r in 0..8 {
            assert_eq!(
                map.apply(r),
                Some((r / 4) * 4 + (r as i64 + sum / 12).rem_euclid(4) as usize)
            );
        }
        let reframed = flat.loop_map(walk[0], &walk[1..])?;
        assert_eq!(
            reframed,
            frames[walk[0]]
                .compose(&map)?
                .compose(&frames[walk[0]].inverse())?
        );
        sums.push(sum);
    }
    assert_eq!(connection.holonomy(&basis, opening, 4)?.order(), 4);
    assert_eq!(flat.holonomy(&basis, opening, 4)?.order(), 4);
    for &(x, y) in basis.forest() {
        assert_eq!(flat.edge(x, y)?, &Permutation::identity(8));
    }
    let fixed = Connection::new(
        &graph,
        &projection,
        graph.arcs().map(|(x, y)| (x, y, Permutation::identity(8))),
    )?;
    assert_eq!(fixed.holonomy(&basis, opening, 1)?.order(), 1);
    let loop_map = connection.loop_map(opening, &lap[1..])?;
    assert_eq!(loop_map.apply(start % 8), Some(target % 8));
    println!(
        "{} fundamental signed sums checked; lap {:?}",
        sums.len(),
        loop_map.images()
    );

    let lower_bound: i64 = opening_voice
        .iter()
        .zip(target_voice)
        .map(|(a, b)| b - a)
        .sum();
    assert_eq!(lower_bound, 12);
    let path = connection
        .shortest_lift_by(
            (start, opening_voice),
            (target, target_voice),
            1_000_000,
            |id, v: &Voice| {
                classes(*v) == sets[id / 8]
                    && quotient(*v) == voices[id]
                    && v.iter().all(|x| (0..=127).contains(x))
                    && v.windows(2).all(|w| w[0] < w[1])
                    && v.iter().zip(target_voice).all(|(x, t)| *x <= t)
            },
            |id, v, next| {
                let (moved, delta) = carry(*v, sets[next / 8])?;
                (delta == 1 && id / 8 != next / 8).then_some(moved)
            },
        )?
        .ok_or("no ascending path")?;
    assert_eq!(path.len() as i64 - 1, lower_bound);
    assert_eq!(graph.distance(opening, opening)?, Some(0));
    println!(
        "Shortest ascent {} moves, goal {:?}",
        path.len() - 1,
        target_voice
    );

    // Replay the archived base destinations independently of the search path.
    let mut v = opening_voice;
    let mut id = start;
    let mut replay = vec![v];
    let mut bass = vec![v[0]];
    for _ in 0..4 {
        for pair in lap.windows(2) {
            v = carry(v, sets[pair[1]]).ok_or("invalid archived edge")?.0;
            let rank = connection.edge(pair[0], pair[1])?.apply(id % 8).unwrap();
            id = 8 * pair[1] + rank;
            assert_eq!(quotient(v), voices[id]);
            replay.push(v);
        }
        bass.push(v[0]);
    }
    assert_eq!(replay, rows);
    assert_eq!(bass, [48, 50, 55, 57, 60]);
    assert_eq!(v, opening_voice.map(|x| x + 12));
    assert_eq!(id, start);
    println!("49 ordered rows match; bass {bass:?}; final {v:?}");
    verify_midi(&fs::read(dir.join("Four-returns.mid"))?, &replay)?;
    Ok(())
}
