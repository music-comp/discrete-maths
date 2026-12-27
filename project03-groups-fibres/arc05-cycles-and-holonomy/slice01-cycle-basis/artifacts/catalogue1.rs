//! GF07 · recover integral circulations on the released OTH catalogue.
use music_comp_discrete_maths::graph::{CycleBasis, Graph};
use music_comp_mt::quintal::{BaseSpace, PcChord, VoicedChord};
use std::collections::BTreeMap;
fn lap(space: &BaseSpace) -> Vec<usize> {
    include_str!("walk.txt")
        .lines()
        .skip(1)
        .take(13)
        .map(|s| {
            let raw = s.split_once('[').unwrap().1.split_once(']').unwrap().0;
            let notes: Vec<u8> = raw.split(',').map(|p| p.trim().parse().unwrap()).collect();
            space
                .chord_index(
                    &VoicedChord::new(notes.try_into().unwrap())
                        .unwrap()
                        .to_pc_chord()
                        .unwrap(),
                )
                .unwrap()
        })
        .collect()
}
fn sign(x: PcChord, y: PcChord) -> i64 {
    let lost = x.pcs().into_iter().find(|p| !y.pcs().contains(p)).unwrap();
    let gained = y.pcs().into_iter().find(|p| !x.pcs().contains(p)).unwrap();
    match (gained + 12 - lost) % 12 {
        1 => 1,
        11 => -1,
        _ => panic!("nonunit edge"),
    }
}
fn main() {
    let space = BaseSpace::new();
    let chords = space.chords();
    let input: Vec<_> = space.arcs().filter(|(i, j)| i < j).collect();
    let g = Graph::new(space.len(), &input).unwrap();
    assert!(g.arcs().eq(space.arcs()));
    let edges: Vec<_> = g.edges().collect();
    assert_eq!((space.len(), edges.len()), (228, 600));
    let ring = lap(&space);
    assert_eq!(ring.len(), 13);
    assert_eq!(ring[0], ring[12]);
    let mut trees = Vec::new();
    for start in [ring[0], ring[6]] {
        let b = CycleBasis::new(&g, Some(start)).unwrap();
        assert!(std::ptr::eq(b.graph(), &g));
        assert_eq!(b.roots(), [start]);
        assert_eq!((b.forest().len(), b.chords().len()), (227, 373));
        let mut visited = vec![false; space.len()];
        visited[start] = true;
        let mut tree = vec![];
        for &(p, q) in b.forest() {
            assert!(visited[p] && !visited[q]);
            assert_eq!(b.root(q).unwrap(), start);
            visited[q] = true;
            let edge = (p.min(q), p.max(q));
            assert!(edges.contains(&edge));
            tree.push(edge);
        }
        tree.sort_unstable();
        let rest: Vec<_> = edges
            .iter()
            .copied()
            .filter(|e| !tree.contains(e))
            .collect();
        assert_eq!(b.chords(), rest);

        let mut histogram = BTreeMap::new();
        let mut total = vec![0i64; edges.len()];
        let coeffs: Vec<i64> = (0..373).map(|i| (i * 37) % 19 - 9).collect();
        for (i, &edge) in rest.iter().enumerate() {
            let route = b.walk(i).unwrap();
            assert_eq!(route[0], start);
            assert_eq!(route.last(), Some(&start));
            let mut expected = vec![0i64; edges.len()];
            let mut boundary = vec![0i64; space.len()];
            let mut displacement = 0;
            let mut hits = Vec::new();
            for w in route.windows(2) {
                let (x, y) = (w[0], w[1]);
                let e = (x.min(y), x.max(y));
                let j = edges.binary_search(&e).unwrap();
                if tree.binary_search(&e).is_err() {
                    hits.push((x, y));
                }
                expected[j] += if x < y { 1 } else { -1 };
                boundary[x] -= 1;
                boundary[y] += 1;
                displacement += sign(chords[x], chords[y]);
            }
            assert_eq!(hits, [edge]);
            assert!(boundary.iter().all(|&x| x == 0));
            assert_eq!(displacement % 12, 0);
            *histogram.entry(displacement / 12).or_insert(0usize) += 1;
            let counts = b.counts(start, &route[1..]).unwrap();
            assert_eq!(counts, expected);
            assert_eq!(b.boundary(&counts).unwrap(), vec![0i128; 228]);
            let mut unit = vec![0; 373];
            unit[i] = 1;
            assert_eq!(b.coordinates(&counts).unwrap(), unit);
            assert_eq!(b.reconstruct(&unit).unwrap(), counts);
            for (sum, e) in total.iter_mut().zip(expected) {
                *sum += coeffs[i] * e;
            }
        }
        assert_eq!(b.reconstruct(&coeffs).unwrap(), total);
        assert_eq!(b.coordinates(&total).unwrap(), coeffs);
        trees.push(tree);
        let once = b.counts(ring[0], &ring[1..]).unwrap();
        let rev: Vec<_> = ring.iter().rev().copied().skip(1).collect();
        let mut steps = ring[1..].repeat(4);
        steps.extend(rev);
        let net = b.counts(ring[0], &steps).unwrap();
        assert_eq!(net, once.iter().map(|x| 3 * x).collect::<Vec<_>>());
        let coords = b.coordinates(&net).unwrap();
        assert_eq!(b.reconstruct(&coords).unwrap(), net);
        println!(
            "root {start}, 227 tree edges, 373 coordinates, signed turns {histogram:?}, nonzero score coordinates {}",
            coords.iter().filter(|&&v| v != 0).count()
        );
    }
    assert_ne!(trees[0], trees[1]);
    let forest = Graph::new(7, &[(0, 1), (1, 2), (3, 4)]).unwrap();
    let b = CycleBasis::new(&forest, Some(4)).unwrap();
    assert_eq!(b.roots(), [4, 0, 5, 6]);
    assert!(b.chords().is_empty());
    assert_eq!(b.reconstruct(&[]).unwrap(), [0; 3]);
    assert!(b.coordinates(&[1, 0, 0]).is_err());
    assert_eq!(b.counts(6, &[]).unwrap(), [0; 3]);
}
