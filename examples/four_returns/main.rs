mod catalogue;

use catalogue::{Catalogue, Voices, matches_by_common_octave_shift};
use music_comp_discrete_maths::{
    fibre::Projection,
    graph::{CycleBasis, Graph},
    group::Permutation,
    transport::Connection,
};

struct Entry {
    lap: usize,
    step: usize,
    voices: Voices,
    spelling: String,
}

fn transcript() -> Vec<Entry> {
    let mut entries = Vec::new();
    for line in include_str!("walk.txt").lines().skip(1) {
        let (labels, rest) = line.split_once('[').expect("walk labels");
        let (tuple, spelling) = rest.split_once(']').expect("walk tuple");
        let labels: Vec<usize> = labels
            .split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect();
        let voices: Voices = tuple
            .split(',')
            .map(|s| s.trim().parse().unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        entries.push(Entry {
            lap: labels[0],
            step: labels[1],
            voices,
            spelling: spelling.trim().into(),
        });
    }
    assert_eq!(entries.len(), 49);
    assert!(!entries[0].spelling.is_empty());
    entries
}

fn edge_shift(cat: &Catalogue, from: usize, to: usize) -> i32 {
    let carried = cat.carry(cat.voices[from * 8], to).expect("legal edge");
    carried
        .iter()
        .zip(cat.voices[from * 8])
        .map(|(&a, b)| i32::from(a - b))
        .sum()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cat = Catalogue::parse()?;
    let opening = cat.opening()?;
    let (start, goal) = cat.torsor(opening)?;
    // Carry accepts exactly one removed and added class at semitone distance.
    let graph = Graph::from_predicate(cat.classes.len(), |a, b| {
        cat.carry(cat.voices[a * 8], b).is_some()
    });
    assert_eq!(graph.edge_count(), 600);
    assert!(graph.is_connected());
    let projection = Projection::new(
        cat.classes.len(),
        (0..cat.classes.len()).flat_map(|row| [row; 8]).collect(),
    )?;
    let mut checks = 0;
    let mut maps = Vec::new();
    let mut fixed_maps = Vec::new();
    for (a, b) in graph.arcs() {
        let mut images = Vec::new();
        for local in 0..8 {
            let carried = cat.carry(cat.voices[a * 8 + local], b).expect("edge carry");
            let family = local / 4;
            let matches: Vec<_> = (family * 4..family * 4 + 4)
                .filter(|&j| matches_by_common_octave_shift(carried, cat.voices[b * 8 + j]))
                .collect();
            assert_eq!(matches.len(), 1);
            assert!(matches_by_common_octave_shift(
                cat.carry(carried, a).unwrap(),
                cat.voices[a * 8 + local]
            ));
            images.push(matches[0]);
            checks += 1;
        }
        maps.push((a, b, Permutation::new(images)?));
        fixed_maps.push((a, b, Permutation::identity(8)));
    }
    assert_eq!(checks, 9600);
    let connection = Connection::new(&graph, &projection, maps)?;
    let fixed = Connection::new(&graph, &projection, fixed_maps)?;
    println!(
        "Graph {} chords, {} edges, {checks} directed voicing checks",
        cat.classes.len(),
        graph.edge_count()
    );

    let score = transcript();
    let lap: Vec<_> = score[..=12]
        .iter()
        .map(|entry| cat.row(entry.voices))
        .collect();
    assert_eq!(projection.project(start)?, opening);
    assert_eq!(lap[0], opening);
    assert_eq!(cat.voices[start], score[0].voices);
    check_midpoint(&cat, &projection, &connection, opening, start, &lap)?;
    check_returns(&cat, &graph, &connection, &fixed, opening)?;
    check_search(&cat, &graph, &projection, &connection, start, goal)?;
    replay(&cat, &connection, start, goal, &score, &lap)?;
    Ok(())
}

fn check_midpoint(
    cat: &Catalogue,
    projection: &Projection,
    connection: &Connection<'_>,
    opening: usize,
    start: usize,
    lap: &[usize],
) -> Result<(), Box<dyn std::error::Error>> {
    let forward = &lap[1..=6];
    let reverse: Vec<_> = (6..12).rev().map(|i| lap[i]).collect();
    let up_path = connection.lift(start, forward)?;
    let down_path = connection.lift(start, &reverse)?;
    let up = *up_path.last().unwrap();
    let down = *down_path.last().unwrap();
    let up_voices = forward
        .iter()
        .try_fold(cat.voices[start], |v, &r| cat.carry(v, r))
        .unwrap();
    let down_voices = reverse
        .iter()
        .try_fold(cat.voices[start], |v, &r| cat.carry(v, r))
        .unwrap();
    assert_eq!(up_voices, [48, 56, 65, 71]);
    assert_eq!(down_voices, [47, 53, 60, 68]);
    assert!(matches_by_common_octave_shift(up_voices, cat.voices[up]));
    assert!(matches_by_common_octave_shift(
        down_voices,
        cat.voices[down]
    ));
    assert_eq!(projection.project(up)?, projection.project(down)?);
    let midpoint = projection.project(up)?;
    let collection = music_comp_discrete_maths::finite::CyclicSet::new(
        12,
        cat.classes[midpoint].map(u32::from),
    )?;
    let scale = music_comp_discrete_maths::traversal::PeriodicScale::new(
        &collection,
        i64::from(down_voices[0]),
    )?;
    assert_eq!(
        down_voices.map(|v| scale.shift(i64::from(v), 1).unwrap().coordinate as i16),
        up_voices
    );
    let comparison = connection.compare(opening, forward, &reverse)?;
    assert_eq!(comparison.apply(down % 8), Some(up % 8));
    let walk = connection.walk(opening, forward)?;
    assert_eq!(walk.apply(start % 8), Some(up % 8));
    println!(
        "Midpoint forward {up_voices:?}, reverse {down_voices:?}; ranks {} and {}",
        up % 8,
        down % 8
    );
    Ok(())
}

fn check_returns(
    cat: &Catalogue,
    graph: &Graph,
    connection: &Connection<'_>,
    fixed: &Connection<'_>,
    opening: usize,
) -> Result<(), Box<dyn std::error::Error>> {
    let basis = CycleBasis::new(graph, Some(opening))?;
    assert_eq!(basis.forest().len(), 227);
    assert_eq!(basis.chords().len(), 373);
    let group = connection.holonomy(&basis, opening, 4)?;
    let fixed_group = fixed.holonomy(&basis, opening, 1)?;
    assert_eq!(group.order(), 4);
    assert_eq!(fixed_group.order(), 1);
    let frames = connection.tree_frames(&basis)?;
    let reframed = connection.reframe(&frames)?;
    for &(a, b) in basis.forest() {
        assert_eq!(*reframed.edge(a, b)?, Permutation::identity(8));
    }
    for index in 0..basis.chords().len() {
        let cycle = basis.walk(index)?;
        let sum: i32 = cycle.windows(2).map(|w| edge_shift(cat, w[0], w[1])).sum();
        assert_eq!(sum % 12, 0);
        let turns = (sum / 12).rem_euclid(4) as usize;
        let map = connection.loop_map(opening, &cycle[1..])?;
        for rank in 0..8 {
            assert_eq!(map.apply(rank), Some(rank / 4 * 4 + (rank % 4 + turns) % 4));
        }
        assert_eq!(
            fixed.loop_map(opening, &cycle[1..])?,
            Permutation::identity(8)
        );
        assert_eq!(reframed.loop_map(opening, &cycle[1..])?, map);
    }
    assert_eq!(
        reframed.holonomy(&basis, opening, 4)?.elements(),
        group.elements()
    );
    println!(
        "{} tree edges, {} fundamental cycles; common-tone group {}, fixed-index group {}",
        basis.forest().len(),
        basis.chords().len(),
        group.order(),
        fixed_group.order()
    );
    Ok(())
}

fn check_search(
    cat: &Catalogue,
    graph: &Graph,
    projection: &Projection,
    connection: &Connection<'_>,
    start: usize,
    goal: usize,
) -> Result<(), Box<dyn std::error::Error>> {
    let target = cat.voices[goal];
    let limit = 1_000_000;
    let valid = |id: usize, voices: &Voices| {
        voices.iter().all(|v| (0..=127).contains(v))
            && voices.windows(2).all(|w| w[0] < w[1])
            && matches_by_common_octave_shift(*voices, cat.voices[id])
    };
    let advance = |from: usize, voices: &Voices, to: usize| {
        let next = cat.carry(*voices, to / 8)?;
        if from / 8 == to / 8 || next.iter().zip(voices).any(|(&a, &b)| a < b) {
            return None;
        }
        Some(next)
    };
    let initial = (start, cat.voices[start]);
    assert_eq!(
        connection.shortest_lift_by(initial, initial, 1, valid, advance)?,
        Some(vec![initial])
    );
    assert_eq!(
        connection.shortest_lift_by(initial, (goal, target), 1, valid, |_, _, _| None)?,
        None
    );
    assert_eq!(
        connection.shortest_lift_by(initial, (goal, target), 1, valid, advance),
        Err(music_comp_discrete_maths::transport::SearchError::Limit { limit: 1 })
    );
    let outside = cat.voices[start].map(|p| p + 60);
    assert_eq!(
        connection.shortest_lift_by(initial, (start, outside), 0, valid, advance),
        Err(music_comp_discrete_maths::transport::SearchError::InvalidPayload { state: start })
    );
    let path = connection
        .shortest_lift_by(initial, (goal, target), limit, valid, advance)?
        .expect("ascending target reachable");
    assert_eq!(path.len(), 13);
    assert_eq!(path.last(), Some(&(goal, [50, 57, 67, 72])));
    for pair in path.windows(2) {
        let (id, voices) = pair[0];
        let (next_id, next) = pair[1];
        assert_eq!(projection.project(id)?, cat.row(voices));
        assert!(matches_by_common_octave_shift(voices, cat.voices[id]));
        assert_eq!(
            connection.lift(id, &[projection.project(next_id)?])?[1],
            next_id
        );
        assert_eq!(cat.carry(voices, next_id / 8), Some(next));
        assert_eq!(next.iter().zip(voices).map(|(&a, b)| a - b).sum::<i16>(), 1);
    }
    let lower: i16 = target
        .iter()
        .zip(cat.voices[start])
        .map(|(&a, b)| {
            assert!(a >= b);
            (a - b).abs()
        })
        .sum();
    assert_eq!(lower, 2 + 2 + 5 + 3);
    assert_eq!(graph.distance(start / 8, goal / 8)?, Some(0));
    println!(
        "Ascending search: {} moves, lower bound {lower}, base distance 0, discovery limit {limit}",
        path.len() - 1
    );
    Ok(())
}

fn replay(
    cat: &Catalogue,
    connection: &Connection<'_>,
    start: usize,
    goal: usize,
    score: &[Entry],
    lap: &[usize],
) -> Result<(), Box<dyn std::error::Error>> {
    let mut voices = cat.voices[start];
    let mut state = start;
    let repeated: Vec<_> = (0..4).flat_map(|_| lap.iter().copied().skip(1)).collect();
    let lifted = connection.lift(start, &repeated)?;
    let mut bass = vec![voices[0] % 12];
    let mut count = 1;
    for lap_number in 1..=4 {
        for (step, &row) in lap.iter().enumerate().skip(1) {
            voices = cat.carry(voices, row).expect("recorded base step");
            state = connection.lift(state, &[row])?[1];
            assert_eq!(state, lifted[count]);
            assert!(matches_by_common_octave_shift(voices, cat.voices[state]));
            let entry = &score[count];
            assert_eq!((entry.lap, entry.step), (lap_number, step));
            assert_eq!(voices, entry.voices);
            assert!(!entry.spelling.is_empty());
            count += 1;
        }
        bass.push(voices[0].rem_euclid(12));
        assert!(matches_by_common_octave_shift(voices, cat.voices[state]));
        let lap_map = connection.loop_map(start / 8, &lap[1..])?;
        assert_eq!(lap_map.apply(start % 8), Some(goal % 8));
        let mut expected = cat.voices[start];
        let scale_set = music_comp_discrete_maths::finite::CyclicSet::new(
            12,
            cat.classes[start / 8].map(u32::from),
        )?;
        let scale = music_comp_discrete_maths::traversal::PeriodicScale::new(
            &scale_set,
            i64::from(expected[0]),
        )?;
        expected = expected.map(|v| {
            scale
                .shift(i64::from(v), lap_number as i64)
                .unwrap()
                .coordinate as i16
        });
        assert_eq!(voices, expected);
    }
    assert_eq!(count, 49);
    assert_eq!(bass, [0, 2, 7, 9, 0]);
    assert_eq!(voices, [60, 67, 74, 81]);
    println!(
        "Recorded base lap replayed four times: {count} tuples, bass C D G A C, final {voices:?}"
    );
    Ok(())
}
