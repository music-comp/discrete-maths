//! Ordered, fixed-size traversals and their signed displacements.
//!
//! Order and repeated coordinates are retained. The operations use fixed arrays
//! and allocate no heap memory.

use crate::cyclic::{CycleError, cyclic_gaps, translate_with_carry};

/// Lazy lexicographic permutations of indices.
#[derive(Debug, Clone)]
pub struct IndexPermutations<const N: usize> {
    current: [usize; N],
    available: bool,
}

/// Iterate over permutations of `0..N` in lexicographic order.
///
/// The empty permutation is yielded once. Each advance takes O(N) time and
/// O(1) auxiliary space beyond the fixed array. No factorial is computed.
///
/// ```
/// use music_comp_discrete_maths::traversal::index_permutations;
/// assert_eq!(index_permutations::<2>().collect::<Vec<_>>(), [[0, 1], [1, 0]]);
/// ```
pub fn index_permutations<const N: usize>() -> IndexPermutations<N> {
    IndexPermutations {
        current: std::array::from_fn(|i| i),
        available: true,
    }
}

impl<const N: usize> Iterator for IndexPermutations<N> {
    type Item = [usize; N];

    fn next(&mut self) -> Option<Self::Item> {
        if !self.available {
            return None;
        }
        let result = self.current;
        let Some(pivot) = (1..N)
            .rev()
            .find(|&i| self.current[i - 1] < self.current[i])
            .map(|i| i - 1)
        else {
            self.available = false;
            return Some(result);
        };
        let successor = (pivot + 1..N)
            .rev()
            .find(|&i| self.current[i] > self.current[pivot])
            .expect("rising pivot has a larger successor");
        self.current.swap(pivot, successor);
        self.current[pivot + 1..].reverse();
        Some(result)
    }
}

impl<const N: usize> std::iter::FusedIterator for IndexPermutations<N> {}

/// Integrate signed steps into destinations, excluding the start.
///
/// Returns `None` if any intermediate destination overflows. O(N) time.
///
/// ```
/// use music_comp_discrete_maths::traversal::{integrate, differences};
/// let points = integrate(0, [7, 7, 7]).unwrap();
/// assert_eq!(points, [7, 14, 21]);
/// assert_eq!(differences(0, points), Some([7, 7, 7]));
/// ```
pub fn integrate<const N: usize>(start: i64, steps: [i64; N]) -> Option<[i64; N]> {
    let mut result = [0; N];
    let mut current = start;
    for (i, step) in steps.into_iter().enumerate() {
        current = current.checked_add(step)?;
        result[i] = current;
    }
    Some(result)
}

/// Recover consecutive signed changes from the start and destinations.
///
/// Returns `None` if any difference overflows. O(N) time.
pub fn differences<const N: usize>(start: i64, points: [i64; N]) -> Option<[i64; N]> {
    let mut result = [0; N];
    let mut current = start;
    for (i, point) in points.into_iter().enumerate() {
        result[i] = point.checked_sub(current)?;
        current = point;
    }
    Some(result)
}

/// Walk signed steps around a circle, reducing after each step.
///
/// Revisits and multiple turns are valid. O(N) time. Returns
/// [`CycleError::ZeroPeriod`] or [`CycleError::OutOfRange`] for an invalid
/// period or start, in that order, even for an empty walk.
///
/// ```
/// use music_comp_discrete_maths::traversal::walk;
/// assert_eq!(walk(16, 10, [4, 3, 3, 6]).unwrap(), [14, 1, 4, 10]);
/// assert_eq!(walk(12, 0, [7, 7, 7]).unwrap(), [7, 2, 9]);
/// ```
pub fn walk<const N: usize>(
    period: u32,
    start: u32,
    steps: [i64; N],
) -> Result<[u32; N], CycleError> {
    translate_with_carry(period, start, 0)?;
    let mut result = [0; N];
    let mut current = start;
    for (i, step) in steps.into_iter().enumerate() {
        current = translate_with_carry(period, current, step)?.1;
        result[i] = current;
    }
    Ok(result)
}

/// Direction of strict cyclic neighbour motion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Move to the next larger coordinate, wrapping at the period.
    Forward,
    /// Move to the next smaller coordinate, wrapping at zero.
    Backward,
}

/// Signed motion from each point to its strict cyclic neighbour.
///
/// Input order is retained. A singleton moves by one full signed period.
/// Validation checks the period, emptiness, original coordinate ranges, then
/// duplicates in sorted order. Sorting takes O(N log N) time.
///
/// ```
/// use music_comp_discrete_maths::traversal::{neighbour_displacements, Direction};
/// assert_eq!(neighbour_displacements(12, [0, 7, 2, 9], Direction::Forward).unwrap(), [2, 2, 5, 3]);
/// assert_eq!(neighbour_displacements(12, [0, 7, 2, 9], Direction::Backward).unwrap(), [-3, -5, -2, -2]);
/// ```
pub fn neighbour_displacements<const N: usize>(
    period: u32,
    points: [u32; N],
    direction: Direction,
) -> Result<[i64; N], CycleError> {
    if period == 0 {
        return Err(CycleError::ZeroPeriod);
    }
    if N == 0 {
        return Err(CycleError::Empty);
    }
    for (index, &value) in points.iter().enumerate() {
        if value >= period {
            return Err(CycleError::OutOfRange { index, value });
        }
    }
    let mut sorted = points;
    sorted.sort_unstable();
    let gaps = cyclic_gaps(period, &sorted)?;
    Ok(std::array::from_fn(|i| {
        let index = sorted
            .binary_search(&points[i])
            .expect("point belongs to sorted copy");
        match direction {
            Direction::Forward => i64::from(gaps[index]),
            Direction::Backward => -i64::from(gaps[if index == 0 { N - 1 } else { index - 1 }]),
        }
    }))
}

/// Return a common signed shift between corresponding nonempty slices.
///
/// Unequal lengths, overflowing differences and nonuniform shifts return
/// `None`. Equal nonempty inputs return `Some(0)`. O(N) time.
pub fn uniform_shift(before: &[i64], after: &[i64]) -> Option<i64> {
    if before.len() != after.len() {
        return None;
    }
    let shift = after.first()?.checked_sub(*before.first()?)?;
    before
        .iter()
        .zip(after)
        .all(|(&a, &b)| a.checked_add(shift) == Some(b))
        .then_some(shift)
}
