//! Positive multiples and exact reduction by a rational period.
//!
//! Multiples use floating-point multiplication and may be rounded. Ratios and
//! period counts are exact within the documented integer limits.

use std::{cmp::Ordering, fmt, iter::FusedIterator, num::NonZeroU32, ops::RangeInclusive};

/// A rejected multiple or ratio operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RatioError {
    /// The base must be finite and strictly positive.
    InvalidBase,
    /// A series must contain at least one multiple.
    ZeroMaximum,
    /// The largest multiple is not finite.
    ProductOverflow,
    /// Both ratio components must be positive.
    ZeroComponent,
    /// A period must be strictly greater than one.
    InvalidPeriod,
    /// An exact intermediate or result exceeds the supported integer range.
    RatioOverflow,
}

impl fmt::Display for RatioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidBase => f.write_str("base must be finite and positive"),
            Self::ZeroMaximum => f.write_str("maximum must be positive"),
            Self::ProductOverflow => f.write_str("largest multiple is not finite"),
            Self::ZeroComponent => f.write_str("ratio components must be positive"),
            Self::InvalidPeriod => f.write_str("period must be greater than one"),
            Self::RatioOverflow => f.write_str("exact ratio arithmetic overflow"),
        }
    }
}

impl std::error::Error for RatioError {}

/// A lazy, double-ended sequence of positive integer multiples.
///
/// Construct it with [`multiples`]. Indices are inclusive and remain attached
/// to their values when iterating from either end.
#[derive(Debug, Clone)]
pub struct Multiples {
    base: f64,
    indices: RangeInclusive<u32>,
}

impl Iterator for Multiples {
    type Item = (u32, f64);

    fn next(&mut self) -> Option<Self::Item> {
        self.indices.next().map(|n| (n, f64::from(n) * self.base))
    }

    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        self.indices.nth(n).map(|i| (i, f64::from(i) * self.base))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.indices.size_hint()
    }
}

impl DoubleEndedIterator for Multiples {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.indices
            .next_back()
            .map(|n| (n, f64::from(n) * self.base))
    }

    fn nth_back(&mut self, n: usize) -> Option<Self::Item> {
        self.indices
            .nth_back(n)
            .map(|i| (i, f64::from(i) * self.base))
    }
}

impl FusedIterator for Multiples {}

/// Iterate over `(n, n * base)` for `1..=max` without allocating.
///
/// Each product is calculated independently in `f64`. All `u32` indices
/// convert exactly to `f64`, although products can round.
///
/// # Errors
///
/// Returns an error for a nonpositive or nonfinite base, zero maximum, or
/// a nonfinite final product. The final product bounds every earlier product.
///
/// # Examples
///
/// ```
/// use music_comp_discrete_maths::ratio::multiples;
/// let terms: Vec<_> = multiples(110.0, 3)?.collect();
/// assert_eq!(terms, [(1, 110.0), (2, 220.0), (3, 330.0)]);
/// # Ok::<(), music_comp_discrete_maths::ratio::RatioError>(())
/// ```
pub fn multiples(base: f64, max: u32) -> Result<Multiples, RatioError> {
    if !base.is_finite() || base <= 0.0 {
        return Err(RatioError::InvalidBase);
    }
    if max == 0 {
        return Err(RatioError::ZeroMaximum);
    }
    if !(base * f64::from(max)).is_finite() {
        return Err(RatioError::ProductOverflow);
    }
    Ok(Multiples {
        base,
        indices: 1..=max,
    })
}

/// A strictly positive, coprime fraction with `u64` components.
///
/// Ordering compares numerical values using exact `u128` cross products.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PositiveRatio {
    numerator: u64,
    denominator: u64,
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Ord for PositiveRatio {
    fn cmp(&self, other: &Self) -> Ordering {
        (u128::from(self.numerator) * u128::from(other.denominator))
            .cmp(&(u128::from(other.numerator) * u128::from(self.denominator)))
    }
}

impl PartialOrd for PositiveRatio {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PositiveRatio {
    /// Construct a fraction in lowest terms.
    ///
    /// # Errors
    ///
    /// Returns [`RatioError::ZeroComponent`] if either component is zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use music_comp_discrete_maths::ratio::PositiveRatio;
    /// let ratio = PositiveRatio::new(6, 4)?;
    /// assert_eq!((ratio.numerator(), ratio.denominator()), (3, 2));
    /// # Ok::<(), music_comp_discrete_maths::ratio::RatioError>(())
    /// ```
    pub fn new(numerator: u64, denominator: u64) -> Result<Self, RatioError> {
        if numerator == 0 || denominator == 0 {
            return Err(RatioError::ZeroComponent);
        }
        let divisor = gcd(numerator, denominator);
        Ok(Self {
            numerator: numerator / divisor,
            denominator: denominator / divisor,
        })
    }

    /// Return the numerator in lowest terms.
    #[must_use]
    pub fn numerator(self) -> u64 {
        self.numerator
    }

    /// Return the denominator in lowest terms.
    #[must_use]
    pub fn denominator(self) -> u64 {
        self.denominator
    }

    /// Multiply exactly, cancelling common factors before checking the range.
    /// The product is returned in lowest terms without period reduction.
    ///
    /// # Errors
    /// Returns [`RatioError::RatioOverflow`] if either reduced component exceeds `u64`.
    ///
    /// # Examples
    /// ```
    /// use music_comp_discrete_maths::ratio::PositiveRatio;
    /// let fifth = PositiveRatio::new(3, 2)?;
    /// assert_eq!(fifth.checked_mul(PositiveRatio::new(4, 3)?)?, PositiveRatio::new(2, 1)?);
    /// # Ok::<(), music_comp_discrete_maths::ratio::RatioError>(())
    /// ```
    pub fn checked_mul(self, other: Self) -> Result<Self, RatioError> {
        let left = gcd(self.numerator, other.denominator);
        let right = gcd(other.numerator, self.denominator);
        let numerator = (self.numerator / left)
            .checked_mul(other.numerator / right)
            .ok_or(RatioError::RatioOverflow)?;
        let denominator = (self.denominator / right)
            .checked_mul(other.denominator / left)
            .ok_or(RatioError::RatioOverflow)?;
        Ok(Self {
            numerator,
            denominator,
        })
    }

    /// Divide exactly by another ratio, preserving direction and register.
    /// The reciprocal is applied internally and common factors cancel before multiplication.
    /// Use [`Self::reduce`] to remove periods explicitly.
    ///
    /// # Errors
    /// Returns [`RatioError::RatioOverflow`] if either reduced component exceeds `u64`.
    ///
    /// # Examples
    /// ```
    /// use music_comp_discrete_maths::ratio::PositiveRatio;
    /// let octave = PositiveRatio::new(2, 1)?;
    /// assert_eq!(octave.checked_div(PositiveRatio::new(3, 2)?)?, PositiveRatio::new(4, 3)?);
    /// assert_eq!(PositiveRatio::new(80, 1)?.checked_div(PositiveRatio::new(81, 1)?)?, PositiveRatio::new(80, 81)?);
    /// # Ok::<(), music_comp_discrete_maths::ratio::RatioError>(())
    /// ```
    pub fn checked_div(self, other: Self) -> Result<Self, RatioError> {
        self.checked_mul(Self {
            numerator: other.denominator,
            denominator: other.numerator,
        })
    }

    /// Reduce this fraction into `[1, period)`, retaining the signed period count.
    ///
    /// If the result is `(r, k)`, then `self = r * period^k`. Arithmetic
    /// cross-cancels before multiplying. An intermediate fraction must fit in
    /// `u64` components, even if a later fraction could be smaller.
    ///
    /// # Errors
    ///
    /// Returns [`RatioError::InvalidPeriod`] for a period at or below one, or
    /// [`RatioError::RatioOverflow`] when an exact intermediate cannot fit.
    ///
    /// # Examples
    ///
    /// ```
    /// use music_comp_discrete_maths::ratio::PositiveRatio;
    /// let result = PositiveRatio::new(3, 4)?.reduce(PositiveRatio::new(2, 1)?)?;
    /// assert_eq!(result.ratio(), PositiveRatio::new(3, 2)?);
    /// assert_eq!(result.periods(), -1);
    /// # Ok::<(), music_comp_discrete_maths::ratio::RatioError>(())
    /// ```
    pub fn reduce(self, period: Self) -> Result<PeriodReduction, RatioError> {
        let one = Self {
            numerator: 1,
            denominator: 1,
        };
        if period <= one {
            return Err(RatioError::InvalidPeriod);
        }
        let inverse = Self {
            numerator: period.denominator,
            denominator: period.numerator,
        };
        let mut ratio = self;
        let mut periods = 0;
        // A representable intermediate after t steps implies that the
        // period numerator to power t divides a product of two u64 values.
        // Since the numerator is at least two, 128 steps cannot fit.
        for _ in 0..128 {
            if ratio >= period {
                ratio = ratio.checked_mul(inverse)?;
                periods += 1;
            } else if ratio < one {
                ratio = ratio.checked_mul(period)?;
                periods -= 1;
            } else {
                return Ok(PeriodReduction { ratio, periods });
            }
        }
        Err(RatioError::RatioOverflow)
    }

    /// Reduce a positive integer into the first octave, retaining its octave count.
    ///
    /// This is total for every [`NonZeroU32`]. The leading bit determines the
    /// octave exactly, including at powers of two.
    ///
    /// # Examples
    ///
    /// ```
    /// use music_comp_discrete_maths::ratio::PositiveRatio;
    /// use std::num::NonZeroU32;
    /// let reduced = PositiveRatio::octave(NonZeroU32::new(7).unwrap());
    /// assert_eq!((reduced.ratio().numerator(), reduced.ratio().denominator()), (7, 4));
    /// assert_eq!(reduced.periods(), 2);
    /// ```
    #[must_use]
    pub fn octave(number: NonZeroU32) -> PeriodReduction {
        let n = u64::from(number.get());
        let periods = u32::BITS - 1 - number.leading_zeros();
        let denominator = 1_u64 << periods;
        let divisor = gcd(n, denominator);
        PeriodReduction {
            ratio: Self {
                numerator: n / divisor,
                denominator: denominator / divisor,
            },
            periods: i64::from(periods),
        }
    }
}

/// An exact ratio in one period and the signed number of periods removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeriodReduction {
    ratio: PositiveRatio,
    periods: i64,
}

impl PeriodReduction {
    /// Return the reduced fraction in the selected period.
    #[must_use]
    pub fn ratio(self) -> PositiveRatio {
        self.ratio
    }

    /// Return the signed exponent of the period removed from the input.
    #[must_use]
    pub fn periods(self) -> i64 {
        self.periods
    }
}
