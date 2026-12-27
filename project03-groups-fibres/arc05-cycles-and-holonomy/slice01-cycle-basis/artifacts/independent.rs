//! Independent Arc05 CycleBasis oracle. Run as a Cargo binary against the pinned package.
//! Reference code uses a plain queue and explicit cycle columns, not leaf elimination.
use music_comp_discrete_maths::graph::{CycleBasis, Graph};
use std::collections::VecDeque;

#[derive(Debug)]
struct Reference {
    roots: Vec<usize>,
    root: Vec<usize>,
    parent: Vec<Option<usize>>,
    forest: Vec<(usize, usize)>,
    chords: Vec<(usize, usize)>,
}

fn reference(n: usize, edges: &[(usize, usize)], preferred: Option<usize>) -> Reference {
    let mut result = Reference {
        roots: Vec::new(),
        root: vec![usize::MAX; n],
        parent: vec![None; n],
        forest: Vec::new(),
        chords: Vec::new(),
    };
    for start in preferred.into_iter().chain(0..n) {
        if result.root[start] != usize::MAX {
            continue;
        }
        result.roots.push(start);
        result.root[start] = start;
        let mut queue = VecDeque::from([start]);
        while let Some(v) = queue.pop_front() {
            // Scanning numeric IDs makes neighbour order independent of Graph methods.
            for w in 0..n {
                if !edges.contains(&(v.min(w), v.max(w))) || result.root[w] != usize::MAX {
                    continue;
                }
                result.root[w] = start;
                result.parent[w] = Some(v);
                result.forest.push((v, w));
                queue.push_back(w);
            }
        }
    }
    result.chords = edges
        .iter()
        .copied()
        .filter(|&(a, b)| result.parent[a] != Some(b) && result.parent[b] != Some(a))
        .collect();
    result
}

fn stem(reference: &Reference, mut v: usize) -> Vec<usize> {
    let mut path = vec![v];
    while let Some(parent) = reference.parent[v] {
        path.push(parent);
        v = parent;
    }
    path.reverse();
    path
}

fn walk(reference: &Reference, chord: (usize, usize)) -> Vec<usize> {
    let mut result = stem(reference, chord.0);
    result.extend(stem(reference, chord.1).into_iter().rev());
    result
}

fn counts(edges: &[(usize, usize)], walk: &[usize]) -> Vec<i64> {
    let mut result = vec![0; edges.len()];
    for step in walk.windows(2) {
        let index = edges
            .binary_search(&(step[0].min(step[1]), step[0].max(step[1])))
            .unwrap();
        result[index] += if step[0] < step[1] { 1 } else { -1 };
    }
    result
}

fn boundary(n: usize, edges: &[(usize, usize)], values: &[i64]) -> Vec<i128> {
    let mut result = vec![0; n];
    for (&(a, b), &value) in edges.iter().zip(values) {
        result[a] -= i128::from(value);
        result[b] += i128::from(value);
    }
    result
}

fn linear_combination(columns: &[Vec<i64>], coefficients: &[i64], edge_count: usize) -> Vec<i128> {
    let mut result = vec![0; edge_count];
    for (column, &coefficient) in columns.iter().zip(coefficients) {
        for (sum, &value) in result.iter_mut().zip(column) {
            *sum += i128::from(value) * i128::from(coefficient);
        }
    }
    result
}

fn check(n: usize, edges: &[(usize, usize)], preferred: Option<usize>, totals: &mut [u64; 4]) {
    let graph = Graph::new(n, edges).unwrap();
    assert!(CycleBasis::new(&graph, Some(n)).is_err());
    let basis = CycleBasis::new(&graph, preferred).unwrap();
    let reference = reference(n, edges, preferred);
    assert!(std::ptr::eq(basis.graph(), &graph));
    assert_eq!(basis.roots(), reference.roots);
    assert_eq!(basis.forest(), reference.forest);
    assert_eq!(basis.chords(), reference.chords);
    assert_eq!(basis.forest().len() + basis.roots().len(), n);
    assert_eq!(basis.chords().len() + basis.forest().len(), edges.len());
    assert!(basis.root(n).is_err());
    assert!(basis.walk(reference.chords.len()).is_err());
    assert!(basis.boundary(&vec![0; edges.len() + 1]).is_err());
    assert!(basis.coordinates(&vec![0; edges.len() + 1]).is_err());
    if !edges.is_empty() {
        assert!(basis.boundary(&vec![0; edges.len() - 1]).is_err());
        assert!(basis.coordinates(&vec![0; edges.len() - 1]).is_err());
    }
    assert!(
        basis
            .reconstruct(&vec![0; reference.chords.len() + 1])
            .is_err()
    );
    assert!(basis.counts(n, &[]).is_err());
    if !reference.chords.is_empty() {
        assert!(
            basis
                .reconstruct(&vec![0; reference.chords.len() - 1])
                .is_err()
        );
    }
    let mut columns = Vec::new();
    for v in 0..n {
        assert_eq!(basis.root(v).unwrap(), reference.root[v]);
        assert_eq!(basis.counts(v, &[]).unwrap(), vec![0; edges.len()]);
        assert!(basis.counts(v, &[v]).is_err());
        assert!(basis.counts(v, &[n]).is_err());
        for w in 0..n {
            if v == w {
                continue;
            }
            assert!(basis.counts(v, &[w]).is_err()); // Valid step alone is not closed.
            if edges.contains(&(v.min(w), v.max(w))) {
                assert_eq!(basis.counts(v, &[w, v]).unwrap(), vec![0; edges.len()]);
            } else {
                assert!(basis.counts(v, &[w, v]).is_err());
            }
        }
    }
    for (index, &chord) in reference.chords.iter().enumerate() {
        let expected = walk(&reference, chord);
        let actual = basis.walk(index).unwrap();
        assert_eq!(actual, expected);
        let column = counts(edges, &expected);
        assert_eq!(basis.counts(expected[0], &expected[1..]).unwrap(), column);
        assert_eq!(basis.boundary(&column).unwrap(), vec![0; n]);
        let mut coordinates = vec![0; reference.chords.len()];
        coordinates[index] = 1;
        assert_eq!(basis.coordinates(&column).unwrap(), coordinates);
        let reverse: Vec<_> = expected.iter().rev().copied().collect();
        assert_eq!(
            basis.counts(reverse[0], &reverse[1..]).unwrap(),
            column.iter().map(|v| -v).collect::<Vec<_>>()
        );
        let mut repeat = expected.clone();
        repeat.extend_from_slice(&expected[1..]);
        assert_eq!(
            basis.counts(repeat[0], &repeat[1..]).unwrap(),
            column.iter().map(|v| 2 * v).collect::<Vec<_>>()
        );
        columns.push(column);
        totals[1] += 1;
    }
    // Every {-1,0,1} tuple in the independent integral basis, not binary parity.
    for mut word in 0..3usize.pow(columns.len() as u32) {
        let coefficients: Vec<_> = (0..columns.len())
            .map(|_| {
                let value = (word % 3) as i64 - 1;
                word /= 3;
                value
            })
            .collect();
        let expected: Vec<_> = linear_combination(&columns, &coefficients, edges.len())
            .into_iter()
            .map(|v| i64::try_from(v).unwrap())
            .collect();
        assert_eq!(basis.reconstruct(&coefficients).unwrap(), expected);
        assert_eq!(basis.coordinates(&expected).unwrap(), coefficients);
        assert_eq!(basis.boundary(&expected).unwrap(), vec![0; n]);
        totals[2] += 1;
    }
    for index in 0..edges.len() {
        let mut values = vec![0; edges.len()];
        values[index] = 1;
        assert!(basis.coordinates(&values).is_err());
        values[index] = i64::MIN;
        assert_eq!(
            basis.boundary(&values).unwrap(),
            boundary(n, edges, &values)
        );
    }
    if n == 5 && edges.len() == 10 {
        let extremes = [i64::MIN, i64::MAX, 0];
        for mut word in 0..3usize.pow(columns.len() as u32) {
            let coefficients: Vec<_> = (0..columns.len())
                .map(|_| {
                    let value = extremes[word % 3];
                    word /= 3;
                    value
                })
                .collect();
            let expected = linear_combination(&columns, &coefficients, edges.len());
            let narrowed: Result<Vec<_>, _> = expected.into_iter().map(i64::try_from).collect();
            match narrowed {
                Ok(values) => {
                    assert_eq!(basis.reconstruct(&coefficients).unwrap(), values);
                    assert_eq!(basis.coordinates(&values).unwrap(), coefficients);
                }
                Err(_) => assert!(basis.reconstruct(&coefficients).is_err()),
            }
            totals[3] += 1;
        }
    }
    totals[0] += 1;
}

fn main() {
    let mut totals = [0; 4];
    for n in 0..=5 {
        let possible: Vec<_> = (0..n)
            .flat_map(|a| ((a + 1)..n).map(move |b| (a, b)))
            .collect();
        for mask in 0..(1usize << possible.len()) {
            let edges: Vec<_> = possible
                .iter()
                .enumerate()
                .filter_map(|(i, &e)| ((mask >> i) & 1 == 1).then_some(e))
                .collect();
            check(n, &edges, None, &mut totals);
            for root in 0..n {
                check(n, &edges, Some(root), &mut totals);
            }
        }
    }
    let empty = Graph::new(0, &[]).unwrap();
    assert!(CycleBasis::new(&empty, Some(0)).is_err());
    // Shared stem must appear twice in the based walk and cancel only in counts.
    check(
        7,
        &[(0, 1), (1, 2), (2, 3), (2, 4), (3, 4), (5, 6)],
        None,
        &mut totals,
    );
    // Four length-two paths share the same pair of endpoints. All three cycle
    // columns share the first tree path. A narrow partial sum overflows, while
    // the complete result remains representable after the third contribution.
    let graph = Graph::new(
        6,
        &[
            (0, 1),
            (0, 2),
            (0, 3),
            (0, 4),
            (1, 5),
            (2, 5),
            (3, 5),
            (4, 5),
        ],
    )
    .unwrap();
    let basis = CycleBasis::new(&graph, None).unwrap();
    assert_eq!(basis.chords(), [(2, 5), (3, 5), (4, 5)]);
    let maximum = i64::MAX;
    let coefficients = [maximum, maximum, -maximum];
    let result = basis.reconstruct(&coefficients).unwrap();
    assert_eq!(
        result,
        [
            -maximum, maximum, maximum, -maximum, -maximum, maximum, maximum, -maximum
        ]
    );
    assert_eq!(basis.coordinates(&result).unwrap(), coefficients);
    assert_eq!(basis.boundary(&result).unwrap(), vec![0; 6]);
    assert!(basis.reconstruct(&[maximum, maximum, 0]).is_err());
    println!(
        "PASS independent CycleBasis: {} graph/root cases; {} oriented cycles; {} integral coefficient tuples; {} extreme arithmetic tuples",
        totals[0], totals[1], totals[2], totals[3]
    );
}
