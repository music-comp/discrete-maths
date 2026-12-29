//! Finite projections, choices of origins and regular actions on a fibre.
//!
//! State IDs are positions in the original projection input. A fibre lists
//! those IDs in increasing order. An action on a fibre uses their local ranks.
//!
//! In *Four Returns*, the two midpoint arrivals differ by one scalar step.
//! The quintal and quartal stacks at the opening generate two families of
//! voicings over the same four pitch classes. Here the four states in the
//! quintal family are numbered in successor order.
//!
//! ```
//! use music_comp_discrete_maths::{
//!     fibre::{Projection, Torsor},
//!     group::{FiniteAction, Permutation, PermutationGroup},
//!     finite::CyclicSet,
//!     traversal::PeriodicScale,
//! };
//! let chord = CyclicSet::new(12, [0, 5, 8, 11])?;
//! let scale = PeriodicScale::new(&chord, 47)?;
//! let down = [47, 53, 60, 68];
//! let up = down.map(|v| scale.shift(v, 1).unwrap().coordinate);
//! assert_eq!(up, [48, 56, 65, 71]);
//! let mut voicings = vec![down];
//! for _ in 1..4 {
//!     let previous = *voicings.last().unwrap();
//!     voicings.push(previous.map(|v| scale.shift(v, 1).unwrap().coordinate));
//! }
//! assert_eq!(voicings[1], up);
//! let projection = Projection::new(1, vec![0; voicings.len()])?;
//! let section = projection.section(&[1])?;
//! let cycle = Permutation::new(vec![1, 2, 3, 0])?;
//! let group = PermutationGroup::new(4, &[cycle], 4)?;
//! let action = FiniteAction::new(&group, 4, Clone::clone)?;
//! let torsor = Torsor::new(&projection, 0, &action)?;
//! let motion = torsor.relative(section.states()[0], 3)?;
//! assert_eq!(torsor.apply(1, motion)?, 3);
//! assert_eq!(motion.images()[1], 3);
//! assert_eq!(voicings[torsor.apply(1, motion)?], voicings[3]);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::{collections::BTreeMap, error::Error, fmt};

use crate::group::{FiniteAction, Permutation};

/// A failed projection, section or torsor operation.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FibreError {
    /// A supplied image is outside the base.
    InvalidImage {
        state: usize,
        image: usize,
        base_count: usize,
    },
    /// A state ID is outside the projection domain.
    InvalidState { state: usize, state_count: usize },
    /// A base ID is outside the projection codomain.
    InvalidBase { base: usize, base_count: usize },
    /// A global state does not belong to the selected fibre.
    OutsideFibre { state: usize },
    /// A full section cannot select a member of an empty fibre.
    EmptyFibre { base: usize },
    /// A section needs exactly one state per base point.
    SectionLength { expected: usize, actual: usize },
    /// A section entry projects to a different base point.
    WrongFibre {
        state: usize,
        expected: usize,
        actual: usize,
    },
    /// The action carrier and selected fibre differ in size.
    ActionSize {
        fibre_size: usize,
        action_size: usize,
    },
    /// The orbit of the first local point does not cover the fibre.
    NotTransitive {
        orbit_size: usize,
        fibre_size: usize,
    },
    /// The source group has more elements than the fibre has states.
    NotFree {
        group_order: usize,
        fibre_size: usize,
    },
    /// The supplied permutation is not an element of the source group.
    ForeignElement { degree: usize, group_degree: usize },
}

impl fmt::Display for FibreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidImage {
                state,
                image,
                base_count,
            } => write!(
                f,
                "state {state} has image {image} outside base of size {base_count}"
            ),
            Self::InvalidState { state, state_count } => {
                write!(f, "state {state} outside domain of size {state_count}")
            }
            Self::InvalidBase { base, base_count } => {
                write!(f, "base {base} outside codomain of size {base_count}")
            }
            Self::OutsideFibre { state } => {
                write!(f, "state {state} is outside the selected fibre")
            }
            Self::EmptyFibre { base } => write!(f, "fibre over {base} is empty"),
            Self::SectionLength { expected, actual } => {
                write!(f, "section needs {expected} states, got {actual}")
            }
            Self::WrongFibre {
                state,
                expected,
                actual,
            } => write!(f, "state {state} projects to {actual}, expected {expected}"),
            Self::ActionSize {
                fibre_size,
                action_size,
            } => write!(
                f,
                "fibre size {fibre_size} differs from action size {action_size}"
            ),
            Self::NotTransitive {
                orbit_size,
                fibre_size,
            } => write!(
                f,
                "orbit size {orbit_size} does not cover fibre of size {fibre_size}"
            ),
            Self::NotFree {
                group_order,
                fibre_size,
            } => write!(
                f,
                "group order {group_order} exceeds fibre size {fibre_size}"
            ),
            Self::ForeignElement {
                degree,
                group_degree,
            } => write!(
                f,
                "permutation of degree {degree} is outside the group of degree {group_degree}"
            ),
        }
    }
}

impl Error for FibreError {}

/// A total function from indexed states to indexed base points.
///
/// Only occupied fibres are stored. Construction takes O(n log(k+1)) time
/// and O(n+k) space for n states and k occupied base points.
#[derive(Debug, Clone)]
pub struct Projection {
    base_count: usize,
    images: Vec<usize>,
    fibres: BTreeMap<usize, Vec<usize>>,
}

impl Projection {
    /// Check images in state order and retain their original positions.
    ///
    /// # Errors
    /// Returns the first image outside `0..base_count`.
    pub fn new(base_count: usize, images: Vec<usize>) -> Result<Self, FibreError> {
        let mut fibres: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (state, &image) in images.iter().enumerate() {
            if image >= base_count {
                return Err(FibreError::InvalidImage {
                    state,
                    image,
                    base_count,
                });
            }
            fibres.entry(image).or_default().push(state);
        }
        Ok(Self {
            base_count,
            images,
            fibres,
        })
    }

    /// Number of states in the domain.
    pub fn state_count(&self) -> usize {
        self.images.len()
    }

    /// Number of base points, including unoccupied points.
    pub fn base_count(&self) -> usize {
        self.base_count
    }

    /// Project a global state ID in constant time.
    ///
    /// # Errors
    /// Returns `InvalidState` for an ID outside the domain.
    pub fn project(&self, state: usize) -> Result<usize, FibreError> {
        self.images
            .get(state)
            .copied()
            .ok_or(FibreError::InvalidState {
                state,
                state_count: self.state_count(),
            })
    }

    /// Borrow the ascending global IDs over a base point in O(log(k+1)) time.
    /// An unoccupied point has an empty slice.
    ///
    /// # Errors
    /// Returns `InvalidBase` for a point outside the codomain.
    pub fn fibre(&self, base: usize) -> Result<&[usize], FibreError> {
        if base >= self.base_count {
            return Err(FibreError::InvalidBase {
                base,
                base_count: self.base_count,
            });
        }
        Ok(self.fibres.get(&base).map_or(&[], Vec::as_slice))
    }

    /// Validate one global state per base point, in base order.
    /// Validation and copying take O(b) time and O(b) space for b base points.
    ///
    /// # Errors
    /// Checks length first, then each state and its membership in order.
    pub fn section(&self, states: &[usize]) -> Result<Section<'_>, FibreError> {
        if states.len() != self.base_count {
            return Err(FibreError::SectionLength {
                expected: self.base_count,
                actual: states.len(),
            });
        }
        for (base, &state) in states.iter().enumerate() {
            let actual = self.project(state)?;
            if actual != base {
                return Err(FibreError::WrongFibre {
                    state,
                    expected: base,
                    actual,
                });
            }
        }
        Ok(Section {
            projection: self,
            states: states.to_vec(),
        })
    }

    /// Select the lowest global ID in each fibre.
    /// This choice depends on input order and is not intrinsic.
    /// This visits at most the occupied base points and uses O(b) space
    /// for a successful section of b base points.
    ///
    /// # Errors
    /// Returns the first missing base point without visiting a large empty base.
    pub fn first_section(&self) -> Result<Section<'_>, FibreError> {
        let mut next = 0;
        for &base in self.fibres.keys() {
            if base != next {
                return Err(FibreError::EmptyFibre { base: next });
            }
            next += 1;
        }
        if next != self.base_count {
            return Err(FibreError::EmptyFibre { base: next });
        }
        let states = self.fibres.values().map(|f| f[0]).collect();
        Ok(Section {
            projection: self,
            states,
        })
    }
}

/// A checked choice of one global state over each base point.
#[derive(Debug, Clone)]
pub struct Section<'a> {
    projection: &'a Projection,
    states: Vec<usize>,
}

impl<'a> Section<'a> {
    /// The selected global state IDs in base order.
    pub fn states(&self) -> &[usize] {
        &self.states
    }

    /// The exact projection whose fibres contain these states.
    pub fn projection(&self) -> &'a Projection {
        self.projection
    }
}

/// A regular action on one nonempty fibre of a projection.
///
/// Local action points are ranks in the ascending global IDs of the fibre.
/// The source group is retained in full. By orbit–stabiliser, a full orbit
/// of 0 and equal group and fibre sizes imply a trivial stabiliser. Transitivity
/// conjugates the other stabilisers to it, so the action is free everywhere.
#[derive(Debug)]
pub struct Torsor<'a> {
    states: &'a [usize],
    action: &'a FiniteAction,
}

impl<'a> Torsor<'a> {
    /// Check the base, nonemptiness, carrier size, orbit and source group order.
    /// The orbit check visits the acting elements and sorts distinct images.
    ///
    /// # Errors
    /// Returns the first failed check in the order above.
    pub fn new(
        projection: &'a Projection,
        base: usize,
        action: &'a FiniteAction,
    ) -> Result<Self, FibreError> {
        let states = projection.fibre(base)?;
        if states.is_empty() {
            return Err(FibreError::EmptyFibre { base });
        }
        if action.points() != states.len() {
            return Err(FibreError::ActionSize {
                fibre_size: states.len(),
                action_size: action.points(),
            });
        }
        let orbit_size = action.orbit(0).expect("nonempty action").len();
        if orbit_size != states.len() {
            return Err(FibreError::NotTransitive {
                orbit_size,
                fibre_size: states.len(),
            });
        }
        let group_order = action.group().order();
        if group_order != states.len() {
            return Err(FibreError::NotFree {
                group_order,
                fibre_size: states.len(),
            });
        }
        Ok(Self { states, action })
    }

    fn local(&self, state: usize) -> Result<usize, FibreError> {
        self.states
            .binary_search(&state)
            .map_err(|_| FibreError::OutsideFibre { state })
    }

    /// The global state IDs in local action order.
    pub fn states(&self) -> &[usize] {
        self.states
    }

    /// Find the unique source group element carrying `from` to `to`.
    /// Coordinates relative to origin z are `relative(z, state)`.
    /// Changing z changes these coordinates. Lookup uses binary searches and
    /// scans at most the source group order.
    ///
    /// # Errors
    /// Checks `from` before `to` and rejects IDs outside this fibre.
    pub fn relative(&self, from: usize, to: usize) -> Result<&Permutation, FibreError> {
        let from = self.local(from)?;
        let to = self.local(to)?;
        Ok(self
            .action
            .witness(from, to)
            .expect("valid local points")
            .expect("transitive action"))
    }

    /// Apply a source group element to a global state.
    /// For f states, group degree d and order g, lookup takes
    /// O(log(f+1) + (d+1) log(g+1)) time.
    ///
    /// # Errors
    /// Checks the state first, then rejects a permutation outside the source
    /// group, including one of the same degree.
    pub fn apply(&self, start: usize, element: &Permutation) -> Result<usize, FibreError> {
        let local = self.local(start)?;
        let induced = self
            .action
            .induced(element)
            .ok_or(FibreError::ForeignElement {
                degree: element.degree(),
                group_degree: self.action.group().degree(),
            })?;
        Ok(self.states[induced.apply(local).expect("checked action degree")])
    }
}
