//! Ordered coordinates, common-period placement and strict neighbour lifts.

use std::fmt;
use std::ops::RangeInclusive;

use crate::cyclic::CycleError;
use crate::finite::try_chain;
use crate::traversal::{Direction, neighbour_displacements};

/// Failure of an ordered coordinate operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum GeometryError {
    /// Invalid period or cyclic neighbour input.
    Cycle(CycleError),
    /// An anchor requires a nonempty tuple.
    Empty,
    /// The requested anchor is not in the tuple.
    Index {
        /// Requested position.
        index: usize,
        /// Number of coordinates.
        len: usize,
    },
    /// The inclusive bounds are reversed.
    InvalidBounds,
    /// A coordinate cannot be represented or lies outside the requested bounds.
    OutOfBounds {
        /// First failing position in original order.
        index: usize,
        /// Exact attempted coordinate, including values outside i64.
        coordinate: i128,
    },
}

impl fmt::Display for GeometryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cycle(error) => write!(f, "{error}"),
            Self::Empty => f.write_str("an anchor requires a nonempty tuple"),
            Self::Index { index, len } => {
                write!(f, "anchor {index} is outside tuple of length {len}")
            }
            Self::InvalidBounds => f.write_str("bounds are reversed"),
            Self::OutOfBounds { index, coordinate } => write!(
                f,
                "coordinate {coordinate} at index {index} is outside bounds"
            ),
        }
    }
}

impl std::error::Error for GeometryError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Cycle(error) => Some(error),
            _ => None,
        }
    }
}

impl From<CycleError> for GeometryError {
    fn from(error: CycleError) -> Self {
        Self::Cycle(error)
    }
}

/// A failed state in a repeated lift. State zero is the supplied input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiftError {
    /// State index, with the first destination at one.
    pub step: usize,
    /// Error for that state.
    pub error: GeometryError,
}

impl fmt::Display for LiftError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "lift state {}: {}", self.step, self.error)
    }
}

impl std::error::Error for LiftError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.error)
    }
}

/// Reduce each signed coordinate modulo a positive period, retaining order and duplicates.
///
/// # Errors
/// Returns a cyclic error for a zero period, including for an empty tuple.
pub fn project<const N: usize>(
    period: u32,
    coordinates: [i64; N],
) -> Result<[u32; N], GeometryError> {
    if period == 0 {
        return Err(CycleError::ZeroPeriod.into());
    }
    Ok(coordinates.map(|x| x.rem_euclid(i64::from(period)) as u32))
}

fn anchor_check<const N: usize>(anchor: usize) -> Result<(), GeometryError> {
    if N == 0 {
        Err(GeometryError::Empty)
    } else if anchor >= N {
        Err(GeometryError::Index {
            index: anchor,
            len: N,
        })
    } else {
        Ok(())
    }
}

fn checked_shift<const N: usize>(
    coordinates: [i64; N],
    shift: i128,
    bounds: RangeInclusive<i64>,
) -> Result<[i64; N], GeometryError> {
    if bounds.is_empty() {
        return Err(GeometryError::InvalidBounds);
    }
    let mut result = coordinates;
    for (index, coordinate) in coordinates.into_iter().enumerate() {
        let coordinate = i128::from(coordinate) + shift;
        if coordinate < i128::from(*bounds.start()) || coordinate > i128::from(*bounds.end()) {
            return Err(GeometryError::OutOfBounds { index, coordinate });
        }
        result[index] = coordinate as i64;
    }
    Ok(result)
}

/// Translate by whole periods so the anchor lies in the canonical period.
/// Relative displacements and input order are retained.
///
/// # Errors
/// Checks the period, then the anchor, then representability in original order.
pub fn representative<const N: usize>(
    period: u32,
    coordinates: [i64; N],
    anchor: usize,
) -> Result<[i64; N], GeometryError> {
    if period == 0 {
        return Err(CycleError::ZeroPeriod.into());
    }
    anchor_check::<N>(anchor)?;
    let anchor = i128::from(coordinates[anchor]);
    let shift = anchor.rem_euclid(i128::from(period)) - anchor;
    checked_shift(coordinates, shift, i64::MIN..=i64::MAX)
}

/// Translate all coordinates so the anchor equals the target.
/// Only the translated tuple must lie inside the inclusive bounds.
///
/// # Errors
/// Checks the anchor, bounds and first out-of-bounds destination in that order.
pub fn align<const N: usize>(
    coordinates: [i64; N],
    anchor: usize,
    target: i64,
    bounds: RangeInclusive<i64>,
) -> Result<[i64; N], GeometryError> {
    anchor_check::<N>(anchor)?;
    checked_shift(
        coordinates,
        i128::from(target) - i128::from(coordinates[anchor]),
        bounds,
    )
}

fn validate<const N: usize>(
    period: u32,
    coordinates: [i64; N],
    direction: Direction,
    bounds: &RangeInclusive<i64>,
) -> Result<[i64; N], GeometryError> {
    let residues = project(period, coordinates)?;
    let deltas = neighbour_displacements(period, residues, direction)?;
    checked_shift(coordinates, 0, bounds.clone())?;
    Ok(deltas)
}

/// Move each coordinate to its strict cyclic neighbour, preserving voice order.
///
/// # Errors
/// Validates the cyclic input before checking bounds. Reports the first
/// out-of-bounds coordinate in the original order.
pub fn lift<const N: usize>(
    period: u32,
    coordinates: [i64; N],
    direction: Direction,
    bounds: RangeInclusive<i64>,
) -> Result<[i64; N], GeometryError> {
    let deltas = validate(period, coordinates, direction, &bounds)?;
    let mut result = coordinates;
    for (index, delta) in deltas.into_iter().enumerate() {
        let coordinate = i128::from(coordinates[index]) + i128::from(delta);
        if coordinate < i128::from(*bounds.start()) || coordinate > i128::from(*bounds.end()) {
            return Err(GeometryError::OutOfBounds { index, coordinate });
        }
        result[index] = coordinate as i64;
    }
    Ok(result)
}

/// Trace the input and each successive lift. Zero steps validates the input
/// and returns a single state. Only requested steps are evaluated.
///
/// # Errors
/// Initial validation failures have step zero. A failed destination has its
/// one-based state index, and the remaining steps are not evaluated.
pub fn lift_steps<const N: usize>(
    period: u32,
    coordinates: [i64; N],
    direction: Direction,
    bounds: RangeInclusive<i64>,
    steps: usize,
) -> Result<Vec<[i64; N]>, LiftError> {
    validate(period, coordinates, direction, &bounds)
        .map_err(|error| LiftError { step: 0, error })?;
    try_chain(coordinates, 0..steps, |state, _| {
        lift(period, *state, direction, bounds.clone())
    })
    .map_err(|error| LiftError {
        step: error.index + 1,
        error: error.error,
    })
}
