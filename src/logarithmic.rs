//! Signed logarithmic distances and registered equal divisions.
//!
//! Levels are positive finite `f64` values. Very fine divisions can coincide
//! after rounding, and sufficiently distant levels may underflow or overflow.

use std::{cmp::Ordering, fmt};

/// A rejected logarithmic operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LogarithmicError {
    /// A quantity must be finite and strictly positive.
    InvalidQuantity,
    /// The period must be finite and greater than one.
    InvalidPeriod,
    /// A division count must be positive.
    ZeroDivisions,
    /// The requested registered index is outside the signed 32-bit range.
    IndexOutOfRange,
    /// A level cannot be represented as a positive finite float.
    UnrepresentableValue,
    /// Adjacent levels cannot be distinguished or reliably bracketed.
    UnresolvedLevels,
}

impl fmt::Display for LogarithmicError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidQuantity => "quantity must be finite and positive",
            Self::InvalidPeriod => "period must be finite and greater than one",
            Self::ZeroDivisions => "division count must be positive",
            Self::IndexOutOfRange => "registered index is outside the i32 range",
            Self::UnrepresentableValue => "level is outside the positive finite f64 range",
            Self::UnresolvedLevels => "adjacent levels cannot be resolved",
        })
    }
}

impl std::error::Error for LogarithmicError {}

// Return a 53-bit integer significand and its binary exponent, including
// for subnormals. The input is strictly positive and finite.
fn parts(x: f64) -> (u64, i32) {
    let bits = x.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32;
    let fraction = bits & ((1_u64 << 52) - 1);
    if exponent == 0 {
        let shift = fraction.leading_zeros() - 11;
        (fraction << shift, -1074 - shift as i32)
    } else {
        ((1_u64 << 52) | fraction, exponent - 1075)
    }
}

fn mantissa(x: f64) -> (f64, i32) {
    let (sig, exp) = parts(x);
    (
        f64::from_bits((1023_u64 << 52) | (sig & ((1_u64 << 52) - 1))),
        exp + 52,
    )
}

fn positive(x: f64) -> bool {
    x.is_finite() && x > 0.0
}

/// Return the signed base-two distance `log2(x / reference)`.
///
/// The ratio need not itself be representable. Close values use `ln_1p`
/// to preserve their difference, including adjacent subnormals.
///
/// # Errors
/// Both inputs must be finite and strictly positive.
///
/// # Examples
/// ```
/// use music_comp_discrete_maths::logarithmic::log2_ratio;
/// assert_eq!(log2_ratio(200.0, 100.0)?, 1.0);
/// assert_eq!(log2_ratio(100.0, 200.0)?, -1.0);
/// # Ok::<(), music_comp_discrete_maths::logarithmic::LogarithmicError>(())
/// ```
pub fn log2_ratio(x: f64, reference: f64) -> Result<f64, LogarithmicError> {
    if !positive(x) || !positive(reference) {
        return Err(LogarithmicError::InvalidQuantity);
    }
    if x == reference {
        return Ok(0.0);
    }
    let (hi, lo, sign) = if x > reference {
        (x, reference, 1.0)
    } else {
        (reference, x, -1.0)
    };
    let difference = hi - lo;
    let distance = if difference <= lo {
        (difference / lo).ln_1p() / std::f64::consts::LN_2
    } else {
        let (hm, he) = mantissa(hi);
        let (lm, le) = mantissa(lo);
        f64::from(he - le) + ((hm - lm) / lm).ln_1p() / std::f64::consts::LN_2
    };
    Ok(sign * distance)
}

// Compare the exact products of the represented floats. Each significand
// product uses at most 106 bits. Equal top exponents imply that the shift
// needed to align the products fits within those same 106 bits.
fn compare_products(a: f64, b: f64, c: f64, d: f64) -> Ordering {
    let product = |x, y| {
        let (xs, xe) = parts(x);
        let (ys, ye) = parts(y);
        (u128::from(xs) * u128::from(ys), xe + ye)
    };
    let (ab, ae) = product(a, b);
    let (cd, ce) = product(c, d);
    let ab_bits = 128 - ab.leading_zeros();
    let cd_bits = 128 - cd.leading_zeros();
    match (ae + ab_bits as i32).cmp(&(ce + cd_bits as i32)) {
        Ordering::Equal => {
            let width = ab_bits.max(cd_bits);
            (ab << (width - ab_bits)).cmp(&(cd << (width - cd_bits)))
        }
        order => order,
    }
}

// Scale a positive significand in [1, 2) by a power of two. The final
// multiplication performs subnormal rounding without losing the significand
// in an intermediate power of two.
fn scale_binary(m: f64, exponent: i32) -> Result<f64, LogarithmicError> {
    if !(-1075..=1023).contains(&exponent) {
        return Err(LogarithmicError::UnrepresentableValue);
    }
    let value = if exponent < -1022 {
        (m * f64::from_bits(1_u64 << 52)) * f64::from_bits(((exponent + 1022 + 1023) as u64) << 52)
    } else {
        m * f64::from_bits(((exponent + 1023) as u64) << 52)
    };
    if positive(value) {
        Ok(value)
    } else {
        Err(LogarithmicError::UnrepresentableValue)
    }
}

/// A registered grid with level `anchor * period^(index / divisions)`.
///
/// The grid uses signed `i32` indices. Values are rounded to `f64`, so
/// exceptionally close levels can coincide. Nearest queries report an error
/// when the adjacent levels needed for a decision cannot be resolved.
///
/// # Examples
/// ```
/// use music_comp_discrete_maths::logarithmic::EqualDivision;
/// let grid = EqualDivision::new(440.0, 2.0, 12)?;
/// assert_eq!(grid.value(-24)?, 110.0);
/// let nearest = grid.nearest(445.0)?;
/// assert_eq!(nearest.index(), 0);
/// assert!(nearest.log2_error() > 0.0);
/// # Ok::<(), music_comp_discrete_maths::logarithmic::LogarithmicError>(())
/// ```
#[derive(Debug, Clone, Copy)]
pub struct EqualDivision {
    anchor: f64,
    period: f64,
    divisions: u32,
    log_period: f64,
}

/// A nearest realised grid level and its signed logarithmic residual.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Nearest {
    index: i32,
    value: f64,
    log2_error: f64,
}

impl Nearest {
    /// Return the signed registered index.
    #[must_use]
    pub fn index(self) -> i32 {
        self.index
    }

    /// Return the realised positive level.
    #[must_use]
    pub fn value(self) -> f64 {
        self.value
    }

    /// Return `log2(target / value)`, positive above the level.
    #[must_use]
    pub fn log2_error(self) -> f64 {
        self.log2_error
    }
}

impl EqualDivision {
    /// Construct a grid with a positive anchor, period greater than one and
    /// positive division count.
    ///
    /// # Errors
    /// Rejects an invalid anchor, period or count.
    pub fn new(anchor: f64, period: f64, divisions: u32) -> Result<Self, LogarithmicError> {
        if !positive(anchor) {
            return Err(LogarithmicError::InvalidQuantity);
        }
        if !period.is_finite() || period <= 1.0 {
            return Err(LogarithmicError::InvalidPeriod);
        }
        if divisions == 0 {
            return Err(LogarithmicError::ZeroDivisions);
        }
        Ok(Self {
            anchor,
            period,
            divisions,
            log_period: log2_ratio(period, 1.0)?,
        })
    }

    /// Return the realised value at a signed index.
    ///
    /// Powers of two are applied without first constructing a potentially
    /// overflowing or underflowing factor. Other powers are floating-point
    /// approximations. Adjacent indices can yield the same represented value.
    ///
    /// # Errors
    /// Returns an error if the level is not positive and finite in `f64`.
    pub fn value(self, index: i32) -> Result<f64, LogarithmicError> {
        if index == 0 {
            return Ok(self.anchor);
        }
        if self.period != 2.0 {
            let index = i64::from(index);
            let divisions = i64::from(self.divisions);
            let factor = if index == divisions {
                self.period
            } else {
                self.period.powf(index as f64 / divisions as f64)
            };
            let direct = if index == -divisions {
                self.anchor / self.period
            } else {
                self.anchor * factor
            };
            if (factor.is_normal() || index == -divisions) && positive(direct) {
                return Ok(direct);
            }
        }
        let (am, ae) = mantissa(self.anchor);
        let shift = if self.period == 2.0 {
            f64::from(index) / f64::from(self.divisions)
        } else {
            (f64::from(index) / f64::from(self.divisions)) * self.log_period
        };
        // Anything beyond this range cannot be rescued by the anchor.
        if !(-2200.0..=2200.0).contains(&shift) {
            return Err(LogarithmicError::UnrepresentableValue);
        }
        let whole = shift.floor();
        let mut m = am * (shift - whole).exp2();
        let mut exponent = ae + whole as i32;
        if m >= 2.0 {
            m *= 0.5;
            exponent += 1;
        }
        scale_binary(m, exponent)
    }

    /// Find the closest realised level in logarithmic distance.
    ///
    /// Between distinct represented neighbours, compare the exact products
    /// `target²` and `lo * hi`. Equality selects the lower level. An exact
    /// hit is returned without requiring a representable neighbour.
    ///
    /// # Errors
    /// Rejects invalid targets, indices outside the signed range, unrepresentable
    /// levels and unresolved neighbouring levels. The correction search is
    /// bounded even for divisions too fine to distinguish.
    pub fn nearest(self, target: f64) -> Result<Nearest, LogarithmicError> {
        let coordinate =
            log2_ratio(target, self.anchor)? / self.log_period * f64::from(self.divisions);
        if coordinate < f64::from(i32::MIN) - 1.0 || coordinate > f64::from(i32::MAX) + 1.0 {
            return Err(LogarithmicError::IndexOutOfRange);
        }
        let initial = coordinate
            .round()
            .clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32;
        let finish = |index: i32, value| {
            for neighbour in [index.checked_sub(1), index.checked_add(1)]
                .into_iter()
                .flatten()
            {
                if self.value(neighbour).is_ok_and(|other| other == value) {
                    return Err(LogarithmicError::UnresolvedLevels);
                }
            }
            Ok(Nearest {
                index,
                value,
                log2_error: log2_ratio(target, value)?,
            })
        };
        let mut index = initial;
        for _ in 0..5 {
            let current = self.value(index)?;
            if current == target {
                return finish(index, current);
            }
            let next_index = if current < target {
                index.checked_add(1)
            } else {
                index.checked_sub(1)
            }
            .ok_or(LogarithmicError::IndexOutOfRange)?;
            let next = self.value(next_index)?;
            if next == target {
                return finish(next_index, next);
            }
            let (lo, hi, lo_index, hi_index) = if current < target {
                (current, next, index, next_index)
            } else {
                (next, current, next_index, index)
            };
            if lo >= hi {
                return Err(LogarithmicError::UnresolvedLevels);
            }
            if lo < target && target < hi {
                return if compare_products(target, target, lo, hi) == Ordering::Greater {
                    finish(hi_index, hi)
                } else {
                    finish(lo_index, lo)
                };
            }
            index = next_index;
        }
        Err(LogarithmicError::UnresolvedLevels)
    }
}
