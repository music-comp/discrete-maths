//! Independent Arc02 oracle. No production traversal/legality helpers used for expected values.
use music_comp_discrete_maths::graph::{Graph, GraphError};
use music_comp_mt::oth::{DyadSpace, HeldDyadError, PcDyad};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
type Adj = Vec<Vec<bool>>;
fn edges(a: &Adj) -> Vec<(usize, usize)> {
    (0..a.len())
        .flat_map(|i| (i + 1..a.len()).filter_map(move |j| a[i][j].then_some((i, j))))
        .collect()
}
fn closure(a: &Adj, removed: Option<usize>) -> Adj {
    let n = a.len();
    let mut r = a.clone();
    for i in 0..n {
        r[i][i] = true;
    }
    if let Some(v) = removed {
        for i in 0..n {
            r[v][i] = false;
            r[i][v] = false;
        }
    }
    for k in 0..n {
        for i in 0..n {
            for j in 0..n {
                r[i][j] |= r[i][k] && r[k][j];
            }
        }
    }
    r
}
fn cuts(a: &Adj, s: usize, t: usize) -> Option<Vec<usize>> {
    if !closure(a, None)[s][t] {
        return None;
    }
    Some(
        (0..a.len())
            .filter(|&v| v != s && v != t && !closure(a, Some(v))[s][t])
            .collect(),
    )
}
fn routes(a: &Adj, s: usize, t: usize) -> Vec<Vec<usize>> {
    let n = a.len();
    let mut d = vec![usize::MAX / 4; n];
    d[t] = 0;
    // Bellman-Ford style relaxation independently establishes route lengths.
    for _ in 0..n {
        for i in 0..n {
            for j in 0..n {
                if a[i][j] {
                    d[i] = d[i].min(d[j] + 1);
                }
            }
        }
    }
    if d[s] >= usize::MAX / 4 {
        return vec![];
    }
    fn visit(a: &Adj, d: &[usize], t: usize, p: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        let v = *p.last().unwrap();
        if v == t {
            out.push(p.clone());
            return;
        }
        for w in 0..a.len() {
            if a[v][w] && d[w] + 1 == d[v] {
                p.push(w);
                visit(a, d, t, p, out);
                p.pop();
            }
        }
    }
    let mut out = vec![];
    visit(a, &d, t, &mut vec![s], &mut out);
    // Contract order: recursively compare reversed paths by source BFS discovery rank.
    let mut rank = vec![usize::MAX; n];
    rank[s] = 0;
    let mut q = VecDeque::from([s]);
    let mut next = 1;
    while let Some(v) = q.pop_front() {
        for w in 0..n {
            if a[v][w] && rank[w] == usize::MAX {
                rank[w] = next;
                next += 1;
                q.push_back(w);
            }
        }
    }
    out.sort_by_key(|p| p.iter().rev().map(|&v| rank[v]).collect::<Vec<_>>());
    out
}
fn graph_checks() {
    let (mut graphs, mut subsets, mut subpairs, mut parentpairs, mut errors) = (0, 0, 0, 0, 0);
    for n in 0usize..=5 {
        let possibles: Vec<_> = (0..n)
            .flat_map(|i| (i + 1..n).map(move |j| (i, j)))
            .collect();
        for mask in 0usize..1 << possibles.len() {
            graphs += 1;
            let mut a = vec![vec![false; n]; n];
            for (bit, &(i, j)) in possibles.iter().enumerate() {
                if mask >> bit & 1 != 0 {
                    a[i][j] = true;
                    a[j][i] = true;
                }
            }
            let expected_edges = edges(&a);
            let g = Graph::new(n, &expected_edges).unwrap();
            for s in 0..n {
                for t in 0..n {
                    assert_eq!(
                        g.separators_between(s, t).unwrap(),
                        cuts(&a, s, t),
                        "parent graph n={n} mask={mask} {s}->{t}"
                    );
                    parentpairs += 1;
                }
            }
            for sm in 0usize..1 << n {
                subsets += 1;
                let vertices: Vec<_> = (0..n).filter(|&v| sm >> v & 1 != 0).collect();
                let mut input: Vec<_> = vertices.iter().rev().copied().collect();
                if let Some(&v) = vertices.first() {
                    input.push(v);
                    input.push(v);
                }
                let induced = g.induced_subgraph(&input).unwrap();
                assert_eq!(induced.parent_vertices(), vertices);
                let m = vertices.len();
                let sub: Adj = vertices
                    .iter()
                    .map(|&i| vertices.iter().map(|&j| a[i][j]).collect())
                    .collect();
                assert_eq!(induced.graph().vertex_count(), m);
                assert_eq!(induced.graph().edges().collect::<Vec<_>>(), edges(&sub));
                assert_eq!(induced.graph().edge_count(), edges(&sub).len());
                for v in 0..n + 2 {
                    assert_eq!(
                        induced.local_index(v),
                        vertices.iter().position(|&w| v == w)
                    );
                }
                assert_eq!(induced.local_index(usize::MAX), None);
                for s in 0..m {
                    for t in 0..m {
                        let expected = routes(&sub, s, t);
                        assert_eq!(
                            induced.graph().shortest_paths(s, t).unwrap(),
                            expected,
                            "routes n={n} mask={mask} subset={sm} {s}->{t}"
                        );
                        let mapped: Vec<Vec<_>> = expected
                            .iter()
                            .map(|p| p.iter().map(|&v| vertices[v]).collect())
                            .collect();
                        for p in mapped {
                            assert_eq!(p.first(), Some(&vertices[s]));
                            assert_eq!(p.last(), Some(&vertices[t]));
                            for w in p.windows(2) {
                                assert!(a[w[0]][w[1]]);
                            }
                        }
                        assert_eq!(
                            induced.graph().separators_between(s, t).unwrap(),
                            cuts(&sub, s, t)
                        );
                        subpairs += 1;
                    }
                }
                for (s, t, bad) in [(m, m + 1, m), (m + 1, m, m + 1)] {
                    assert_eq!(
                        induced.graph().separators_between(s, t),
                        Err(GraphError::VertexOutOfRange {
                            vertex: bad,
                            vertex_count: m
                        })
                    );
                    assert_eq!(
                        induced.graph().shortest_paths(s, t),
                        Err(GraphError::VertexOutOfRange {
                            vertex: bad,
                            vertex_count: m
                        })
                    );
                    errors += 2;
                }
                if m > 0 {
                    assert_eq!(
                        induced.graph().separators_between(0, m),
                        Err(GraphError::VertexOutOfRange {
                            vertex: m,
                            vertex_count: m
                        })
                    );
                    errors += 1;
                }
                assert_eq!(g.edges().collect::<Vec<_>>(), expected_edges);
                assert_eq!(g.vertex_count(), n);
            }
            for input in [vec![n + 1, n], vec![n, n + 1], vec![usize::MAX, n]] {
                let bad = input[0];
                assert!(
                    matches!(g.induced_subgraph(&input),Err(GraphError::VertexOutOfRange{vertex,vertex_count}) if vertex==bad && vertex_count==n)
                );
                errors += 1;
            }
            if n > 0 {
                assert!(
                    matches!(g.induced_subgraph(&[0,n+1,n]),Err(GraphError::VertexOutOfRange{vertex,vertex_count}) if vertex==n+1&&vertex_count==n)
                );
                errors += 1;
            }
        }
    }
    println!(
        "generic: graphs={graphs} subsets={subsets} parent_pairs={parentpairs} induced_pairs={subpairs} error_checks={errors}"
    );
}
fn legal(p: [u8; 4]) -> bool {
    // Exhaust all 24 four-note traversal permutations; quintal step domain is 6..=8.
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                for d in 0..4 {
                    if [a, b, c, d].into_iter().collect::<BTreeSet<_>>().len() != 4 {
                        continue;
                    }
                    let q = [p[a], p[b], p[c], p[d]];
                    if q.windows(2)
                        .all(|w| (6..=8).contains(&((w[1] + 12 - w[0]) % 12)))
                    {
                        return true;
                    }
                }
            }
        }
    }
    false
}
fn adjacent(a: &[u8; 4], b: &[u8; 4]) -> bool {
    let x: Vec<_> = a.iter().filter(|v| !b.contains(v)).copied().collect();
    let y: Vec<_> = b.iter().filter(|v| !a.contains(v)).copied().collect();
    x.len() == 1 && y.len() == 1 && matches!((x[0] + 12 - y[0]) % 12, 1 | 11)
}
fn dyad(p: [u8; 2]) -> PcDyad {
    PcDyad::new(p).unwrap()
}
fn music_checks() {
    let mut chords = vec![];
    for a in 0..12 {
        for b in a + 1..12 {
            for c in b + 1..12 {
                for d in c + 1..12 {
                    let p = [a, b, c, d];
                    if legal(p) {
                        chords.push(p);
                    }
                }
            }
        }
    }
    assert_eq!(chords.len(), 228);
    let formal: Vec<_> = chords
        .iter()
        .map(|p| [[p[0], p[2]], [p[1], p[3]]])
        .collect();
    let dyads: Vec<_> = (0u8..12)
        .flat_map(|a| (a + 1..12).filter_map(move |b| (4..=8).contains(&(b - a)).then_some([a, b])))
        .collect();
    assert_eq!(dyads.len(), 30);
    let mut chord_edges = BTreeSet::new();
    for i in 0..228 {
        for j in i + 1..228 {
            if adjacent(&chords[i], &chords[j]) {
                chord_edges.insert((i, j));
            }
        }
    }
    assert_eq!(chord_edges.len(), 600);
    let base = music_comp_mt::quintal::BaseSpace::new();
    assert_eq!(
        base.chords().iter().map(|c| c.pcs()).collect::<Vec<_>>(),
        chords
    );
    assert_eq!(
        base.arcs().filter(|(i, j)| i < j).collect::<BTreeSet<_>>(),
        chord_edges
    );

    let space = DyadSpace::default();
    assert_eq!(
        space.dyads().iter().map(|p| p.pcs()).collect::<Vec<_>>(),
        dyads
    );
    let (mut occurrences, mut pairs, mut directed_moves, mut errors) = (0, 0, 0, 0);
    let mut partition = BTreeMap::new();
    let mut wraps = 0;
    let mut unreachable_pairs = 0;
    for &h in &dyads {
        let mut members = vec![];
        for (i, p) in formal.iter().enumerate() {
            if p.contains(&h) {
                let partner = if p[0] == h { p[1] } else { p[0] };
                members.push((partner, i));
            }
        }
        members.sort();
        let partners: Vec<_> = members.iter().map(|&(p, _)| p).collect();
        let n = partners.len();
        occurrences += n;
        let mut a = vec![vec![false; n]; n];
        for i in 0..n {
            for j in i + 1..n {
                let x = members[i].1.min(members[j].1);
                let y = members[i].1.max(members[j].1);
                if chord_edges.contains(&(x, y)) {
                    a[i][j] = true;
                    a[j][i] = true;
                    *partition.entry((x, y)).or_insert(0) += 1;
                }
            }
        }
        let held = space.holding(dyad(h));
        assert_eq!(held.held().pcs(), h);
        assert_eq!(
            held.partners().iter().map(|p| p.pcs()).collect::<Vec<_>>(),
            partners
        );
        for s in 0..n {
            let want: Vec<_> = (0..n)
                .filter(|&t| a[s][t])
                .map(|t| dyad(partners[t]))
                .collect();
            assert_eq!(held.neighbours(dyad(partners[s])).unwrap(), want);
            directed_moves += want.len();
            for t in 0..n {
                let expected: Vec<Vec<_>> = routes(&a, s, t)
                    .into_iter()
                    .map(|p| p.into_iter().map(|v| dyad(partners[v])).collect())
                    .collect();
                let actual = held.shortest_paths(dyad(partners[s]), dyad(partners[t]));
                if expected.is_empty() {
                    unreachable_pairs += 1;
                    assert!(matches!(actual, Err(HeldDyadError::Unreachable)));
                    assert!(matches!(
                        held.separators_between(dyad(partners[s]), dyad(partners[t])),
                        Err(HeldDyadError::Unreachable)
                    ));
                } else {
                    assert_eq!(
                        actual.unwrap(),
                        expected,
                        "held {h:?} {:?}->{:?}",
                        partners[s],
                        partners[t]
                    );
                    let required: Vec<_> = cuts(&a, s, t)
                        .unwrap()
                        .into_iter()
                        .map(|v| dyad(partners[v]))
                        .collect();
                    assert_eq!(
                        held.separators_between(dyad(partners[s]), dyad(partners[t]))
                            .unwrap(),
                        required
                    );
                }
                pairs += 1;
            }
        }
        for &(i, j) in &edges(&a) {
            let x: Vec<_> = partners[i]
                .iter()
                .filter(|v| !partners[j].contains(v))
                .copied()
                .collect();
            let y: Vec<_> = partners[j]
                .iter()
                .filter(|v| !partners[i].contains(v))
                .copied()
                .collect();
            assert_eq!(x.len(), 1);
            assert_eq!(y.len(), 1);
            if [x[0], y[0]].into_iter().collect::<BTreeSet<_>>() == BTreeSet::from([0, 11]) {
                wraps += 1;
            }
        }
        let nonpartners: Vec<_> = dyads
            .iter()
            .copied()
            .filter(|p| !partners.contains(p))
            .collect();
        for &bad in &nonpartners {
            let b = dyad(bad);
            assert!(matches!(held.neighbours(b),Err(HeldDyadError::NotPartner(x)) if x==b));
            errors += 1;
            for &bad2 in &nonpartners {
                let c = dyad(bad2);
                assert!(
                    matches!(held.shortest_paths(b,c),Err(HeldDyadError::NotPartner(x))if x==b)
                );
                assert!(
                    matches!(held.separators_between(b,c),Err(HeldDyadError::NotPartner(x))if x==b)
                );
                errors += 2;
            }
            for &good in &partners {
                let g = dyad(good);
                for (s, t, w) in [(b, g, b), (g, b, b)] {
                    assert!(
                        matches!(held.shortest_paths(s,t),Err(HeldDyadError::NotPartner(x))if x==w)
                    );
                    assert!(
                        matches!(held.separators_between(s,t),Err(HeldDyadError::NotPartner(x))if x==w)
                    );
                    errors += 2;
                }
            }
        }
        if h == [0, 7] {
            let p = held.shortest_paths(dyad([2, 9]), dyad([6, 11])).unwrap();
            assert_eq!(p.len(), 8);
            assert!(p.iter().all(|p| p.len() == 7));
            assert_eq!(
                held.separators_between(dyad([2, 9]), dyad([6, 11]))
                    .unwrap(),
                vec![dyad([5, 10])]
            );
            println!(
                "C-G D-A to F#-B ordered routes: {:?}",
                p.iter()
                    .map(|p| p.iter().map(|v| v.pcs()).collect::<Vec<_>>())
                    .collect::<Vec<_>>()
            );
        }
    }
    assert_eq!(occurrences, 456);
    assert_eq!(pairs, 7044);
    assert_eq!(directed_moves, 1200);
    assert_eq!(
        partition.keys().copied().collect::<BTreeSet<_>>(),
        chord_edges
    );
    assert!(partition.values().all(|&n| n == 1));
    assert!(wraps > 0);
    println!(
        "music: chords=228 held_views=30 vertex_occurrences={occurrences} edges={} ordered_pairs={pairs} wrap_edges={wraps} unreachable_pairs={unreachable_pairs} error_checks={errors}",
        partition.len()
    );
}
fn main() {
    graph_checks();
    music_checks();
}
