//! Positive distances and single-turn traversals on a finite circle.

use std::fmt;

/// An invalid cyclic coordinate or traversal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CycleError {
    /// The period must be positive.
    ZeroPeriod,
    /// A traversal must contain at least one point or gap.
    Empty,
    /// A coordinate must be less than the period.
    OutOfRange {
        /// Zero-based position, or 0 for the starting coordinate.
        index: usize,
        /// The coordinate supplied at that position.
        value: u32,
    },
    /// Points must be strictly increasing.
    NotIncreasing {
        /// Position of the first offending right-hand point.
        index: usize,
    },
    /// Each gap must be positive.
    ZeroGap {
        /// Position of the first zero gap.
        index: usize,
    },
    /// The gaps must sum to exactly one period.
    WrongTotal,
}

impl fmt::Display for CycleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::ZeroPeriod => write!(f, "period must be positive"),
            Self::Empty => write!(f, "a traversal must be nonempty"),
            Self::OutOfRange { index, value } => {
                write!(
                    f,
                    "coordinate {value} at index {index} is outside the period"
                )
            }
            Self::NotIncreasing { index } => {
                write!(f, "point at index {index} is not strictly increasing")
            }
            Self::ZeroGap { index } => write!(f, "gap at index {index} is zero"),
            Self::WrongTotal => write!(f, "gaps must sum to exactly one period"),
        }
    }
}

impl std::error::Error for CycleError {}

fn check_period(period: u32) -> Result<(), CycleError> {
    if period == 0 {
        Err(CycleError::ZeroPeriod)
    } else {
        Ok(())
    }
}

fn check_coordinate(period: u32, index: usize, value: u32) -> Result<(), CycleError> {
    if value >= period {
        Err(CycleError::OutOfRange { index, value })
    } else {
        Ok(())
    }
}

// Both coordinates have already been checked against the positive period.
fn positive_distance(period: u32, from: u32, to: u32) -> u32 {
    if to > from {
        to - from
    } else {
        period - (from - to)
    }
}

/// Measure the strictly positive forward distance between two coordinates.
///
/// Equal endpoints describe one full turn.
///
/// # Errors
///
/// Returns [`CycleError::ZeroPeriod`] for a zero period, or
/// [`CycleError::OutOfRange`] for the first coordinate outside the period
/// (index 0 for `from`, index 1 for `to`).
///
/// # Examples
///
/// ```
/// use music_comp_discrete_maths::cyclic::forward_gap;
///
/// assert_eq!(forward_gap(12, 7, 2)?, 7);
/// assert_eq!(forward_gap(12, 4, 4)?, 12);
/// # Ok::<(), music_comp_discrete_maths::cyclic::CycleError>(())
/// ```
pub fn forward_gap(period: u32, from: u32, to: u32) -> Result<u32, CycleError> {
    check_period(period)?;
    check_coordinate(period, 0, from)?;
    check_coordinate(period, 1, to)?;
    Ok(positive_distance(period, from, to))
}

/// Compute consecutive gaps, including the closing gap, of sorted points.
///
/// The first point fixes the cut. A singleton has one full-period gap.
///
/// # Errors
///
/// Returns [`CycleError::ZeroPeriod`] for a zero period,
/// [`CycleError::Empty`] for no points, [`CycleError::OutOfRange`] for the
/// first invalid coordinate, or [`CycleError::NotIncreasing`] for the first
/// non-increasing pair after all coordinates have been validated.
///
/// # Examples
///
/// ```
/// use music_comp_discrete_maths::cyclic::cyclic_gaps;
///
/// assert_eq!(cyclic_gaps(12, &[0, 2, 7, 9])?, [2, 5, 2, 3]);
/// # Ok::<(), music_comp_discrete_maths::cyclic::CycleError>(())
/// ```
pub fn cyclic_gaps<const N: usize>(period: u32, points: &[u32; N]) -> Result<[u32; N], CycleError> {
    check_period(period)?;
    if N == 0 {
        return Err(CycleError::Empty);
    }
    for (index, &value) in points.iter().enumerate() {
        check_coordinate(period, index, value)?;
    }
    let mut gaps = [0; N];
    for index in 1..N {
        if points[index] <= points[index - 1] {
            return Err(CycleError::NotIncreasing { index });
        }
        gaps[index - 1] = positive_distance(period, points[index - 1], points[index]);
    }
    gaps[N - 1] = positive_distance(period, points[N - 1], points[0]);
    Ok(gaps)
}

/// Reconstruct the starts of a single turn from its gaps and initial coordinate.
///
/// The returned points follow traversal order and may wrap before the final
/// element. The repeated closing endpoint is omitted.
///
/// # Errors
///
/// Returns [`CycleError::ZeroPeriod`] for a zero period,
/// [`CycleError::Empty`] for no gaps, [`CycleError::OutOfRange`] for an invalid
/// start, [`CycleError::ZeroGap`] for the first zero gap, or
/// [`CycleError::WrongTotal`] if the gaps do not sum to exactly one period.
///
/// # Examples
///
/// ```
/// use music_comp_discrete_maths::cyclic::points_from_gaps;
///
/// assert_eq!(points_from_gaps(16, 10, &[4, 3, 3, 6])?, [10, 14, 1, 4]);
/// # Ok::<(), music_comp_discrete_maths::cyclic::CycleError>(())
/// ```
pub fn points_from_gaps<const N: usize>(
    period: u32,
    start: u32,
    gaps: &[u32; N],
) -> Result<[u32; N], CycleError> {
    check_period(period)?;
    if N == 0 {
        return Err(CycleError::Empty);
    }
    check_coordinate(period, 0, start)?;
    if let Some(index) = gaps.iter().position(|&gap| gap == 0) {
        return Err(CycleError::ZeroGap { index });
    }
    let mut remaining = period;
    for &gap in gaps {
        remaining = remaining.checked_sub(gap).ok_or(CycleError::WrongTotal)?;
    }
    if remaining != 0 {
        return Err(CycleError::WrongTotal);
    }

    let mut points = [0; N];
    points[0] = start;
    for index in 1..N {
        points[index] = ((u64::from(points[index - 1]) + u64::from(gaps[index - 1]))
            % u64::from(period)) as u32;
    }
    Ok(points)
}
