//! Musical acceptance using the archived catalogue as the only data input.
//! Each pairing is named by the slot paired with zero, minus one.
mod score;
use music_comp_discrete_maths::group::{
    FiniteAction, GroupError, Permutation as P, PermutationGroup as G,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::Path,
};
type Set = [usize; 4];
fn sorted(mut a: Set) -> Set {
    a.sort_unstable();
    a
}
fn pitch_action(path: &Path) -> [usize; 4] {
    let rows = fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|line| {
            let a: Vec<usize> = line
                .split_whitespace()
                .take(4)
                .map(|n| n.parse().unwrap())
                .collect();
            <Set>::try_from(a).unwrap()
        })
        .collect::<Vec<_>>();
    let pos: BTreeMap<_, _> = rows
        .iter()
        .copied()
        .enumerate()
        .map(|(i, s)| (s, i))
        .collect();
    assert_eq!((rows.len(), pos.len()), (228, 228));
    // Two reflections generate T/I. Use a different discovery order from the source tests.
    let pc =
        |s: usize, sign: usize| P::new((0..12).map(|x| (s + sign * x) % 12).collect()).unwrap();
    let g = G::new(12, &[pc(9, 11), pc(10, 11)], 24).unwrap();
    let a = FiniteAction::new(&g, rows.len(), |p| {
        P::new(
            rows.iter()
                .map(|s| pos[&sorted(s.map(|x| p.images()[x]))])
                .collect(),
        )
        .unwrap()
    })
    .unwrap();
    let labels = (0..12)
        .flat_map(|n| [(n, 1), (n, 11)])
        .map(|(n, d)| pc(n, d))
        .collect::<BTreeSet<_>>();
    assert_eq!(labels, g.elements().iter().cloned().collect());
    let mut counts = BTreeMap::new();
    let mut orbits = BTreeSet::new();
    let mut total = 0;
    for (i, &src) in rows.iter().enumerate() {
        let mut expected = vec![Vec::new(); rows.len()];
        for (idx, p) in g.elements().iter().enumerate() {
            let n = p.images()[0];
            let up = (p.images()[1] + 12 - n) % 12 == 1;
            let dst = sorted(src.map(|x| if up { (x + n) % 12 } else { (12 + n - x) % 12 }));
            expected[pos[&dst]].push(idx);
        }
        let mut reachable = vec![];
        for (j, want) in expected.into_iter().enumerate() {
            let actual = a.transporters(i, j).unwrap().collect::<Vec<_>>();
            assert_eq!(
                actual,
                want.iter().map(|&k| &g.elements()[k]).collect::<Vec<_>>()
            );
            assert_eq!(actual.first().copied(), a.witness(i, j).unwrap());
            if !actual.is_empty() {
                reachable.push(j);
            }
            total += actual.len();
            *counts.entry(actual.len()).or_insert(0usize) += 1;
        }
        assert_eq!(reachable, a.orbit(i).unwrap());
        orbits.insert(reachable);
    }
    assert_eq!((orbits.len(), total), (14, 5472));
    assert_eq!(
        counts,
        BTreeMap::from([(0, 47592), (1, 3456), (2, 864), (4, 72)])
    );
    let order = [0, 7, 2, 9];
    let x = pos[&sorted(order)];
    let fixes = a
        .transporters(x, x)
        .unwrap()
        .cloned()
        .collect::<BTreeSet<_>>();
    assert_eq!(fixes, BTreeSet::from([pc(0, 1), pc(9, 11)]));
    let inversion = fixes.iter().find(|p| p.images()[0] == 9).unwrap();
    let reversed = order.map(|x| inversion.images()[x]);
    assert_eq!(reversed, [9, 2, 7, 0]);
    println!(
        "14 orbits, 51984 pairs {counts:?}, {total} witnesses, T0 and I9 fix the opening, I9 gives {reversed:?}"
    );
    reversed.map(|p| order.iter().position(|&v| v == p).unwrap())
}

fn slot_action() -> Vec<Set> {
    let g = G::new(
        4,
        &[
            P::new(vec![1, 2, 3, 0]).unwrap(),
            P::new(vec![1, 0, 2, 3]).unwrap(),
        ],
        24,
    )
    .unwrap();
    // A pairing partitions the binary labels into pairs with fixed nonzero XOR.
    let a = FiniteAction::new(&g, 3, |p| {
        let v = p.images();
        P::new((1..=3).map(|k| (v[0] ^ v[k]) - 1).collect()).unwrap()
    })
    .unwrap();
    assert_eq!((g.order(), a.kernel().len(), a.image_size()), (24, 4, 6));
    for i in 0..3 {
        for j in 0..3 {
            let matches: Vec<_> = a.transporters(i, j).unwrap().collect();
            let want: Vec<_> = g
                .elements()
                .iter()
                .filter(|p| {
                    let v = p.images();
                    let mut dyad = [v[0], v[i + 1]];
                    dyad.sort_unstable();
                    dyad == [0, j + 1] || dyad == [[2, 3], [1, 3], [1, 2]][j]
                })
                .collect();
            assert_eq!(matches, want);
            assert_eq!(matches.len(), 8);
            let all = matches.iter().copied().cloned().collect::<BTreeSet<_>>();
            for w in matches {
                let source = a
                    .stabilizer(i)
                    .unwrap()
                    .into_iter()
                    .map(|s| w.compose(&s).unwrap())
                    .collect::<BTreeSet<_>>();
                let target = a
                    .stabilizer(j)
                    .unwrap()
                    .into_iter()
                    .map(|s| s.compose(w).unwrap())
                    .collect::<BTreeSet<_>>();
                assert_eq!(all, source);
                assert_eq!(all, target);
            }
        }
    }
    let trivial = G::new(4, &[], 1).unwrap();
    let disjoint = FiniteAction::new(&trivial, 3, |_| P::identity(3)).unwrap();
    assert!(disjoint.transporters(0, 2).unwrap().next().is_none());
    assert!(matches!(
        disjoint.transporters(3, 4),
        Err(GroupError::PointOutOfRange {
            point: 3,
            points: 3
        })
    ));
    let orders = a
        .transporters(0, 1)
        .unwrap()
        .map(|p| p.images().try_into().unwrap())
        .collect::<Vec<Set>>();
    let maps = a
        .transporters(0, 1)
        .unwrap()
        .map(|p| a.induced(p).unwrap())
        .collect::<BTreeSet<_>>();
    assert_eq!(maps.len(), 2);
    println!(
        "Slot action: 72 witnesses, 9 pairs. Two induced maps for 0 -> 1, eight orders {orders:?}"
    );
    orders
}

fn main() {
    let args = env::args_os().collect::<Vec<_>>();
    let end = pitch_action(Path::new(&args[1]));
    let variants = slot_action();
    score::play(&variants, end, Path::new(&args[2]));
}
