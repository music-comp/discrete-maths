//! Independent Arc06 public client. Written before the final committed pin.
//! Run with the catalogue file as its sole argument. No implementation module
//! or shipped performance helper is imported.

use std::{
    cell::Cell,
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
};

use music_comp_discrete_maths::{
    fibre::Projection,
    graph::Graph,
    group::Permutation,
    transport::{Connection, SearchError},
};

type Fallible<T> = Result<T, Box<dyn Error + Send + Sync>>;
type Notes = [i32; 4];
type Pcs = [i32; 4];

fn small_registered_return() -> Fallible<()> {
    // Nonconsecutive global IDs in each fibre deliberately prevent conflating
    // a global state, its base point and its local rank.
    let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)])?;
    let projection = Projection::new(3, vec![2, 0, 1, 0, 2, 1])?;
    let id = Permutation::new(vec![0, 1])?;
    let swap = Permutation::new(vec![1, 0])?;
    let connection = Connection::new(
        &graph,
        &projection,
        [
            (0, 1, id.clone()),
            (1, 0, id.clone()),
            (1, 2, id.clone()),
            (2, 1, id),
            (2, 0, swap.clone()),
            (0, 2, swap),
        ],
    )?;
    let valid = |_: usize, register: &u8| *register <= 6;
    let clockwise = |source: usize, register: &u8, target: usize| {
        let from = projection.project(source).expect("checked source");
        let to = projection.project(target).expect("checked target");
        (to == (from + 1) % 3).then(|| register + 1)
    };
    assert_eq!(connection.shortest_lift(1, 1, 1)?, Some(vec![1]));
    let expected = vec![(1, 0), (2, 1), (0, 2), (3, 3), (5, 4), (4, 5), (1, 6)];
    assert_eq!(
        connection.shortest_lift_by((1, 0), (1, 6), 7, valid, clockwise)?,
        Some(expected)
    );
    assert!(matches!(
        connection.shortest_lift_by((1, 0), (1, 6), 6, valid, clockwise),
        Err(SearchError::Limit { limit: 6 })
    ));
    assert_eq!(
        connection.shortest_lift_by((1, 0), (1, 3), usize::MAX, valid, clockwise)?,
        None
    );
    assert_eq!(
        connection
            .shortest_lift_by((1, 0), (3, 3), 4, valid, clockwise)?
            .expect("one lap")
            .len(),
        4
    );
    assert!(matches!(
        connection.shortest_lift_by((1, 0), (1, 0), 0, valid, clockwise),
        Err(SearchError::Limit { limit: 0 })
    ));
    assert!(matches!(
        connection.shortest_lift_by((6, 0), (1, 0), 0, valid, clockwise),
        Err(SearchError::Transport(_))
    ));
    assert!(matches!(
        connection.shortest_lift_by((1, 7), (6, 0), 0, valid, clockwise),
        Err(SearchError::InvalidPayload { state: 1 })
    ));
    assert!(matches!(
        connection.shortest_lift_by((1, 0), (6, 7), 0, valid, clockwise),
        Err(SearchError::Transport(_))
    ));
    assert!(matches!(
        connection.shortest_lift_by((1, 0), (1, 7), 0, valid, clockwise),
        Err(SearchError::InvalidPayload { state: 1 })
    ));
    println!(
        "small return: zero finite moves, six registered moves, seven discoveries; direction/budget/validation checks passed"
    );
    Ok(())
}

fn first_goal_stops_siblings() -> Fallible<()> {
    let graph = Graph::new(4, &[(0, 2), (0, 1), (2, 3), (1, 3)])?;
    let projection = Projection::new(4, vec![0, 1, 2, 3])?;
    let labels = graph.arcs().map(|(a, b)| (a, b, Permutation::identity(1)));
    let connection = Connection::new(&graph, &projection, labels)?;
    let calls = Cell::new(0);
    let answer = connection.shortest_lift_by(
        (0, ()),
        (1, ()),
        2,
        |_, _| true,
        |_, _, _| {
            calls.set(calls.get() + 1);
            Some(())
        },
    )?;
    assert_eq!(answer, Some(vec![(0, ()), (1, ())]));
    assert_eq!(
        calls.get(),
        1,
        "goal must stop before the second sibling policy"
    );
    assert_eq!(
        connection.shortest_lift(0, 3, usize::MAX)?,
        Some(vec![0, 1, 3])
    );
    println!("diamond: ascending-base tie and immediate goal stop passed");
    Ok(())
}

#[derive(Debug)]
struct Row {
    pcs: Pcs,
    seeds: [Notes; 2],
}

fn read_catalogue(path: &str) -> Fallible<Vec<Row>> {
    let text = fs::read_to_string(path)?;
    let rows = text
        .lines()
        .map(|line| -> Fallible<Row> {
            let values = line
                .split_whitespace()
                .map(str::parse::<i32>)
                .collect::<Result<Vec<_>, _>>()?;
            assert_eq!(values.len(), 12, "four classes and two four-voice seeds");
            let pcs = values[..4].try_into()?;
            let seeds = [values[4..8].try_into()?, values[8..12].try_into()?];
            Ok(Row { pcs, seeds })
        })
        .collect::<Fallible<Vec<_>>>()?;
    assert_eq!(rows.len(), 228);
    assert_eq!(
        rows.iter().map(|r| r.pcs).collect::<BTreeSet<_>>().len(),
        228
    );
    for row in &rows {
        assert!(row.pcs.windows(2).all(|p| p[0] < p[1]));
        for notes in row.seeds {
            assert_eq!(pitch_set(notes), row.pcs);
        }
    }
    Ok(rows)
}

fn pitch_set(notes: Notes) -> Pcs {
    let mut result = notes.map(|n| n.rem_euclid(12));
    result.sort();
    result
}

fn normal(notes: Notes) -> Notes {
    let octave = notes[0].div_euclid(12) * 12;
    notes.map(|n| n - octave)
}

fn successor(notes: Notes, pcs: Pcs) -> Notes {
    notes.map(|n| {
        n + (1..=12)
            .find(|d| pcs.contains(&(n + d).rem_euclid(12)))
            .expect("nonempty collection")
    })
}

fn edge_motion(from: Pcs, to: Pcs) -> Option<(i32, i32)> {
    let gone = from
        .into_iter()
        .filter(|p| !to.contains(p))
        .collect::<Vec<_>>();
    let arrived = to
        .into_iter()
        .filter(|p| !from.contains(p))
        .collect::<Vec<_>>();
    if gone.len() != 1 || arrived.len() != 1 {
        return None;
    }
    let delta = match (arrived[0] - gone[0]).rem_euclid(12) {
        1 => 1,
        11 => -1,
        _ => return None,
    };
    Some((gone[0], delta))
}

fn carry(notes: Notes, from: Pcs, to: Pcs) -> Option<Notes> {
    let (gone, delta) = edge_motion(from, to)?;
    let mut answer = notes;
    let voice = answer.iter().position(|n| n.rem_euclid(12) == gone)?;
    answer[voice] += delta;
    Some(answer)
}

// Every monotone semitone route to a fixed target has the same length, its
// coordinate displacement sum. Layered DP therefore counts *all* shortest
// ascents without running graph BFS or using connection labels/ranks.
fn monotone_count(start: Notes, goal: Notes, legal: &BTreeSet<Pcs>) -> (usize, u128, usize) {
    assert!(start.iter().zip(goal).all(|(a, b)| *a <= b));
    let distance = start.iter().zip(goal).map(|(a, b)| (b - a) as usize).sum();
    let mut layer = BTreeMap::from([(start, 1_u128)]);
    let mut discovered = 1;
    for _ in 0..distance {
        let mut next = BTreeMap::<Notes, u128>::new();
        for (notes, count) in layer {
            for voice in 0..4 {
                if notes[voice] == goal[voice] {
                    continue;
                }
                let mut candidate = notes;
                candidate[voice] += 1;
                if candidate.windows(2).all(|p| p[0] < p[1])
                    && legal.contains(&pitch_set(candidate))
                {
                    let entry = next.entry(candidate).or_default();
                    *entry = entry.checked_add(count).expect("u128 path count overflow");
                }
            }
        }
        discovered += next.len();
        layer = next;
    }
    (distance, layer.get(&goal).copied().unwrap_or(0), discovered)
}

fn musical_cross_check(rows: &[Row]) -> Fallible<()> {
    let mut reps = Vec::<Notes>::new();
    for row in rows {
        for seed in row.seeds {
            let mut notes = seed;
            for _ in 0..4 {
                reps.push(normal(notes));
                notes = successor(notes, row.pcs);
            }
            assert_eq!(notes, seed.map(|n| n + 12));
        }
    }
    let edges = (0..rows.len())
        .flat_map(|a| {
            (a + 1..rows.len())
                .filter_map(move |b| edge_motion(rows[a].pcs, rows[b].pcs).map(|_| (a, b)))
        })
        .collect::<Vec<_>>();
    assert_eq!(edges.len(), 600);
    let graph = Graph::new(rows.len(), &edges)?;
    let projection = Projection::new(rows.len(), (0..reps.len()).map(|id| id / 8).collect())?;
    let mut labels = Vec::new();
    for (from, to) in graph.arcs() {
        let mut images = Vec::new();
        for rank in 0..8 {
            let transported = normal(
                carry(reps[from * 8 + rank], rows[from].pcs, rows[to].pcs).expect("adjacent sets"),
            );
            let family_start = to * 8 + (rank / 4) * 4;
            let found = (family_start..family_start + 4)
                .filter(|&id| reps[id] == transported)
                .collect::<Vec<_>>();
            assert_eq!(found.len(), 1, "unique target within the same family");
            images.push(found[0] - to * 8);
        }
        labels.push((from, to, Permutation::new(images)?));
    }
    let connection = Connection::new(&graph, &projection, labels)?;
    let legal = rows.iter().map(|r| r.pcs).collect::<BTreeSet<_>>();
    let start = [48, 55, 62, 69];
    let start_base = rows
        .iter()
        .position(|r| r.pcs == pitch_set(start))
        .expect("opening set");
    let start_rank = (0..4)
        .find(|rank| reps[start_base * 8 + rank] == normal(start))
        .expect("quintal opening");
    let start_id = start_base * 8 + start_rank;
    for goal in [[50, 57, 67, 72], [60, 67, 74, 81]] {
        let goal_base = rows
            .iter()
            .position(|r| r.pcs == pitch_set(goal))
            .expect("goal set");
        let goal_rank = (0..4)
            .find(|rank| reps[goal_base * 8 + rank] == normal(goal))
            .expect("goal in family");
        let goal_id = goal_base * 8 + goal_rank;
        let (distance, count, dp_states) = monotone_count(start, goal, &legal);
        assert!(count > 0, "independent monotone attainment");
        assert_eq!(distance, if goal == [50, 57, 67, 72] { 12 } else { 48 });
        assert_eq!(graph.distance(start_base, goal_base)?, Some(0));
        let valid = |id: usize, notes: &Notes| {
            normal(*notes) == reps[id]
                && notes
                    .iter()
                    .zip(start)
                    .zip(goal)
                    .all(|((n, lo), hi)| lo <= *n && *n <= hi)
        };
        let ascend = |source: usize, notes: &Notes, target: usize| {
            let from = source / 8;
            let to = target / 8;
            let (_, delta) = edge_motion(rows[from].pcs, rows[to].pcs)?;
            (delta == 1)
                .then(|| carry(*notes, rows[from].pcs, rows[to].pcs))
                .flatten()
        };
        let path = connection
            .shortest_lift_by(
                (start_id, start),
                (goal_id, goal),
                usize::MAX,
                valid,
                ascend,
            )?
            .expect("independent DP found attainment");
        assert_eq!(path.len(), distance + 1);
        assert_eq!(path.first(), Some(&(start_id, start)));
        assert_eq!(path.last(), Some(&(goal_id, goal)));
        for pair in path.windows(2) {
            let changes = pair[0]
                .1
                .iter()
                .zip(pair[1].1)
                .map(|(a, b)| b - a)
                .collect::<Vec<_>>();
            assert_eq!(changes.iter().filter(|&&d| d == 1).count(), 1);
            assert!(changes.iter().all(|&d| d == 0 || d == 1));
            assert_eq!(projection.project(pair[1].0)?, pair[1].0 / 8);
            assert_eq!(normal(pair[1].1), reps[pair[1].0]);
        }
        if distance == 48 {
            assert_eq!(goal_id, start_id);
            assert_eq!(
                connection.shortest_lift(start_id, goal_id, 1)?,
                Some(vec![start_id])
            );
        }
        assert!(matches!(
            connection.shortest_lift_by((start_id, start), (goal_id, goal), 1, valid, ascend),
            Err(SearchError::Limit { limit: 1 })
        ));
        let impossible = |source: usize, notes: &Notes, target: usize| {
            let next = ascend(source, notes, target)?;
            (next.iter().all(|n| *n <= 69)).then_some(next)
        };
        assert_eq!(
            connection.shortest_lift_by(
                (start_id, start),
                (goal_id, goal),
                usize::MAX,
                valid,
                impossible
            )?,
            None
        );
        println!(
            "catalogue: {distance} moves, {count} shortest ascents, {dp_states} monotone DP states, base distance zero, exact registered endpoint"
        );
    }
    println!(
        "catalogue: 228 sets, 600 edges, 1824 finite representatives; all directed maps independently built"
    );
    Ok(())
}

fn main() -> Fallible<()> {
    let path = std::env::args().nth(1).ok_or("supply catalogue.txt")?;
    small_registered_return()?;
    first_goal_stops_siblings()?;
    musical_cross_check(&read_catalogue(&path)?)?;
    Ok(())
}
