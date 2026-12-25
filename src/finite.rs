//! Finite subsets of a circle and their translation and reflection actions.
//!
//! Coordinates are reduced modulo the positive period. Storage depends on
//! the number of points, independently of the size of the period.

use std::collections::{BTreeMap, BTreeSet};

use crate::cyclic::{CycleError, forward_distance, translate_with_carry};

/// A finite subset of a circle, ordered by period and then by sorted points.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CyclicSet {
    period: u32,
    points: Vec<u32>,
}

impl CyclicSet {
    /// Reduce, sort and deduplicate coordinates. Empty sets are permitted.
    ///
    /// # Errors
    /// Returns [`CycleError::ZeroPeriod`] when the period is zero.
    ///
    /// # Examples
    /// ```
    /// use music_comp_discrete_maths::finite::CyclicSet;
    /// let set = CyclicSet::new(12, [14, 0, 2, 12])?;
    /// assert_eq!(set.points(), [0, 2]);
    /// assert!(set.contains(26));
    /// # Ok::<(), music_comp_discrete_maths::cyclic::CycleError>(())
    /// ```
    pub fn new(period: u32, points: impl IntoIterator<Item = u32>) -> Result<Self, CycleError> {
        if period == 0 {
            return Err(CycleError::ZeroPeriod);
        }
        let mut points: Vec<_> = points.into_iter().map(|point| point % period).collect();
        points.sort_unstable();
        points.dedup();
        Ok(Self { period, points })
    }

    /// The positive ambient period.
    pub fn period(&self) -> u32 {
        self.period
    }

    /// The canonical coordinates in ascending order.
    pub fn points(&self) -> &[u32] {
        &self.points
    }

    /// Test membership after reducing the coordinate modulo the period.
    pub fn contains(&self, point: u32) -> bool {
        self.points.binary_search(&(point % self.period)).is_ok()
    }

    /// Test inclusion. Sets in different ambient circles are never subsets.
    pub fn is_subset(&self, other: &Self) -> bool {
        self.period == other.period
            && self.points.len() <= other.points.len()
            && self.points.iter().all(|&point| other.contains(point))
    }

    /// Return the removed and added points for one exchange in the same circle.
    ///
    /// Different periods, equality and multiple changes return `None`.
    pub fn single_exchange(&self, other: &Self) -> Option<(u32, u32)> {
        (self.period == other.period)
            .then(|| single_exchange(&self.points, &other.points))
            .flatten()
    }

    /// Apply T(x) = x + shift, accepting every signed displacement.
    pub fn translated(&self, shift: i64) -> Self {
        self.map_action(shift, false)
    }

    /// Apply I(x) = shift - x, accepting every signed displacement.
    pub fn reflected(&self, shift: i64) -> Self {
        self.map_action(shift, true)
    }

    fn map_action(&self, shift: i64, reflect: bool) -> Self {
        let mut points: Vec<_> = self
            .points
            .iter()
            .map(|&point| {
                let start = if reflect && point != 0 {
                    self.period - point
                } else {
                    point
                };
                translate_with_carry(self.period, start, shift)
                    .expect("set coordinates and period are canonical")
                    .1
            })
            .collect();
        points.sort_unstable();
        Self {
            period: self.period,
            points,
        }
    }

    /// Return the cyclic ordering minimizing span, offsets, then start.
    ///
    /// The offsets include the zero at the start. Empty sets have no order.
    pub fn normal_order(&self) -> Vec<u32> {
        if self.points.is_empty() {
            return Vec::new();
        }
        let mut best = None;
        for (index, &start) in self.points.iter().enumerate() {
            let offsets: Vec<_> = self.points[index..]
                .iter()
                .chain(&self.points[..index])
                .map(|&point| {
                    forward_distance(self.period, start, point).expect("canonical coordinates")
                })
                .collect();
            let key = (*offsets.last().expect("nonempty offsets"), offsets, start);
            if best.as_ref().is_none_or(|previous| &key < previous) {
                best = Some(key);
            }
        }
        let start = best.expect("nonempty set").2;
        let index = self
            .points
            .binary_search(&start)
            .expect("start belongs to set");
        self.points[index..]
            .iter()
            .chain(&self.points[..index])
            .copied()
            .collect()
    }

    fn zero_pattern(&self) -> Vec<u32> {
        let order = self.normal_order();
        let Some(&start) = order.first() else {
            return Vec::new();
        };
        order
            .into_iter()
            .map(|point| {
                forward_distance(self.period, start, point).expect("canonical coordinates")
            })
            .collect()
    }

    /// Return the lesser zero-based normal pattern of this set and its reflection.
    pub fn prime_form(&self) -> Self {
        let original = self.zero_pattern();
        let reflected = self.reflected(0).zero_pattern();
        Self {
            period: self.period,
            points: original.min(reflected),
        }
    }

    /// Count unordered pairs by their shorter circular distance.
    ///
    /// Each antipodal pair is counted once. Only occupied classes are stored.
    pub fn interval_class_counts(&self) -> BTreeMap<u32, u64> {
        let mut counts = BTreeMap::new();
        for (index, &first) in self.points.iter().enumerate() {
            for &second in &self.points[index + 1..] {
                let distance =
                    forward_distance(self.period, first, second).expect("canonical coordinates");
                let class = distance.min(self.period - distance);
                *counts.entry(class).or_insert(0) += 1;
            }
        }
        counts
    }

    /// Enumerate distinct T/I images in ascending set order.
    ///
    /// For a nonempty set this visits every shift, so time and output can grow
    /// with the period. Empty sets return immediately.
    pub fn orbit(&self) -> Vec<Self> {
        if self.points.is_empty() {
            return vec![self.clone()];
        }
        let mut images = BTreeSet::new();
        for shift in 0..self.period {
            images.insert(self.translated(i64::from(shift)));
            images.insert(self.reflected(i64::from(shift)));
        }
        images.into_iter().collect()
    }

    /// Iterate over ascending shifts for which this translated set contains
    /// the target. Symmetric roots are retained. Different periods never match.
    ///
    /// Empty targets match every shift. The search is lazy and uses no
    /// period-sized allocation. Obtain the image with [`Self::translated`].
    pub fn translated_containing<'a>(&'a self, target: &'a Self) -> impl Iterator<Item = u32> + 'a {
        let end = if self.period == target.period && target.points.len() <= self.points.len() {
            self.period
        } else {
            0
        };
        (0..end).filter(move |&shift| {
            target.points.iter().all(|&point| {
                let preimage =
                    forward_distance(self.period, shift, point).expect("canonical coordinates");
                self.contains(preimage)
            })
        })
    }
}

/// Return the first index of each distinct left rotation, in index order.
///
/// An empty slice has no rotations. For an equivalence relation, the first
/// return to the original word is its period. All earlier rotations are
/// distinct, since a repeated rotation can be cancelled by rotating back.
pub fn distinct_rotation_indices<T: Eq>(values: &[T]) -> Vec<usize> {
    let period = (1..values.len())
        .find(|&index| {
            values[index..]
                .iter()
                .chain(&values[..index])
                .eq(values.iter())
        })
        .unwrap_or(values.len());
    (0..period).collect()
}

/// A lazy iterator over increasing fixed-size subsets of `0..bound`.
#[derive(Debug, Clone)]
pub struct Combinations<const N: usize> {
    bound: u32,
    next: Option<[u32; N]>,
}

/// Enumerate increasing arrays in lexicographic order without heap allocation.
///
/// There is one empty array for `N = 0`. If `N` exceeds the bound there
/// are no arrays.
///
/// # Examples
/// ```
/// use music_comp_discrete_maths::finite::combinations;
/// assert_eq!(combinations::<2>(4).collect::<Vec<_>>(),
///            [[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]]);
/// ```
pub fn combinations<const N: usize>(bound: u32) -> Combinations<N> {
    let next = if u32::try_from(N).is_ok_and(|n| n <= bound) {
        Some(std::array::from_fn(|i| {
            u32::try_from(i).expect("index below bound")
        }))
    } else {
        None
    };
    Combinations { bound, next }
}

impl<const N: usize> Iterator for Combinations<N> {
    type Item = [u32; N];

    fn next(&mut self) -> Option<Self::Item> {
        let result = self.next.take()?;
        let mut next = result;
        for index in (0..N).rev() {
            let maximum = self.bound - u32::try_from(N - index).expect("size within bound");
            if next[index] < maximum {
                next[index] += 1;
                for j in index + 1..N {
                    next[j] = next[j - 1] + 1;
                }
                self.next = Some(next);
                break;
            }
        }
        Some(result)
    }
}

impl<const N: usize> std::iter::FusedIterator for Combinations<N> {}

/// Find the unique removed and added elements between two canonical slices.
///
/// Both slices must be strictly increasing and have equal lengths. Invalid
/// slices, identical slices and multiple exchanges all return `None`. The
/// merge uses no heap allocation. Coordinates must share an ambient domain.
pub fn single_exchange<T: Ord + Copy>(before: &[T], after: &[T]) -> Option<(T, T)> {
    if before.len() != after.len()
        || !before.windows(2).all(|pair| pair[0] < pair[1])
        || !after.windows(2).all(|pair| pair[0] < pair[1])
    {
        return None;
    }
    let (mut i, mut j) = (0, 0);
    let (mut removed, mut added) = (None, None);
    while i < before.len() || j < after.len() {
        match (before.get(i), after.get(j)) {
            (Some(a), Some(b)) if a == b => {
                i += 1;
                j += 1;
            }
            (Some(a), Some(b)) if a < b => {
                if removed.replace(*a).is_some() {
                    return None;
                }
                i += 1;
            }
            (Some(a), None) => {
                if removed.replace(*a).is_some() {
                    return None;
                }
                i += 1;
            }
            (_, Some(b)) => {
                if added.replace(*b).is_some() {
                    return None;
                }
                j += 1;
            }
            (None, None) => break,
        }
    }
    Some((removed?, added?))
}

/// Reduce and sort forward distances from a root, then take successive
/// differences from zero. Repeated coordinates retain zero steps. The closing
/// gap is omitted.
///
/// # Errors
/// Returns [`CycleError::ZeroPeriod`] for a zero period.
///
/// # Examples
/// ```
/// use music_comp_discrete_maths::finite::rooted_steps;
/// assert_eq!(rooted_steps(12, 10, &[2, 5, 10])?, [0, 4, 3]);
/// # Ok::<(), music_comp_discrete_maths::cyclic::CycleError>(())
/// ```
pub fn rooted_steps(period: u32, root: u32, others: &[u32]) -> Result<Vec<u32>, CycleError> {
    if period == 0 {
        return Err(CycleError::ZeroPeriod);
    }
    let root = root % period;
    let mut distances: Vec<_> = others
        .iter()
        .map(|&point| {
            forward_distance(period, root, point % period).expect("canonical coordinates")
        })
        .collect();
    distances.sort_unstable();
    let mut previous = 0;
    Ok(distances
        .into_iter()
        .map(|distance| {
            let step = distance - previous;
            previous = distance;
            step
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::Combinations;

    #[test]
    fn final_combination_at_maximum_bound() {
        let mut combinations = Combinations {
            bound: u32::MAX,
            next: Some([u32::MAX - 2, u32::MAX - 1]),
        };
        assert_eq!(combinations.next(), Some([u32::MAX - 2, u32::MAX - 1]));
        assert_eq!(combinations.next(), None);
        assert_eq!(combinations.next(), None);
    }
}

mod actions;
pub use actions::{ChainError, OrbitIndex, try_chain};
