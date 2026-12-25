//! Nonwrapping operations on ordered sequences and their positions.

use std::{fmt, num::NonZeroUsize, ops::Range};

/// An exclusive prefix could not be represented.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PrefixError {
    /// The prefix at the zero-based output index exceeds `u32::MAX`.
    Overflow {
        /// Index of the first unrepresentable output.
        index: usize,
    },
}

impl fmt::Display for PrefixError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overflow { index } => {
                write!(f, "exclusive prefix overflows at output index {index}")
            }
        }
    }
}

impl std::error::Error for PrefixError {}

/// Return the sum of the steps strictly before each position.
///
/// The output has the same length as `steps`. Empty input produces an empty
/// vector, and zero steps produce repeated starts. The final step is never
/// added because no output follows it. No period or closure is required.
///
/// # Errors
///
/// Returns [`PrefixError::Overflow`] at the first output index whose sum
/// exceeds `u32::MAX`.
///
/// # Examples
///
/// ```
/// use music_comp_discrete_maths::sequence::exclusive_prefix_sums;
///
/// assert_eq!(exclusive_prefix_sums(&[2, 2, 1, 2, 2, 2, 1])?, [0, 2, 4, 5, 7, 9, 11]);
/// assert_eq!(exclusive_prefix_sums(&[3, 0, 6, 4])?, [0, 3, 3, 9]);
/// # Ok::<(), music_comp_discrete_maths::sequence::PrefixError>(())
/// ```
pub fn exclusive_prefix_sums(steps: &[u32]) -> Result<Vec<u32>, PrefixError> {
    let mut starts = Vec::with_capacity(steps.len());
    let mut sum = 0_u32;
    for (index, &step) in steps.iter().enumerate() {
        starts.push(sum);
        if index + 1 < steps.len() {
            sum = sum
                .checked_add(step)
                .ok_or(PrefixError::Overflow { index: index + 1 })?;
        }
    }
    Ok(starts)
}

/// A finite grouping, including the ungrouped positions at each boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexFrame {
    /// Positions skipped before the first group.
    pub leading: Range<usize>,
    /// Complete adjacent groups, in source order.
    pub groups: Vec<Range<usize>>,
    /// Positions remaining after the last group.
    pub trailing: Range<usize>,
}

/// Group positions from the clamped offset, retaining both boundaries.
///
/// ```
/// use music_comp_discrete_maths::sequence::finite_groups;
/// use std::num::NonZeroUsize;
/// let frame = finite_groups(7, NonZeroUsize::new(2).unwrap(), 1);
/// assert_eq!(frame.leading, 0..1);
/// assert_eq!(frame.groups, [1..3, 3..5, 5..7]);
/// assert_eq!(frame.trailing, 7..7);
/// ```
#[must_use]
pub fn finite_groups(len: usize, width: NonZeroUsize, offset: usize) -> IndexFrame {
    let start = offset.min(len);
    let count = (len - start) / width.get();
    let end = start + count * width.get();
    let groups = (0..count)
        .map(|i| {
            let left = start + i * width.get();
            left..left + width.get()
        })
        .collect();
    IndexFrame {
        leading: 0..start,
        groups,
        trailing: end..len,
    }
}

/// Enumerate pairs at a positive stride in ascending source order.
///
/// ```
/// use music_comp_discrete_maths::sequence::strided_pairs;
/// use std::num::NonZeroUsize;
/// assert_eq!(strided_pairs(4, NonZeroUsize::new(2).unwrap()).collect::<Vec<_>>(),
///            [[0, 2], [1, 3]]);
/// ```
pub fn strided_pairs(len: usize, stride: NonZeroUsize) -> impl Iterator<Item = [usize; 2]> {
    let stride = stride.get();
    (0..len.saturating_sub(stride)).map(move |i| [i, i + stride])
}

/// Enumerate increasing pairs within a maximum index gap, in lexical order.
///
/// A zero gap produces no pairs. Bounds are clamped to the source length.
///
/// ```
/// use music_comp_discrete_maths::sequence::pairs_within;
/// assert_eq!(pairs_within(4, 2).collect::<Vec<_>>(),
///            [[0, 1], [0, 2], [1, 2], [1, 3], [2, 3]]);
/// ```
pub fn pairs_within(len: usize, max_gap: usize) -> impl Iterator<Item = [usize; 2]> {
    (0..if max_gap == 0 { 0 } else { len }).flat_map(move |i| {
        let start = i + 1;
        let end = start.saturating_add(max_gap).min(len);
        (start..end).map(move |j| [i, j])
    })
}
