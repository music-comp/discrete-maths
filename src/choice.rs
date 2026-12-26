//! Finite relations and extrema that retain original positions.

use std::cmp::Ordering;
use std::collections::BTreeMap;

/// An inverted index from keys to the positions of rows containing them.
///
/// Equal rows remain distinct. Repeated keys within a row contribute one
/// incidence. Positions in each group are in ascending source order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncidenceIndex<K> {
    groups: BTreeMap<K, Vec<usize>>,
    row_count: usize,
}

impl<K: Ord> IncidenceIndex<K> {
    /// Index rows in iteration order, consuming their keys.
    ///
    /// For N rows, M input keys and D distinct keys, construction takes
    /// O(N + M log(D + 1)) time and O(D + I) storage for I incidences.
    /// Empty rows still occupy a source position.
    pub fn new(rows: impl IntoIterator<Item = impl IntoIterator<Item = K>>) -> Self {
        let mut groups: BTreeMap<K, Vec<usize>> = BTreeMap::new();
        let mut row_count = 0;
        for (position, row) in rows.into_iter().enumerate() {
            row_count = position + 1;
            for key in row {
                let positions = groups.entry(key).or_default();
                if positions.last() != Some(&position) {
                    positions.push(position);
                }
            }
        }
        Self { groups, row_count }
    }

    /// Number of source rows, including empty rows.
    pub fn row_count(&self) -> usize {
        self.row_count
    }

    /// Source positions containing `key`, or an empty slice if absent.
    pub fn positions(&self, key: &K) -> &[usize] {
        self.groups.get(key).map_or(&[], Vec::as_slice)
    }

    /// Iterate over occupied keys and their positions in key order.
    pub fn groups(&self) -> impl Iterator<Item = (&K, &[usize])> {
        self.groups
            .iter()
            .map(|(key, positions)| (key, positions.as_slice()))
    }
}

/// Return every maximal position in source order using `compare`.
///
/// The comparator must define a consistent ordering. Empty input has no
/// maximum. Equal comparisons retain all corresponding positions. The scan
/// takes O(n) comparisons and O(p) storage for the peak number of ties seen
/// during the scan, which can exceed the number of final maxima.
pub fn max_positions_by<T>(
    values: &[T],
    mut compare: impl FnMut(&T, &T) -> Ordering,
) -> Vec<usize> {
    let Some(first) = values.first() else {
        return Vec::new();
    };
    let mut best = first;
    let mut positions = vec![0];
    for (position, value) in values.iter().enumerate().skip(1) {
        match compare(value, best) {
            Ordering::Less => {}
            Ordering::Equal => positions.push(position),
            Ordering::Greater => {
                best = value;
                positions.clear();
                positions.push(position);
            }
        }
    }
    positions
}

/// Return every maximal position in source order for totally ordered values.
pub fn max_positions<T: Ord>(values: &[T]) -> Vec<usize> {
    max_positions_by(values, Ord::cmp)
}
