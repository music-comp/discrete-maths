//! Checked permutations, generated finite groups and their actions on indexed points.
//!
//! Products apply the rightmost permutation first. Acting elements remain distinct
//! even when their induced permutations coincide.

use std::collections::BTreeMap;
use std::fmt;

/// Invalid permutation, bounded closure or action data.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GroupError {
    /// An image is outside the permutation's degree.
    ImageOutOfRange {
        index: usize,
        image: usize,
        degree: usize,
    },
    /// Two positions have the same image.
    DuplicateImage { image: usize },
    /// Permutations or generators have incompatible degrees.
    DegreeMismatch { expected: usize, actual: usize },
    /// Storage for the identity cannot be reserved.
    DegreeTooLarge { degree: usize },
    /// The requested number of distinct elements cannot contain the closure.
    LimitExceeded { limit: usize },
    /// The induced permutation of the identity is not the identity.
    IdentityViolation,
    /// The supplied map fails to preserve a product.
    MultiplicationViolation { left: usize, right: usize },
    /// An indexed point is outside the action's carrier.
    PointOutOfRange { point: usize, points: usize },
}

impl fmt::Display for GroupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ImageOutOfRange {
                index,
                image,
                degree,
            } => write!(f, "image {image} at {index} is outside degree {degree}"),
            Self::DuplicateImage { image } => write!(f, "duplicate image {image}"),
            Self::DegreeMismatch { expected, actual } => {
                write!(f, "expected degree {expected}, got {actual}")
            }
            Self::DegreeTooLarge { degree } => {
                write!(f, "cannot allocate identity of degree {degree}")
            }
            Self::LimitExceeded { limit } => write!(f, "group closure exceeds limit {limit}"),
            Self::IdentityViolation => f.write_str("action does not preserve identity"),
            Self::MultiplicationViolation { left, right } => write!(
                f,
                "action does not preserve product of elements {left} and {right}"
            ),
            Self::PointOutOfRange { point, points } => {
                write!(f, "point {point} is outside carrier of size {points}")
            }
        }
    }
}

impl std::error::Error for GroupError {}

/// A bijection of `0..degree`, stored by its images.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Permutation {
    images: Vec<usize>,
}

impl Permutation {
    /// Check the owned list of images. The empty list is the degree-zero identity.
    ///
    /// # Errors
    /// Returns an error for an out-of-range or repeated image.
    pub fn new(images: Vec<usize>) -> Result<Self, GroupError> {
        let degree = images.len();
        let mut seen = vec![false; degree];
        for (index, &image) in images.iter().enumerate() {
            let Some(occupied) = seen.get_mut(image) else {
                return Err(GroupError::ImageOutOfRange {
                    index,
                    image,
                    degree,
                });
            };
            if *occupied {
                return Err(GroupError::DuplicateImage { image });
            }
            *occupied = true;
        }
        Ok(Self { images })
    }

    /// The identity on `0..degree`.
    ///
    /// # Panics
    /// Panics if the requested vector exceeds the platform's allocation capacity.
    pub fn identity(degree: usize) -> Self {
        Self {
            images: (0..degree).collect(),
        }
    }

    /// The number of points in the domain.
    pub fn degree(&self) -> usize {
        self.images.len()
    }

    /// The images in domain order.
    pub fn images(&self) -> &[usize] {
        &self.images
    }

    /// Apply to a point, returning `None` outside the domain.
    pub fn apply(&self, point: usize) -> Option<usize> {
        self.images.get(point).copied()
    }

    /// Reverse this bijection.
    pub fn inverse(&self) -> Self {
        let mut images = vec![0; self.degree()];
        for (point, &image) in self.images.iter().enumerate() {
            images[image] = point;
        }
        Self { images }
    }

    /// Compose `self` after `right`, applying `right` first.
    ///
    /// # Errors
    /// Returns an error if the degrees differ.
    ///
    /// ```
    /// use music_comp_discrete_maths::group::Permutation;
    /// let a = Permutation::new(vec![1, 0, 2])?;
    /// let b = Permutation::new(vec![1, 2, 0])?;
    /// assert_eq!(a.compose(&b)?.images(), [0, 2, 1]);
    /// # Ok::<(), music_comp_discrete_maths::group::GroupError>(())
    /// ```
    pub fn compose(&self, right: &Self) -> Result<Self, GroupError> {
        if self.degree() != right.degree() {
            return Err(GroupError::DegreeMismatch {
                expected: self.degree(),
                actual: right.degree(),
            });
        }
        Ok(Self {
            images: right.images.iter().map(|&i| self.images[i]).collect(),
        })
    }
}

/// The complete subgroup generated by permutations of a fixed degree.
///
/// Elements are in deterministic breadth-first discovery order, with generators
/// tried in input order. For degree d, closure takes
/// O(|G| (1 + |generators|) (d + 1) log(|G| + 1)) time and
/// O(|G| (d + 1)) storage. Degrees must be materialisable as vectors of indices.
/// The limit bounds distinct elements, including identity, and does not reserve
/// memory or bound the number of products attempted.
#[derive(Debug, Clone)]
pub struct PermutationGroup {
    degree: usize,
    elements: Vec<Permutation>,
    indices: BTreeMap<Permutation, usize>,
}

impl PermutationGroup {
    /// Generate the subgroup, rejecting a closure larger than `limit`.
    ///
    /// # Errors
    /// Rejects mismatched degrees, an unallocatable identity and a limit too
    /// small for the complete group. Other allocations use the standard allocator.
    pub fn new(
        degree: usize,
        generators: &[Permutation],
        limit: usize,
    ) -> Result<Self, GroupError> {
        for generator in generators {
            if generator.degree() != degree {
                return Err(GroupError::DegreeMismatch {
                    expected: degree,
                    actual: generator.degree(),
                });
            }
        }
        if limit == 0 {
            return Err(GroupError::LimitExceeded { limit });
        }
        let mut images = Vec::new();
        images
            .try_reserve_exact(degree)
            .map_err(|_| GroupError::DegreeTooLarge { degree })?;
        images.extend(0..degree);
        let identity = Permutation { images };
        let mut indices = BTreeMap::from([(identity.clone(), 0)]);
        let mut elements = vec![identity];
        let mut frontier = 0;
        while frontier < elements.len() {
            for generator in generators {
                let product = elements[frontier].compose(generator)?;
                if !indices.contains_key(&product) {
                    if elements.len() == limit {
                        return Err(GroupError::LimitExceeded { limit });
                    }
                    indices.insert(product.clone(), elements.len());
                    elements.push(product);
                }
            }
            frontier += 1;
        }
        Ok(Self {
            degree,
            elements,
            indices,
        })
    }

    /// The degree of each acting permutation.
    pub fn degree(&self) -> usize {
        self.degree
    }

    /// All acting elements, starting with identity.
    pub fn elements(&self) -> &[Permutation] {
        &self.elements
    }

    /// The number of distinct acting elements.
    pub fn order(&self) -> usize {
        self.elements.len()
    }

    /// Test membership in this group.
    pub fn contains(&self, element: &Permutation) -> bool {
        self.indices.contains_key(element)
    }
}

/// A checked action of a permutation group on `0..points`.
///
/// Induced maps are stored in group order. Validation evaluates the supplied
/// function once per element and checks all |G|² products. For group degree d
/// and carrier size p, validation takes O(|G|² ((d + 1) log(|G| + 1) + p + 1))
/// time plus the callback costs, and O(|G| (d + p + 1)) storage. The caller
/// must supply materialisable permutations and carrier size.
#[derive(Debug, Clone)]
pub struct FiniteAction {
    group: PermutationGroup,
    points: usize,
    maps: Vec<Permutation>,
    image_size: usize,
}

impl FiniteAction {
    /// Evaluate and validate an assignment of induced permutations.
    ///
    /// # Errors
    /// Rejects wrong degrees, a nonidentity image of identity, and any product
    /// that the assignment fails to preserve.
    pub fn new(
        group: &PermutationGroup,
        points: usize,
        mut map: impl FnMut(&Permutation) -> Permutation,
    ) -> Result<Self, GroupError> {
        let mut maps = Vec::with_capacity(group.order());
        for element in group.elements() {
            let induced = map(element);
            if induced.degree() != points {
                return Err(GroupError::DegreeMismatch {
                    expected: points,
                    actual: induced.degree(),
                });
            }
            maps.push(induced);
        }
        if !maps[0].images.iter().copied().eq(0..points) {
            return Err(GroupError::IdentityViolation);
        }
        for (left, a) in group.elements().iter().enumerate() {
            for (right, b) in group.elements().iter().enumerate() {
                let product = a.compose(b)?;
                let index = group.indices[&product];
                if maps[left].compose(&maps[right])? != maps[index] {
                    return Err(GroupError::MultiplicationViolation { left, right });
                }
            }
        }
        let image_size = maps.iter().collect::<std::collections::BTreeSet<_>>().len();
        Ok(Self {
            group: group.clone(),
            points,
            maps,
            image_size,
        })
    }

    /// The acting group, including elements with identical induced maps.
    pub fn group(&self) -> &PermutationGroup {
        &self.group
    }

    /// Number of indexed points acted upon.
    pub fn points(&self) -> usize {
        self.points
    }

    /// The induced map of an acting element, or `None` for a nonmember.
    pub fn induced(&self, element: &Permutation) -> Option<&Permutation> {
        self.group.indices.get(element).map(|&i| &self.maps[i])
    }

    /// Distinct points reachable from `point`, in ascending order.
    ///
    /// # Errors
    /// Returns an error for an invalid point.
    pub fn orbit(&self, point: usize) -> Result<Vec<usize>, GroupError> {
        self.check_point(point)?;
        Ok(self
            .maps
            .iter()
            .map(|m| m.images[point])
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect())
    }

    /// Acting elements fixing the point, in group order.
    ///
    /// # Errors
    /// Returns an error for an invalid point.
    pub fn stabilizer(&self, point: usize) -> Result<Vec<Permutation>, GroupError> {
        self.check_point(point)?;
        Ok(self
            .group
            .elements
            .iter()
            .zip(&self.maps)
            .filter(|(_, m)| m.images[point] == point)
            .map(|(g, _)| g.clone())
            .collect())
    }

    /// Acting elements fixing every point, in group order.
    pub fn kernel(&self) -> Vec<Permutation> {
        self.group
            .elements
            .iter()
            .zip(&self.maps)
            .filter(|(_, m)| m.images.iter().copied().eq(0..self.points))
            .map(|(g, _)| g.clone())
            .collect()
    }

    /// Number of distinct induced permutations.
    pub fn image_size(&self) -> usize {
        self.image_size
    }

    /// All acting elements carrying `from` to `to`, in group order.
    ///
    /// The iterator borrows the acting elements. Distinct elements are retained
    /// even if their induced maps coincide. A valid unreachable pair yields
    /// no elements. The diagonal yields the elements of the stabilizer.
    /// For any witness `w`, the results as a set are both
    /// `w Stab(from)` and `Stab(to) w`, with rightmost-first composition.
    ///
    /// Validation takes constant time. Exhausting the iterator scans `|G|`
    /// elements in O(|G|) time and O(1) auxiliary space.
    ///
    /// # Errors
    /// Checks `from` first, then `to`, and returns an error immediately for
    /// the first invalid point.
    ///
    /// ```
    /// use music_comp_discrete_maths::group::{FiniteAction, Permutation, PermutationGroup};
    /// let swap = Permutation::new(vec![1, 0])?;
    /// let group = PermutationGroup::new(2, std::slice::from_ref(&swap), 2)?;
    /// let action = FiniteAction::new(&group, 3, |g| {
    ///     let mut images = g.images().to_vec();
    ///     images.push(2);
    ///     Permutation::new(images).unwrap()
    /// })?;
    /// let matches: Vec<_> = action.transporters(0, 1)?.collect();
    /// assert_eq!(matches, [&swap]);
    /// assert_eq!(action.transporters(0, 2)?.count(), 0);
    /// # Ok::<(), music_comp_discrete_maths::group::GroupError>(())
    /// ```
    pub fn transporters(
        &self,
        from: usize,
        to: usize,
    ) -> Result<impl Iterator<Item = &Permutation> + '_, GroupError> {
        self.check_point(from)?;
        self.check_point(to)?;
        Ok(self
            .group
            .elements
            .iter()
            .zip(&self.maps)
            .filter(move |(_, m)| m.images[from] == to)
            .map(|(g, _)| g))
    }

    /// First acting element carrying `from` to `to`, in group order.
    /// Valid unreachable pairs return `Ok(None)`.
    ///
    /// # Errors
    /// Returns an error if either point is invalid.
    pub fn witness(&self, from: usize, to: usize) -> Result<Option<&Permutation>, GroupError> {
        Ok(self.transporters(from, to)?.next())
    }

    fn check_point(&self, point: usize) -> Result<(), GroupError> {
        if point < self.points {
            Ok(())
        } else {
            Err(GroupError::PointOutOfRange {
                point,
                points: self.points,
            })
        }
    }
}
