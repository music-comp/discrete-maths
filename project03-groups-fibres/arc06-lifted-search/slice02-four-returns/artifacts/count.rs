//! Three readings of the choices before the players, using mt-rs 0.8.0.
//! This client uses no search, transport or rank implementation.
use music_comp_mt::quintal::{BaseSpace, PcChord};
use std::collections::BTreeSet;
type Notes = [u8; 4];
fn pcs(notes: Notes) -> Notes {
    let mut s = notes.map(|p| p % 12);
    s.sort_unstable();
    s
}
#[derive(Default)]
struct Counts {
    words: u128,
    legal: u128,
    separate: u128,
}
fn enumerate(
    x: Notes,
    goal: Notes,
    alive: bool,
    separate: bool,
    excluded: &BTreeSet<Notes>,
    totals: &mut Counts,
) {
    if x == goal {
        totals.words += 1;
        totals.legal += u128::from(alive);
        totals.separate += u128::from(alive && separate);
        return;
    }
    for i in 0..4 {
        if x[i] >= goal[i] {
            continue;
        }
        let mut y = x;
        y[i] += 1;
        let set = pcs(y);
        let allowed = alive
            && y.windows(2).all(|p| p[0] < p[1])
            && PcChord::new(set).is_ok_and(|s| s.is_legal());
        enumerate(
            y,
            goal,
            allowed,
            separate && !excluded.contains(&set),
            excluded,
            totals,
        );
    }
}
fn main() {
    let mut notes = Vec::new();
    for line in include_str!("walk.txt").lines().skip(1) {
        let s = line.split_once('[').unwrap().1.split_once(']').unwrap().0;
        let row: Notes = s
            .split(", ")
            .map(|v| v.parse().unwrap())
            .collect::<Vec<u8>>()
            .try_into()
            .unwrap();
        notes.push(row);
    }
    assert_eq!(notes.len(), 49);
    let excluded: BTreeSet<_> = notes[1..12].iter().copied().map(pcs).collect();
    assert_eq!(excluded.len(), 11);
    let mut counts = Counts::default();
    enumerate(notes[0], notes[12], true, true, &excluded, &mut counts);
    assert_eq!(counts.words, 166320);
    println!(
        "All orders {}, legal {}, disjoint {}",
        counts.words, counts.legal, counts.separate
    );

    // A different counting method. Only the directed base edges are needed.
    // A closed ascent of length 12k has one compulsory endpoint in register.
    let space = BaseSpace::new();
    let n = space.len();
    let home = space
        .chord_index(&PcChord::new(pcs(notes[0])).unwrap())
        .unwrap();
    let edges: Vec<_> = space
        .arcs()
        .filter(|&(a, b)| {
            let sum = |v: usize| space.chords()[v].pcs().into_iter().sum::<u8>();
            (12 + sum(b) - sum(a)) % 12 == 1
        })
        .collect();
    assert_eq!(edges.len(), 600);
    let mut ways = vec![[0u128; 2]; n];
    ways[home] = [1, 1];
    let mut laps = 0;
    for j in 1..=48 {
        let mut next = vec![[0u128; 2]; n];
        for &(s, t) in &edges {
            for i in 0..2 {
                if i == 0 || !excluded.contains(&space.chords()[t].pcs()) {
                    next[t][i] = next[t][i].checked_add(ways[s][i]).unwrap();
                }
            }
        }
        ways = next;
        if j == 12 {
            assert_eq!(ways[home], [counts.legal, counts.separate]);
            laps = counts.legal.checked_pow(4).unwrap();
        }
        if j % 12 == 0 {
            println!("length {j} all returns {}", ways[home][0]);
        }
    }
    println!(
        "Same base lap four times {}, choose a new lap at each homecoming {laps}, unrestricted octave {}",
        counts.legal, ways[home][0]
    );
    assert_eq!(counts.legal, 30988);
    assert_eq!(ways[home][0], 280_523_624_524_772_987_585);
}
