//! Integer translations over the ranks of a finite connection.

use std::{collections::BTreeMap, error::Error, fmt};

use super::{Connection, SearchError, TransportError};
use crate::group::Permutation;

/// Failure while constructing or applying an integer lift.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum IntegerLiftError {
    /// A finite connection or projection operation failed.
    Transport(TransportError),
    /// A map needs one offset per source rank.
    Arity { expected: usize, actual: usize },
    /// Two maps have different degrees.
    Degree { expected: usize, actual: usize },
    /// The requested local rank is outside the map.
    Rank { rank: usize, degree: usize },
    /// A directed edge was supplied twice.
    Duplicate { from: usize, to: usize },
    /// A directed edge has no supplied offsets.
    Missing { from: usize, to: usize },
    /// Opposite edges are not inverse lifts.
    InconsistentInverse { from: usize, to: usize },
    /// A coordinate, offset sum or negated offset is outside the i64 range.
    Overflow,
    /// The number of representative rows differs from the vertex count.
    ShiftCount { expected: usize, actual: usize },
    /// A representative row has the wrong number of local ranks.
    ShiftArity {
        vertex: usize,
        expected: usize,
        actual: usize,
    },
}

impl fmt::Display for IntegerLiftError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Transport(e) => e.fmt(f),
            Self::Arity { expected, actual } => {
                write!(f, "expected {expected} offsets, got {actual}")
            }
            Self::Degree { expected, actual } => {
                write!(f, "expected degree {expected}, got {actual}")
            }
            Self::Rank { rank, degree } => write!(f, "rank {rank} outside degree {degree}"),
            Self::Duplicate { from, to } => write!(f, "duplicate offsets for {from} -> {to}"),
            Self::Missing { from, to } => write!(f, "missing offsets for {from} -> {to}"),
            Self::InconsistentInverse { from, to } => {
                write!(f, "lifts on {from} and {to} are not inverses")
            }
            Self::Overflow => f.write_str("integer lift exceeds the i64 range"),
            Self::ShiftCount { expected, actual } => {
                write!(f, "expected {expected} shift rows, got {actual}")
            }
            Self::ShiftArity {
                vertex,
                expected,
                actual,
            } => write!(f, "vertex {vertex} needs {expected} shifts, got {actual}"),
        }
    }
}

impl Error for IntegerLiftError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Transport(e) => Some(e),
            _ => None,
        }
    }
}

impl From<TransportError> for IntegerLiftError {
    fn from(error: TransportError) -> Self {
        Self::Transport(error)
    }
}

/// A permutation of local ranks with one signed offset per source rank.
///
/// Coordinates and offsets use i64. A map may contain i64::MIN, although
/// reversing it then fails. Operations never wrap or saturate.
///
/// ```
/// use music_comp_discrete_maths::{group::Permutation, transport::IntegerMap};
/// let map = IntegerMap::new(Permutation::new(vec![1, 0])?, vec![0, 1])?;
/// assert_eq!(map.apply(1, 4)?, (0, 5));
/// assert_eq!(map.inverse()?.apply(0, 5)?, (1, 4));
/// assert_eq!(map.compose(&map)?.offsets(), [1, 1]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntegerMap {
    permutation: Permutation,
    offsets: Vec<i64>,
}

impl IntegerMap {
    /// Check that the offset count equals the permutation degree.
    ///
    /// # Errors
    /// Returns an arity error for an incompatible offset list.
    pub fn new(permutation: Permutation, offsets: Vec<i64>) -> Result<Self, IntegerLiftError> {
        if offsets.len() != permutation.degree() {
            return Err(IntegerLiftError::Arity {
                expected: permutation.degree(),
                actual: offsets.len(),
            });
        }
        Ok(Self {
            permutation,
            offsets,
        })
    }

    /// The identity on this many ranks, with zero offsets.
    pub fn identity(degree: usize) -> Self {
        Self {
            permutation: Permutation::identity(degree),
            offsets: vec![0; degree],
        }
    }

    /// The finite part of the map.
    pub fn permutation(&self) -> &Permutation {
        &self.permutation
    }

    /// Offsets in source rank order.
    pub fn offsets(&self) -> &[i64] {
        &self.offsets
    }

    /// Apply to a local rank and coordinate in constant time.
    ///
    /// # Errors
    /// Checks the rank first, then the coordinate addition.
    pub fn apply(&self, rank: usize, coordinate: i64) -> Result<(usize, i64), IntegerLiftError> {
        let degree = self.permutation.degree();
        let target = self
            .permutation
            .apply(rank)
            .ok_or(IntegerLiftError::Rank { rank, degree })?;
        let offset = self.offsets[rank];
        Ok((
            target,
            coordinate
                .checked_add(offset)
                .ok_or(IntegerLiftError::Overflow)?,
        ))
    }

    /// Reverse the permutation and negate offsets at their target ranks.
    /// Takes O(d) time and space for degree d.
    ///
    /// # Errors
    /// Returns overflow if any offset is i64::MIN.
    pub fn inverse(&self) -> Result<Self, IntegerLiftError> {
        let mut offsets = vec![0; self.offsets.len()];
        for (rank, &target) in self.permutation.images().iter().enumerate() {
            offsets[target] = self.offsets[rank]
                .checked_neg()
                .ok_or(IntegerLiftError::Overflow)?;
        }
        Ok(Self {
            permutation: self.permutation.inverse(),
            offsets,
        })
    }

    /// Apply `right` first and then this map. Takes O(d) time and space.
    ///
    /// # Errors
    /// Checks degree before adding offsets at the arriving ranks in source
    /// order. An unrepresentable sum fails even when some coordinates could
    /// still be carried through the two maps.
    pub fn compose(&self, right: &Self) -> Result<Self, IntegerLiftError> {
        let degree = self.permutation.degree();
        if right.permutation.degree() != degree {
            return Err(IntegerLiftError::Degree {
                expected: degree,
                actual: right.permutation.degree(),
            });
        }
        let offsets = right
            .permutation
            .images()
            .iter()
            .enumerate()
            .map(|(rank, &target)| {
                right.offsets[rank]
                    .checked_add(self.offsets[target])
                    .ok_or(IntegerLiftError::Overflow)
            })
            .collect::<Result<_, _>>()?;
        let permutation = self
            .permutation
            .compose(&right.permutation)
            .map_err(TransportError::from)?;
        Ok(Self {
            permutation,
            offsets,
        })
    }
}

/// An offset list for one directed edge, in source rank order.
pub type EdgeOffsets = (usize, usize, Vec<i64>);

/// A reframed finite connection and its offsets, ready for `IntegerConnection::new`.
pub type ReframedIntegerConnection<'a> = (Connection<'a>, Vec<EdgeOffsets>);

/// A checked integer lift of a borrowed finite connection.
///
/// The finite permutation on each directed edge comes from the connection.
/// Offsets use ascending global IDs as local ranks, even when IDs interleave.
/// Different components may have different degrees, including zero.
#[derive(Debug)]
pub struct IntegerConnection<'a> {
    connection: &'a Connection<'a>,
    maps: BTreeMap<(usize, usize), IntegerMap>,
}

impl<'a> IntegerConnection<'a> {
    /// Supply offsets for every directed edge, in either input order.
    ///
    /// Each triple is checked in input order for a finite edge, duplication,
    /// and arity. Coverage is checked in graph arc order, then inverse
    /// consistency in graph edge order. Both directions must have
    /// representable inverses. Each edge checks representability in both directions
    /// before comparing them. Construction stores the maps and takes linear
    /// work in the total number of ranks plus ordered edge lookups.
    ///
    /// # Errors
    /// Returns the first invalid edge, duplicate, arity, missing direction,
    /// inverse overflow or inconsistent inverse.
    pub fn new(
        connection: &'a Connection<'a>,
        offsets: impl IntoIterator<Item = (usize, usize, Vec<i64>)>,
    ) -> Result<Self, IntegerLiftError> {
        let mut maps = BTreeMap::new();
        for (from, to, offsets) in offsets {
            let permutation = connection.edge(from, to)?;
            if maps.contains_key(&(from, to)) {
                return Err(IntegerLiftError::Duplicate { from, to });
            }
            let map = IntegerMap::new(permutation.clone(), offsets)?;
            maps.insert((from, to), map);
        }
        for (from, to) in connection.graph().arcs() {
            if !maps.contains_key(&(from, to)) {
                return Err(IntegerLiftError::Missing { from, to });
            }
        }
        for (from, to) in connection.graph().edges() {
            let forward = &maps[&(from, to)];
            let backward = &maps[&(to, from)];
            let inverse = forward.inverse()?;
            // Check the other direction too, including its possible MIN offset.
            backward.inverse()?;
            if inverse != *backward {
                return Err(IntegerLiftError::InconsistentInverse { from, to });
            }
        }
        Ok(Self { connection, maps })
    }

    /// The finite connection underlying this lift.
    pub fn connection(&self) -> &'a Connection<'a> {
        self.connection
    }

    /// Borrow the lifted map on a directed edge.
    ///
    /// # Errors
    /// Uses the finite connection's vertex, loop and adjacency checks.
    pub fn edge(&self, from: usize, to: usize) -> Result<&IntegerMap, IntegerLiftError> {
        self.connection.edge(from, to)?;
        self.maps
            .get(&(from, to))
            .ok_or(IntegerLiftError::Missing { from, to })
    }

    /// Compose a path starting at a base vertex. Destinations exclude the
    /// start. An empty path is the identity on that fibre.
    ///
    /// Each prefix must have representable offsets, even if later steps
    /// cancel them. For L edges of degree d, work is O(d + L(d + log(A+1)))
    /// for A arcs, plus the initial fibre lookup. Temporary space is O(d).
    ///
    /// # Errors
    /// Checks the start, then each edge and prefix addition in order.
    pub fn walk(
        &self,
        start: usize,
        destinations: &[usize],
    ) -> Result<IntegerMap, IntegerLiftError> {
        Connection::vertex(self.connection.graph(), start)?;
        let degree = self
            .connection
            .projection()
            .fibre(start)
            .map_err(TransportError::from)?
            .len();
        let mut result = IntegerMap::identity(degree);
        let mut current = start;
        for &next in destinations {
            result = self.edge(current, next)?.compose(&result)?;
            current = next;
        }
        Ok(result)
    }

    /// Compare arrivals at their common destination, applying the inverse of
    /// the second walk before the first. The result acts on destination ranks.
    ///
    /// # Errors
    /// Checks the first walk, then the second, then their endpoints, before
    /// inverting and composing the maps. Each walk checks every prefix.
    pub fn compare(
        &self,
        start: usize,
        first: &[usize],
        second: &[usize],
    ) -> Result<IntegerMap, IntegerLiftError> {
        let a = self.walk(start, first)?;
        let b = self.walk(start, second)?;
        let end = first.last().copied().unwrap_or(start);
        let other = second.last().copied().unwrap_or(start);
        if end != other {
            return Err(TransportError::JoinMismatch {
                expected: end,
                actual: other,
            }
            .into());
        }
        a.compose(&b.inverse()?)
    }

    /// Change representatives by `shifts[vertex][old_rank]` periods.
    /// Coordinates become k minus the representative shift. Edge offsets are
    /// evaluated as c + source shift - target shift in i128, then narrowed once.
    /// All vertices, including isolated and empty fibres, require a row.
    ///
    /// # Errors
    /// Checks row count and arities in vertex order before arithmetic. Returns
    /// overflow for unrepresentable offsets or inverses and validates both
    /// directions of the resulting lift.
    pub fn rebase(&self, shifts: &[Vec<i64>]) -> Result<Self, IntegerLiftError> {
        let count = self.connection.graph().vertex_count();
        if shifts.len() != count {
            return Err(IntegerLiftError::ShiftCount {
                expected: count,
                actual: shifts.len(),
            });
        }
        for (vertex, row) in shifts.iter().enumerate() {
            let expected = self
                .connection
                .projection()
                .fibre(vertex)
                .map_err(TransportError::from)?
                .len();
            if row.len() != expected {
                return Err(IntegerLiftError::ShiftArity {
                    vertex,
                    expected,
                    actual: row.len(),
                });
            }
        }
        let mut offsets = Vec::with_capacity(self.maps.len());
        for (&(x, y), map) in &self.maps {
            let row = map
                .permutation()
                .images()
                .iter()
                .enumerate()
                .map(|(i, &j)| {
                    let value = i128::from(map.offsets()[i]) + i128::from(shifts[x][i])
                        - i128::from(shifts[y][j]);
                    i64::try_from(value).map_err(|_| IntegerLiftError::Overflow)
                })
                .collect::<Result<Vec<_>, _>>()?;
            offsets.push((x, y, row));
        }
        Self::new(self.connection, offsets)
    }

    /// Relabel each vertex's ranks using the supplied old-to-new frame.
    /// Returns a finite connection borrowing the original graph and projection,
    /// and offsets indexed by the new source ranks. Borrow the returned finite
    /// connection when constructing the new integer connection.
    ///
    /// # Errors
    /// Uses the finite connection's frame validation and conjugation.
    pub fn reframe(
        &self,
        frames: &[Permutation],
    ) -> Result<ReframedIntegerConnection<'a>, IntegerLiftError> {
        let finite = self.connection.reframe(frames)?;
        let mut offsets = Vec::with_capacity(self.maps.len());
        for (&(x, y), map) in &self.maps {
            let mut row = vec![0; map.offsets().len()];
            for (i, &new_rank) in frames[x].images().iter().enumerate() {
                row[new_rank] = map.offsets()[i];
            }
            offsets.push((x, y, row));
        }
        Ok((finite, offsets))
    }

    /// Find a shortest path between complete global states and coordinates.
    /// The direction gate receives the current pair and the destination base
    /// ID before the checked step. The validity policy then filters its result.
    /// Both policies must be deterministic. Neighbours are examined in ascending
    /// base order, and the budget counts distinct valid discoveries including
    /// the endpoints. Storage is O(D) for D discoveries, plus neighbour lists.
    ///
    /// ```
    /// use music_comp_discrete_maths::{
    ///     fibre::Projection, graph::Graph, group::Permutation,
    ///     transport::{Connection, IntegerConnection},
    /// };
    /// let graph = Graph::new(2, &[(0, 1)])?;
    /// let projection = Projection::new(2, vec![0, 1])?;
    /// let id = Permutation::identity(1);
    /// let finite = Connection::new(&graph, &projection, [(0, 1, id.clone()), (1, 0, id)])?;
    /// let lift = IntegerConnection::new(&finite, [(0, 1, vec![1]), (1, 0, vec![-1])])?;
    /// let path = lift.shortest_lift_by((0, 3), (1, 4), 2, |_, _| true, |_, _| true)?;
    /// assert_eq!(path, Some(vec![(0, 3), (1, 4)]));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    /// Checks the start ID and validity, then the goal, then the limit.
    /// A permitted step that overflows returns an integer lift error immediately.
    /// Only complete exploration returns `Ok(None)`.
    pub fn shortest_lift_by(
        &self,
        start: (usize, i64),
        goal: (usize, i64),
        limit: usize,
        valid: impl Fn(usize, i64) -> bool,
        allow: impl Fn((usize, i64), usize) -> bool,
    ) -> Result<Option<Vec<(usize, i64)>>, SearchError> {
        self.connection.search_by(
            start,
            goal,
            limit,
            |id, k| valid(id, *k),
            |id, &k, target| {
                if !allow((id, k), target) {
                    return Ok(None);
                }
                let (next, coordinate) = self.step((id, k), target)?;
                Ok(Some((next, coordinate)))
            },
        )
    }

    /// Carry one global state and coordinate across one directed edge.
    ///
    /// # Errors
    /// Checks the global ID, edge and selected coordinate in order.
    pub fn step(&self, state: (usize, i64), to: usize) -> Result<(usize, i64), IntegerLiftError> {
        let (global, coordinate) = state;
        let projection = self.connection.projection();
        let from = projection.project(global).map_err(TransportError::from)?;
        let rank = projection
            .fibre(from)
            .map_err(TransportError::from)?
            .binary_search(&global)
            .map_err(|_| {
                TransportError::from(crate::fibre::FibreError::OutsideFibre { state: global })
            })?;
        let (target, coordinate) = self.edge(from, to)?.apply(rank, coordinate)?;
        let global = projection
            .fibre(to)
            .map_err(TransportError::from)?
            .get(target)
            .copied()
            .ok_or(TransportError::from(
                crate::fibre::FibreError::OutsideFibre { state: global },
            ))?;
        Ok((global, coordinate))
    }

    /// Trace a global state and coordinate, including the starting pair.
    /// Only the selected coordinate is checked at each step. Thus a trace
    /// may succeed when a whole-map walk overflows on another rank or on
    /// its prefix coefficients, and conversely a walk may succeed when
    /// the actual coordinate overflows.
    ///
    /// For L steps this stores O(L+1) pairs. Each step performs finite edge
    /// and fibre lookups and a binary search for the current global ID.
    ///
    /// # Errors
    /// Checks the initial state even for an empty path, then each step in
    /// order. No partial trace is returned on failure.
    pub fn trace(
        &self,
        state: (usize, i64),
        destinations: &[usize],
    ) -> Result<Vec<(usize, i64)>, IntegerLiftError> {
        self.connection
            .projection()
            .project(state.0)
            .map_err(TransportError::from)?;
        let mut trace = vec![state];
        let mut current = state;
        for &next in destinations {
            current = self.step(current, next)?;
            trace.push(current);
        }
        Ok(trace)
    }
}
