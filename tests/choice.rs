use music_comp_discrete_maths::choice::{IncidenceIndex, max_positions, max_positions_by};

#[test]
fn incidence_matches_direct_membership() {
    let rows = [
        vec!["z", "a", "z"],
        vec![],
        vec!["z", "a", "z"],
        vec!["q"],
        vec!["a"],
    ];
    let index = IncidenceIndex::new(rows.iter().map(|row| row.iter().copied()));
    assert_eq!(index.row_count(), rows.len());
    for key in ["a", "q", "z", "missing"] {
        let expected: Vec<_> = rows
            .iter()
            .enumerate()
            .filter_map(|(i, row)| row.contains(&key).then_some(i))
            .collect();
        assert_eq!(index.positions(&key), expected);
    }
    assert_eq!(
        index.groups().map(|(&key, _)| key).collect::<Vec<_>>(),
        ["a", "q", "z"]
    );
    let empty = IncidenceIndex::<u64>::new([] as [[u64; 0]; 0]);
    assert_eq!(empty.row_count(), 0);
    assert!(empty.positions(&u64::MAX).is_empty());
    let empty_rows = IncidenceIndex::<u64>::new([[], [], []]);
    assert_eq!(empty_rows.row_count(), 3);
    let sparse = IncidenceIndex::new([vec![u64::MAX, 0], vec![u64::MAX]]);
    assert_eq!(sparse.positions(&u64::MAX), [0, 1]);
}

#[test]
fn maxima_match_direct_reference() {
    for values in [
        vec![],
        vec![1],
        vec![4, 4, 4],
        vec![i64::MIN, i64::MAX, 0, i64::MAX],
        vec![2, 1, 2, 3, 3],
    ] {
        let best = values.iter().max();
        let expected: Vec<_> = values
            .iter()
            .enumerate()
            .filter_map(|(i, v)| (Some(v) == best).then_some(i))
            .collect();
        assert_eq!(max_positions(&values), expected);
    }
    let values = [0.5_f64, 1.0, 0.2, 1.0];
    assert_eq!(max_positions_by(&values, f64::total_cmp), [1, 3]);
    let rows = [("a", 5), ("b", 8), ("a", 5), ("b", 2), ("b", 8)];
    let groups = IncidenceIndex::new(rows.iter().map(|(key, _)| [*key]));
    for (&key, positions) in groups.groups() {
        let winners = max_positions_by(positions, |&a, &b| rows[a].1.cmp(&rows[b].1));
        let actual: Vec<_> = winners.iter().map(|&i| positions[i]).collect();
        let maximum = rows.iter().filter(|r| r.0 == key).map(|r| r.1).max();
        let expected: Vec<_> = rows
            .iter()
            .enumerate()
            .filter_map(|(i, r)| (r.0 == key && Some(r.1) == maximum).then_some(i))
            .collect();
        assert_eq!(actual, expected);
    }
}
