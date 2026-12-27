//! Registered degree movement on periodic collections.

use std::{error::Error, fmt, ops::RangeInclusive};

use crate::finite::CyclicSet;

/// An anchored increasing lift of a nonempty cyclic collection.
/// Degree zero is the supplied registered origin.
/// Unlike [`geometry::lift_steps`](crate::geometry::lift_steps), this uses a
/// supplied collection and checks only the endpoints. The geometry operation
/// derives its collection from the input and records intermediate states.
#[derive(Debug, Clone, Copy)]
pub struct PeriodicScale<'a> {
    set: &'a CyclicSet,
    origin_rank: i128,
}

/// A registered destination and its signed change in ambient period number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegisteredMove {
    /// Destination in the original coordinate system.
    pub coordinate: i64,
    /// Destination period number minus input period number.
    pub carry: i128,
}

/// Failure to construct or apply a registered degree map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScaleError {
    /// A scale must contain at least one residue.
    Empty,
    /// The origin is not a registered member.
    InvalidOrigin(i64),
    /// The input is not a registered member.
    NonMember(i64),
    /// Source and target have different ambient periods.
    PeriodMismatch,
    /// Source and target have different numbers of residues.
    SizeMismatch,
    /// The destination cannot be represented as an i64.
    Overflow,
}

impl fmt::Display for ScaleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("empty periodic scale"),
            Self::InvalidOrigin(x) => write!(f, "origin {x} is not in the scale"),
            Self::NonMember(x) => write!(f, "coordinate {x} is not in the scale"),
            Self::PeriodMismatch => f.write_str("scale periods differ"),
            Self::SizeMismatch => f.write_str("scale sizes differ"),
            Self::Overflow => f.write_str("destination is outside the i64 range"),
        }
    }
}

impl Error for ScaleError {}

/// Failure of an atomic ordered voice mapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum VoiceError {
    /// The scales are incompatible, before any voice is examined.
    Map(ScaleError),
    /// The inclusive bounds have their start above their end.
    InvalidBounds,
    /// A voice failed membership or representability checks.
    Voice {
        /// Position in the supplied slice.
        index: usize,
        /// Reason for failure.
        error: ScaleError,
    },
    /// An input or output is outside the inclusive bounds.
    OutOfBounds {
        /// Position in the supplied slice.
        index: usize,
        /// Coordinate outside the bounds.
        coordinate: i64,
        /// True for an output, false for an input.
        output: bool,
    },
}

impl fmt::Display for VoiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Map(error) => write!(f, "incompatible scales: {error}"),
            Self::InvalidBounds => f.write_str("invalid coordinate bounds"),
            Self::Voice { index, error } => write!(f, "voice {index}: {error}"),
            Self::OutOfBounds {
                index,
                coordinate,
                output,
            } => {
                let side = if *output { "output" } else { "input" };
                write!(f, "voice {index}: {side} {coordinate} outside bounds")
            }
        }
    }
}

impl Error for VoiceError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Map(error) | Self::Voice { error, .. } => Some(error),
            _ => None,
        }
    }
}

impl<'a> PeriodicScale<'a> {
    /// Borrow a collection with a registered degree-zero member.
    ///
    /// # Errors
    /// Returns `Empty` for an empty set or `InvalidOrigin` for a nonmember.
    pub fn new(set: &'a CyclicSet, origin: i64) -> Result<Self, ScaleError> {
        if set.points().is_empty() {
            return Err(ScaleError::Empty);
        }
        let origin_rank = Self::rank(set, origin).ok_or(ScaleError::InvalidOrigin(origin))?;
        Ok(Self { set, origin_rank })
    }

    fn rank(set: &CyclicSet, coordinate: i64) -> Option<i128> {
        let m = i64::from(set.period());
        let residue = u32::try_from(coordinate.rem_euclid(m)).expect("residue fits u32");
        let index = set.points().binary_search(&residue).ok()?;
        Some(i128::from(coordinate.div_euclid(m)) * set.points().len() as i128 + index as i128)
    }

    fn compatible(self, target: PeriodicScale<'_>) -> Result<(), ScaleError> {
        if self.set.period() != target.set.period() {
            return Err(ScaleError::PeriodMismatch);
        }
        if self.set.points().len() != target.set.points().len() {
            return Err(ScaleError::SizeMismatch);
        }
        Ok(())
    }

    /// Move by signed degrees within this scale.
    ///
    /// # Errors
    /// Returns `NonMember` for an unregistered input or `Overflow` for an
    /// unrepresentable destination.
    ///
    /// # Examples
    /// ```
    /// use music_comp_discrete_maths::{finite::CyclicSet, traversal::PeriodicScale};
    /// let set = CyclicSet::new(8, [0, 3, 5])?;
    /// let scale = PeriodicScale::new(&set, 0)?;
    /// let next = scale.shift(5, 1)?;
    /// assert_eq!((next.coordinate, next.carry), (8, 1));
    /// assert_eq!(scale.shift(8, -1)?.coordinate, 5);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn shift(self, coordinate: i64, degrees: i64) -> Result<RegisteredMove, ScaleError> {
        self.map_to(self, coordinate, degrees)
    }

    /// Map the input's degree to the target, adding the signed degree offset.
    ///
    /// Origins establish the alignment, including register. A target origin
    /// one period higher raises every result by one period. Lookup takes
    /// O(log n) time and does not depend on the magnitude of the offset.
    ///
    /// # Errors
    /// Checks period and size compatibility first, then input membership,
    /// then destination representability.
    ///
    /// # Examples
    /// ```
    /// use music_comp_discrete_maths::{finite::CyclicSet, traversal::PeriodicScale};
    /// let a = CyclicSet::new(12, [0, 4, 7])?;
    /// let b = CyclicSet::new(12, [0, 5, 7])?;
    /// let source = PeriodicScale::new(&a, 0)?;
    /// let target = PeriodicScale::new(&b, 0)?;
    /// assert_eq!(source.map_to(target, 4, 0)?.coordinate, 5);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn map_to(
        self,
        target: PeriodicScale<'_>,
        coordinate: i64,
        degrees: i64,
    ) -> Result<RegisteredMove, ScaleError> {
        self.compatible(target)?;
        self.map_validated(target, coordinate, degrees)
    }

    fn map_validated(
        self,
        target: PeriodicScale<'_>,
        coordinate: i64,
        degrees: i64,
    ) -> Result<RegisteredMove, ScaleError> {
        let input_rank =
            Self::rank(self.set, coordinate).ok_or(ScaleError::NonMember(coordinate))?;
        // Each absolute rank is bounded by the coordinate magnitude plus one
        // period since n <= m. Even the rank sum and its product with a u32
        // period fit in i128, including at i64 endpoints and offsets.
        let rank = target.origin_rank + input_rank - self.origin_rank + i128::from(degrees);
        let n = target.set.points().len() as i128;
        let m = i128::from(target.set.period());
        let index = usize::try_from(rank.rem_euclid(n)).expect("index within points");
        let wide = rank.div_euclid(n) * m + i128::from(target.set.points()[index]);
        let result = i64::try_from(wide).map_err(|_| ScaleError::Overflow)?;
        Ok(RegisteredMove {
            coordinate: result,
            carry: wide.div_euclid(m) - i128::from(coordinate).div_euclid(m),
        })
    }

    /// Map voices in their supplied order, retaining duplicates and carries.
    ///
    /// Bounds, when supplied, apply inclusively to both input and output.
    /// Compatibility and bounds are checked before voices, even for an empty
    /// slice. Each voice is checked in order for input bounds, membership,
    /// representability and output bounds. Failure returns no partial result.
    ///
    /// # Errors
    /// Returns a map or bounds error, or the first failing voice and its index.
    ///
    /// # Examples
    /// ```
    /// use music_comp_discrete_maths::{finite::CyclicSet, traversal::PeriodicScale};
    /// let set = CyclicSet::new(12, [0, 2, 7, 9])?;
    /// let scale = PeriodicScale::new(&set, 0)?;
    /// let moves = scale.map_voices(scale, &[48, 55, 62, 69], 1, Some(0..=127))?;
    /// assert_eq!(moves.iter().map(|m| m.coordinate).collect::<Vec<_>>(), [50, 57, 67, 72]);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn map_voices(
        self,
        target: PeriodicScale<'_>,
        coordinates: &[i64],
        degrees: i64,
        bounds: Option<RangeInclusive<i64>>,
    ) -> Result<Vec<RegisteredMove>, VoiceError> {
        self.compatible(target).map_err(VoiceError::Map)?;
        if bounds.as_ref().is_some_and(RangeInclusive::is_empty) {
            return Err(VoiceError::InvalidBounds);
        }
        coordinates
            .iter()
            .enumerate()
            .map(|(index, &coordinate)| {
                if bounds.as_ref().is_some_and(|b| !b.contains(&coordinate)) {
                    return Err(VoiceError::OutOfBounds {
                        index,
                        coordinate,
                        output: false,
                    });
                }
                let result = self
                    .map_validated(target, coordinate, degrees)
                    .map_err(|error| VoiceError::Voice { index, error })?;
                if bounds
                    .as_ref()
                    .is_some_and(|b| !b.contains(&result.coordinate))
                {
                    return Err(VoiceError::OutOfBounds {
                        index,
                        coordinate: result.coordinate,
                        output: true,
                    });
                }
                Ok(result)
            })
            .collect()
    }
}
