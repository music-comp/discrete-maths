//! Signed logarithmic distances and registered periodic grids.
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
    /// Ratios must start at one and increase strictly below the period.
    InvalidRatios,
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
            Self::InvalidRatios => {
                "ratios must start at one and increase strictly below the period"
            }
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

/// An explicitly spaced, repeating collection of positive ratios.
///
/// Ratios begin at one and increase strictly up to (but excluding) the period.
/// Registered indices are signed `i32` values, with degree zero at the anchor.
/// Realised levels are rounded to `f64` and can coincide or exceed its range.
///
/// # Examples
/// ```
/// use music_comp_discrete_maths::logarithmic::PeriodicGrid;
/// let grid = PeriodicGrid::new(100.0, 2.0, &[1.0, 1.5])?;
/// let nearest = grid.nearest(76.0)?;
/// assert_eq!((nearest.index(), nearest.degree(), nearest.period_index()), (-1, 1, -1));
/// assert_eq!(nearest.value(), 75.0);
/// # Ok::<(), music_comp_discrete_maths::logarithmic::LogarithmicError>(())
/// ```
#[derive(Debug, Clone)]
pub struct PeriodicGrid {
    anchor: f64,
    period: f64,
    ratios: Vec<f64>,
}

/// A nearest level in a periodic grid, retaining its registration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PeriodicNearest {
    index: i32,
    degree: usize,
    period_index: i32,
    value: f64,
    log2_error: f64,
}

impl PeriodicNearest {
    /// Return the flattened signed index.
    #[must_use]
    pub fn index(self) -> i32 {
        self.index
    }

    /// Return the zero-based degree within the period.
    #[must_use]
    pub fn degree(self) -> usize {
        self.degree
    }

    /// Return the signed period containing the degree.
    #[must_use]
    pub fn period_index(self) -> i32 {
        self.period_index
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

// Keep products as a significand in [1, 2) and a wide binary exponent.
// This permits cancellation between a very small anchor and a large power.
fn scaled_product((a, ae): (f64, i64), (b, be): (f64, i64)) -> (f64, i64) {
    let m = a * b;
    if m >= 2.0 {
        (m * 0.5, ae + be + 1)
    } else {
        (m, ae + be)
    }
}

fn scaled_float(x: f64) -> (f64, i64) {
    let (m, e) = mantissa(x);
    (m, i64::from(e))
}

impl PeriodicGrid {
    /// Construct a grid from an anchor, period and strictly increasing ratios.
    ///
    /// # Errors
    /// Rejects a nonpositive or nonfinite anchor, a period not finite and
    /// greater than one, and an empty, invalid or excessively long ratio table.
    pub fn new(anchor: f64, period: f64, ratios: &[f64]) -> Result<Self, LogarithmicError> {
        if !positive(anchor) {
            return Err(LogarithmicError::InvalidQuantity);
        }
        if !period.is_finite() || period <= 1.0 {
            return Err(LogarithmicError::InvalidPeriod);
        }
        if ratios.len() > i32::MAX as usize {
            return Err(LogarithmicError::IndexOutOfRange);
        }
        if ratios.first() != Some(&1.0)
            || ratios.iter().any(|&r| !positive(r) || r >= period)
            || ratios.windows(2).any(|w| w[0] >= w[1])
        {
            return Err(LogarithmicError::InvalidRatios);
        }
        Ok(Self {
            anchor,
            period,
            ratios: ratios.to_vec(),
        })
    }

    /// Return the number of degrees in each period.
    #[must_use]
    pub fn degree_count(&self) -> usize {
        self.ratios.len()
    }

    fn decompose(&self, index: i64) -> (i64, usize) {
        let count = self.ratios.len() as i64;
        (index.div_euclid(count), index.rem_euclid(count) as usize)
    }

    fn realised(&self, index: i64) -> Result<f64, LogarithmicError> {
        let (k, degree) = self.decompose(index);
        let mut result =
            scaled_product(scaled_float(self.anchor), scaled_float(self.ratios[degree]));
        // A single power avoids accumulated rounding when the period is
        // close to one and the index is large.
        let direct = self.period.powf(k.unsigned_abs() as f64);
        let factor = if k == 0 {
            (1.0, 0)
        } else if k.unsigned_abs() == 1 {
            scaled_float(self.period)
        } else if direct.is_normal() {
            scaled_float(direct)
        } else {
            // The anchor and ratio can rescue a power outside the f64 range.
            let shift = log2_ratio(self.period, 1.0)? * k.unsigned_abs() as f64;
            if shift > 4300.0 {
                return Err(LogarithmicError::UnrepresentableValue);
            }
            let whole = shift.floor();
            ((shift - whole).exp2(), whole as i64)
        };
        if k < 0 {
            let m = result.0 / factor.0;
            result = if m < 1.0 {
                (m * 2.0, result.1 - factor.1 - 1)
            } else {
                (m, result.1 - factor.1)
            };
        } else {
            result = scaled_product(result, factor);
        }
        let exponent =
            i32::try_from(result.1).map_err(|_| LogarithmicError::UnrepresentableValue)?;
        scale_binary(result.0, exponent)
    }

    /// Return the realised level at a signed flattened index.
    ///
    /// # Errors
    /// Returns an error if the level is not a positive finite `f64`.
    pub fn value(&self, index: i32) -> Result<f64, LogarithmicError> {
        self.realised(i64::from(index))
    }

    /// Find the nearest level by logarithmic distance.
    ///
    /// Distinct represented neighbours are compared by exact products, with
    /// ties choosing the lower level. A selected level with a coincident
    /// neighbour is unresolved. The search includes a virtual neighbour beyond
    /// each signed index limit to avoid clamping the result.
    ///
    /// # Errors
    /// Rejects invalid targets, an out-of-range winning index, unrepresentable
    /// neighbours needed for a decision, and coincident levels.
    pub fn nearest(&self, target: f64) -> Result<PeriodicNearest, LogarithmicError> {
        if !positive(target) {
            return Err(LogarithmicError::InvalidQuantity);
        }
        // Out-of-range realised values lie below or above all positive
        // finite targets according to their index relative to the anchor.
        let compare = |i: i64| match self.realised(i) {
            Ok(v) => v.partial_cmp(&target).unwrap_or(Ordering::Equal),
            Err(_) if i < 0 => Ordering::Less,
            Err(_) => Ordering::Greater,
        };
        let mut lo = i64::from(i32::MIN) - 1;
        let mut hi = i64::from(i32::MAX) + 1;
        if compare(lo) == Ordering::Greater || compare(hi) == Ordering::Less {
            return Err(LogarithmicError::IndexOutOfRange);
        }
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if compare(mid) == Ordering::Less {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        let upper = lo;
        let upper_value = self.realised(upper);
        let selected = if upper_value == Ok(target) {
            upper
        } else {
            let lower = upper - 1;
            let low_value = self.realised(lower)?;
            let high_value = upper_value?;
            if low_value >= high_value {
                return Err(LogarithmicError::UnresolvedLevels);
            }
            if compare_products(target, target, low_value, high_value) == Ordering::Greater {
                upper
            } else {
                lower
            }
        };
        let index = i32::try_from(selected).map_err(|_| LogarithmicError::IndexOutOfRange)?;
        let value = self.realised(selected)?;
        for neighbour in [selected - 1, selected + 1] {
            if self.realised(neighbour).is_ok_and(|other| {
                if neighbour < selected {
                    other >= value
                } else {
                    other <= value
                }
            }) {
                return Err(LogarithmicError::UnresolvedLevels);
            }
        }
        let (period, degree) = self.decompose(selected);
        Ok(PeriodicNearest {
            index,
            degree,
            period_index: i32::try_from(period).map_err(|_| LogarithmicError::IndexOutOfRange)?,
            value,
            log2_error: log2_ratio(target, value)?,
        })
    }
}
