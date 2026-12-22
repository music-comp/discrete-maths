//! Nonwrapping operations on ordered sequences of steps.

use std::fmt;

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
