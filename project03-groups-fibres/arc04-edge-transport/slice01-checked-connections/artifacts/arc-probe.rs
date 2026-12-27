//! Independent Arc04 composition probe: literal point transport on a square
//! with a diagonal, interleaved global IDs, and unrelated fibre coordinates.
//! No Permutation composition/inverse operation is used in the oracle.
use music_comp_discrete_maths::{
    fibre::Projection, graph::Graph, group::Permutation, transport::Connection,
};
use std::collections::BTreeMap;

type Table = BTreeMap<(usize, usize), Vec<usize>>;

fn inverse(map: &[usize]) -> Vec<usize> {
    (0..map.len())
        .map(|target| map.iter().position(|&value| value == target).unwrap())
        .collect()
}

fn direct(start: usize, route: &[usize], rank: usize, maps: &Table) -> usize {
    let mut at = start;
    let mut point = rank;
    for &next in route {
        point = maps[&(at, next)][point];
        at = next;
    }
    point
}

fn walks(graph: &Graph, at: usize, prefix: &mut Vec<usize>, all: &mut Vec<Vec<usize>>) {
    all.push(prefix.clone());
    if prefix.len() == 5 {
        return;
    }
    for &next in graph.neighbors(at).unwrap() {
        prefix.push(next);
        walks(graph, next, prefix, all);
        prefix.pop();
    }
}

fn endpoint(start: usize, route: &[usize]) -> usize {
    route.last().copied().unwrap_or(start)
}

fn main() {
    let graph = Graph::new(7, &[(0, 1), (1, 2), (2, 3), (3, 0), (1, 3), (5, 6)]).unwrap();
    // Four ranks over 0..4, two ranks over isolated 4, and empty 5 and 6.
    let projection = Projection::new(
        7,
        vec![3, 0, 4, 1, 2, 2, 1, 0, 3, 4, 0, 2, 3, 1, 2, 3, 1, 0],
    )
    .unwrap();
    let forward = [
        ((0, 1), [1, 0, 3, 2]),
        ((1, 2), [1, 2, 3, 0]),
        ((2, 3), [0, 2, 1, 3]),
        ((3, 0), [2, 1, 0, 3]),
        ((1, 3), [3, 0, 2, 1]),
    ];
    let mut maps = Table::new();
    for ((from, to), map) in forward {
        maps.insert((from, to), map.to_vec());
        maps.insert((to, from), inverse(&map));
    }
    maps.insert((5, 6), vec![]);
    maps.insert((6, 5), vec![]);
    let coordinates = [
        vec![2, 0, 3, 1],
        vec![1, 3, 0, 2],
        vec![3, 2, 1, 0],
        vec![1, 0, 2, 3],
        vec![1, 0],
        vec![],
        vec![],
    ];
    let relabelled: Table = maps
        .iter()
        .map(|(&(from, to), map)| {
            let input = inverse(&coordinates[from]);
            (
                (from, to),
                input.iter().map(|&old| coordinates[to][map[old]]).collect(),
            )
        })
        .collect();
    let make = |data: &Table| {
        Connection::new(
            &graph,
            &projection,
            data.iter()
                .map(|(&(from, to), map)| (from, to, Permutation::new(map.clone()).unwrap())),
        )
        .unwrap()
    };
    let connection = make(&maps);
    let changed = make(&relabelled);
    assert!(std::ptr::eq(connection.graph(), &graph));
    assert!(std::ptr::eq(connection.projection(), &projection));
    let mut walk_count = 0usize;
    let mut rank_count = 0usize;
    let mut pair_count = 0usize;
    let mut nonidentity = 0usize;
    for start in 0..7 {
        let degree = projection.fibre(start).unwrap().len();
        let mut routes = vec![];
        walks(&graph, start, &mut vec![], &mut routes);
        for route in &routes {
            let end = endpoint(start, route);
            let actual = connection.walk(start, route).unwrap();
            let other = changed.walk(start, route).unwrap();
            assert_eq!(actual.degree(), degree);
            for rank in 0..degree {
                let expected = direct(start, route, rank, &maps);
                assert_eq!(actual.apply(rank), Some(expected));
                assert_eq!(
                    other.apply(coordinates[start][rank]),
                    Some(coordinates[end][expected])
                );
                let initial = projection.fibre(start).unwrap()[rank];
                let mut expected_lift = vec![initial];
                let mut at = start;
                let mut point = rank;
                for &next in route {
                    point = maps[&(at, next)][point];
                    expected_lift.push(projection.fibre(next).unwrap()[point]);
                    at = next;
                }
                assert_eq!(connection.lift(initial, route).unwrap(), expected_lift);
                rank_count += 1;
            }
            for cut in 0..=route.len() {
                let middle = endpoint(start, &route[..cut]);
                assert_eq!(
                    connection
                        .join(start, &route[..cut], middle, &route[cut..])
                        .unwrap(),
                    actual
                );
            }
            let mut reverse: Vec<_> = route.iter().copied().rev().skip(1).collect();
            if !route.is_empty() {
                reverse.push(start);
            }
            let reversed = connection.walk(end, &reverse).unwrap();
            for rank in 0..degree {
                assert_eq!(reversed.apply(actual.apply(rank).unwrap()), Some(rank));
            }
            walk_count += 1;
        }
        for first in &routes {
            let end = endpoint(start, first);
            for second in &routes {
                if endpoint(start, second) != end {
                    continue;
                }
                let comparison = connection.compare(start, first, second).unwrap();
                let changed_comparison = changed.compare(start, first, second).unwrap();
                for arrival in 0..degree {
                    // Recover the source point by searching the SECOND route's
                    // literal point traces, then follow the FIRST from there.
                    let source = (0..degree)
                        .find(|&rank| direct(start, second, rank, &maps) == arrival)
                        .unwrap();
                    let expected = direct(start, first, source, &maps);
                    assert_eq!(comparison.apply(arrival), Some(expected));
                    assert_eq!(
                        changed_comparison.apply(coordinates[end][arrival]),
                        Some(coordinates[end][expected])
                    );
                    nonidentity += usize::from(expected != arrival);
                }
                pair_count += 1;
            }
        }
    }
    assert!(
        nonidentity > 0,
        "the comparison oracle must exercise nonidentity maps"
    );
    assert!(connection.walk(7, &[]).is_err());
    assert!(connection.walk(0, &[2]).is_err());
    assert!(connection.walk(0, &[1, 7]).is_err());
    assert!(connection.lift(projection.state_count(), &[]).is_err());
    assert!(connection.join(0, &[1], 3, &[0]).is_err());
    assert!(connection.compare(0, &[1], &[3]).is_err());
    assert!(connection.compare(5, &[6], &[]).is_err());
    assert_eq!(connection.compare(5, &[6, 5], &[]).unwrap().degree(), 0);
    println!(
        "arc independent relabelling: {walk_count} walks through length 5, {rank_count} rank traces, {pair_count} common-target comparisons, {nonidentity} moved target ranks; all joins, reversals, interleaved lifts, isolated/empty fibres passed"
    );
}
