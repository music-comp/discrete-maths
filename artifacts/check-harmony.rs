//! Finite checks for the companion notes. Compile against music-comp-mt 0.7.2.
use music_comp_mt::{
    note::Pitch,
    oth::{JazzStyle, OthSymbol},
    quintal::{
        betweenness_centrality, center, classify_orbit, diameter, BaseSpace, PcStack, StackKind,
    },
};
use std::collections::{BTreeMap, BTreeSet};

fn pairs([a, b, c, d]: [u8; 4]) -> [[u8; 2]; 2] {
    let mut p = [[a, b], [c, d]];
    for dyad in &mut p {
        dyad.sort_unstable();
    }
    p.sort_unstable();
    p
}

fn check_dyads(graph: &BaseSpace) {
    let mut neighbours = BTreeMap::<_, BTreeSet<_>>::new();
    let mut pure = BTreeMap::<_, BTreeSet<_>>::new();
    let mut legal = BTreeSet::new();
    for chord in graph.chords() {
        let [u, v, w, x] = chord.pcs();
        legal.insert(chord.pcs());
        let [a, b] = pairs([u, w, v, x]);
        for (from, to) in [(a, b), (b, a)] {
            assert!(neighbours.entry(from).or_default().insert(to));
            if chord.quintal_stack().unwrap().intervals_upward_mod12() == [7; 3] {
                pure.entry(from).or_default().insert(to);
            }
        }
    }
    let mut degrees = BTreeMap::new();
    let mut counts = [0; 3];
    for (&a, partners) in &neighbours {
        let [x, y] = a;
        *degrees
            .entry(((y - x).min(12 - (y - x)), partners.len()))
            .or_insert(0) += 1;
        for &b in neighbours.keys() {
            if a >= b || a.iter().any(|p| b.contains(p)) {
                continue;
            }
            let mut union = [x, y, b[0], b[1]];
            union.sort_unstable();
            let group = if partners.contains(&b) {
                0
            } else if legal.contains(&union) {
                1
            } else {
                2
            };
            counts[group] += 1;
        }
    }
    assert_eq!(
        degrees,
        BTreeMap::from([((4, 13), 12), ((5, 16), 12), ((6, 18), 6)])
    );
    assert_eq!(counts, [228, 48, 39]);
    let fifth = |r: u8| {
        let mut d = [r % 12, (r + 7) % 12];
        d.sort_unstable();
        d
    };
    assert_eq!(pure.len(), 12);
    for r in 0..12 {
        assert_eq!(
            pure[&fifth(r)],
            BTreeSet::from([fifth(r + 2), fifth(r + 10)])
        );
    }
    let common = |g: &BTreeMap<_, BTreeSet<_>>| {
        g[&fifth(0)]
            .intersection(&g[&fifth(4)])
            .copied()
            .collect::<Vec<_>>()
    };
    assert_eq!(
        common(&neighbours),
        [[1, 8], [1, 9], [2, 8], [2, 9], [2, 10], [3, 9], [3, 10]]
    );
    assert_eq!(common(&pure), [[2, 9]]);
    let last = [fifth(0), fifth(11)];
    let mut by_purity = [0; 3];
    for h in neighbours[&last[0]].intersection(&neighbours[&last[1]]) {
        by_purity[last.iter().filter(|d| pure[*d].contains(h)).count()] += 1;
    }
    assert_eq!(by_purity, [7, 4, 0]);
    for (upper, label, jazz) in [
        ([9, 4], "G<4 b3 b4>/C", "C6"),
        ([10, 5], "G<4>/C", "C7sus4"),
        ([11, 6], "G<4 #3 #4>/C", "Cmaj7(#11,no3)"),
    ] {
        let order = [0, 7, upper[0], upper[1]];
        let s = OthSymbol::from_pitch_order(order.map(Pitch::from_u8)).unwrap();
        assert_eq!(s.ascii(), label);
        assert_eq!(s.jazz(), jazz);
    }
    println!(
        "Dyad degrees {degrees:?}, disjoint pairs {counts:?}, bar 38 via {:?}",
        common(&neighbours)
    );
}

fn main() {
    let graph = BaseSpace::new();
    check_dyads(&graph);
    let mut stacks = BTreeMap::new();
    let mut symbols = BTreeSet::new();
    let mut rooted = BTreeSet::new();
    let mut pure = 0;
    for r in 0..12 {
        for a in 6..=8 {
            for b in 6..=8 {
                for c in 6..=8 {
                    let Ok(q) = PcStack::from_intervals(StackKind::Quintal, r, [a, b, c]) else {
                        continue;
                    };
                    *stacks.entry(q.to_pc_chord().pcs()).or_insert(0usize) += 1;
                    let f = q.dual();
                    assert_eq!(f.dual(), q);
                    assert_eq!(f.intervals_upward_mod12(), [12 - c, 12 - b, 12 - a]);
                    for stack in [q, f] {
                        let pcs = stack.pitch_classes_in_stack_order();
                        for bass in pcs {
                            let s = OthSymbol::from(stack).with_bass(bass).unwrap();
                            assert_eq!(s.ascii().parse::<OthSymbol>().unwrap(), s);
                            assert_eq!(s.to_string().parse::<OthSymbol>().unwrap(), s);
                            symbols.insert(s.ascii());
                            let mut offsets = pcs.map(|x| (x + 12 - bass) % 12);
                            offsets.sort_unstable();
                            rooted.insert(offsets);
                            if [a, b, c] == [7, 7, 7] {
                                let j = (r + 2) % 12;
                                assert_eq!(j, (f.pitch_classes_in_stack_order()[0] + 5) % 12);
                                let mut relative = pcs.map(|x| (x + 12 - j) % 12);
                                relative.sort_unstable();
                                assert_eq!(relative, [0, 5, 7, 10]);
                                let text = s.jazz_with(JazzStyle::Suspended);
                                let (root, tail) = text.split_once("7sus4").unwrap();
                                assert_eq!(Pitch::try_parse(root).unwrap().as_u8(), j);
                                if j == bass {
                                    assert_eq!(tail, "");
                                } else {
                                    assert_eq!(
                                        Pitch::try_parse(tail.strip_prefix('/').unwrap())
                                            .unwrap()
                                            .as_u8(),
                                        bass
                                    );
                                }
                                pure += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(
        (
            stacks.len(),
            stacks.values().sum::<usize>(),
            symbols.len(),
            rooted.len(),
            pure
        ),
        (228, 252, 2016, 76, 96)
    );
    let mut multiplicities = BTreeMap::new();
    let mut ambiguous = BTreeMap::new();
    let mut orders = 0;
    let mut accepted = 0;
    for chord in graph.chords() {
        let pcs = chord.pcs();
        let count = stacks[&pcs];
        *multiplicities.entry(count).or_insert(0usize) += 1;
        if count > 1 {
            *ambiguous
                .entry(format!("{:?}", classify_orbit(chord)))
                .or_insert(0usize) += 1;
        }
        // Opposite points in cyclic rank, independent of the generating stack.
        let [u, v, w, x] = pcs;
        let target = pairs([u, w, v, x]);
        let mut allowed = 0;
        for a in pcs {
            for b in pcs {
                for c in pcs {
                    for d in pcs {
                        let order = [a, b, c, d];
                        let mut sorted = order;
                        sorted.sort_unstable();
                        if sorted != pcs {
                            continue;
                        }
                        orders += 1;
                        let parsed = OthSymbol::from_pitch_order(order.map(Pitch::from_u8));
                        assert_eq!(parsed.is_ok(), pairs(order) == target);
                        if let Ok(s) = parsed {
                            allowed += 1;
                            assert_eq!(s.voicing(3).unwrap().pitch_classes_in_voice_order(), order);
                        }
                    }
                }
            }
        }
        assert_eq!(allowed, 8);
        accepted += allowed;
    }
    assert_eq!((orders, accepted), (5472, 1824));
    assert_eq!(multiplicities, BTreeMap::from([(1, 204), (2, 24)]));
    assert!(!stacks.contains_key(&[0, 4, 7, 11]));
    println!("Quintal stacks per set: {multiplicities:?}. Ambiguous orbits: {ambiguous:?}");
    println!(
        "{} generator/bass symbols, {} rooted sets, {pure} pure jazz checks",
        symbols.len(),
        rooted.len()
    );
    println!("{accepted} of {orders} orders admitted. Dyad criterion matched every order.");
    let bc = betweenness_centrality(&graph);
    let largest = bc.values().copied().fold(0_f64, f64::max);
    println!(
        "Diameter {}, centre size {}, maximum normalized betweenness {:.9}",
        diameter(&graph),
        center(&graph).len(),
        largest
    );
    println!("Separated roots of two P5 dyads, C-G and (C+k)-(G+k)");
    for k in 1..=6 {
        let mut union = [0, 7, k, (k + 7) % 12];
        union.sort_unstable();
        println!(
            "k={k} {union:?} quintal stacks={}",
            stacks.get(&union).copied().unwrap_or(0)
        );
    }
}
