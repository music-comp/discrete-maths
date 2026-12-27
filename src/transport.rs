//! Transport between fibres along explicitly supplied graph walks.
//!
//! Local ranks are positions in the ascending global IDs of each fibre.
//! An edge map sends source ranks to target ranks. Products apply the
//! rightmost map first. No route is chosen by the connection.
//!
//! Two routes can land on the same chord with different voicings. Here
//! three chord labels form a triangle. The chosen maps use the listed
//! voicing order as local ranks at each chord.
//! The indirect route exchanges the first two arrivals.
//!
//! ```
//! use music_comp_discrete_maths::{
//!     fibre::Projection, graph::Graph, group::Permutation, transport::Connection,
//! };
//! // C major, F major, G major. Each list is a registered voicing.
//! let c = [[48, 52, 55], [52, 55, 60], [55, 60, 64]];
//! let f = [[48, 53, 57], [53, 57, 60], [57, 60, 65]];
//! let g = [[47, 55, 62], [50, 55, 59], [55, 59, 62]];
//! let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)])?;
//! let projection = Projection::new(3, vec![0, 0, 0, 1, 1, 1, 2, 2, 2])?;
//! let id = Permutation::identity(3);
//! let swap = Permutation::new(vec![1, 0, 2])?;
//! let connection = Connection::new(&graph, &projection, [
//!     (0, 1, id.clone()), (1, 0, id.clone()),
//!     (1, 2, swap.clone()), (2, 1, swap),
//!     (0, 2, id.clone()), (2, 0, id),
//! ])?;
//! let states = connection.lift(0, &[1, 2])?;
//! assert_eq!(states, [0, 3, 7]);
//! assert_eq!(c[0], [48, 52, 55]);
//! assert_eq!(f[states[1] - 3], [48, 53, 57]);
//! assert_eq!(g[states[2] - 6], [50, 55, 59]);
//! assert_eq!(g[connection.lift(0, &[2])?[1] - 6], [47, 55, 62]);
//! // Compare the two arrivals in G's own coordinates.
//! assert_eq!(connection.compare(0, &[1, 2], &[2])?.images(), [1, 0, 2]);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::{collections::BTreeMap, error::Error, fmt};

use crate::{
    fibre::{FibreError, Projection},
    graph::Graph,
    group::{GroupError, Permutation},
};

/// Invalid connection data or a query outside its checked domain.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TransportError {
    /// Graph and projection have different base sizes.
    BaseCount { vertices: usize, bases: usize },
    /// A vertex is outside the graph.
    InvalidVertex { vertex: usize, vertices: usize },
    /// A loop is forbidden.
    Loop { vertex: usize },
    /// The ordered pair is not an edge.
    Nonedge { from: usize, to: usize },
    /// An ordered edge was supplied twice.
    Duplicate { from: usize, to: usize },
    /// A directed edge has no supplied map.
    Missing { from: usize, to: usize },
    /// Edge endpoints have different fibre sizes.
    UnequalFibres {
        from: usize,
        to: usize,
        source: usize,
        target: usize,
    },
    /// The supplied permutation has the wrong degree.
    Degree {
        from: usize,
        to: usize,
        expected: usize,
        actual: usize,
    },
    /// Opposite edge maps are not inverses.
    InconsistentInverse { from: usize, to: usize },
    /// Two walks do not meet at the required vertex.
    JoinMismatch { expected: usize, actual: usize },
    /// An invalid global state or projection operation.
    Fibre(FibreError),
    /// A permutation operation failed.
    Group(GroupError),
}

impl fmt::Display for TransportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BaseCount { vertices, bases } => {
                write!(f, "{vertices} vertices but {bases} projection bases")
            }
            Self::InvalidVertex { vertex, vertices } => {
                write!(f, "vertex {vertex} outside graph of size {vertices}")
            }
            Self::Loop { vertex } => write!(f, "loop at vertex {vertex}"),
            Self::Nonedge { from, to } => write!(f, "no edge {from} -> {to}"),
            Self::Duplicate { from, to } => write!(f, "duplicate map {from} -> {to}"),
            Self::Missing { from, to } => write!(f, "missing map {from} -> {to}"),
            Self::UnequalFibres {
                from,
                to,
                source,
                target,
            } => write!(
                f,
                "edge {from} -> {to} has fibre sizes {source} and {target}"
            ),
            Self::Degree {
                from,
                to,
                expected,
                actual,
            } => write!(
                f,
                "edge {from} -> {to} needs degree {expected}, got {actual}"
            ),
            Self::InconsistentInverse { from, to } => {
                write!(f, "maps on {from} and {to} are not inverses")
            }
            Self::JoinMismatch { expected, actual } => {
                write!(f, "expected endpoint {expected}, got {actual}")
            }
            Self::Fibre(e) => e.fmt(f),
            Self::Group(e) => e.fmt(f),
        }
    }
}

impl Error for TransportError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Fibre(e) => Some(e),
            Self::Group(e) => Some(e),
            _ => None,
        }
    }
}

impl From<FibreError> for TransportError {
    fn from(error: FibreError) -> Self {
        Self::Fibre(error)
    }
}

impl From<GroupError> for TransportError {
    fn from(error: GroupError) -> Self {
        Self::Group(error)
    }
}

/// A checked family of mutually inverse maps on directed graph edges.
///
/// Each map is a bijection of the local ranks at its endpoints. Fibre sizes
/// may vary across components, and both endpoints of an edge may be empty.
/// The graph and projection are borrowed without copying their storage.
#[derive(Debug)]
pub struct Connection<'a> {
    graph: &'a Graph,
    projection: &'a Projection,
    maps: BTreeMap<(usize, usize), Permutation>,
}

impl<'a> Connection<'a> {
    /// Validate and own the edge labels.
    ///
    /// Checks base count first. In input order it checks both vertices, loop,
    /// adjacency, duplicate, fibre sizes and degree. It then checks coverage
    /// in graph arc order, followed by inverse consistency in that order.
    /// Permutation construction already excludes repeated or invalid images.
    ///
    /// With V vertices, A arcs, M supplied maps, k occupied fibres and S
    /// the sum of supplied permutation degrees, validation takes
    /// O(V + (A + M) log(A + M + 1) + S) plus O(M log(k + 1))
    /// fibre lookup work and the binary searches of CSR neighbour slices.
    /// The stored maps use O(A + S) space for a successful construction.
    ///
    /// # Errors
    /// Returns the first failed check in the order described above.
    pub fn new(
        graph: &'a Graph,
        projection: &'a Projection,
        maps: impl IntoIterator<Item = (usize, usize, Permutation)>,
    ) -> Result<Self, TransportError> {
        if graph.vertex_count() != projection.base_count() {
            return Err(TransportError::BaseCount {
                vertices: graph.vertex_count(),
                bases: projection.base_count(),
            });
        }
        let mut labels = BTreeMap::new();
        for (from, to, map) in maps {
            Self::vertex(graph, from)?;
            Self::vertex(graph, to)?;
            if from == to {
                return Err(TransportError::Loop { vertex: from });
            }
            if graph
                .neighbors(from)
                .is_none_or(|n| n.binary_search(&to).is_err())
            {
                return Err(TransportError::Nonedge { from, to });
            }
            if labels.contains_key(&(from, to)) {
                return Err(TransportError::Duplicate { from, to });
            }
            let source = projection.fibre(from)?.len();
            let target = projection.fibre(to)?.len();
            if source != target {
                return Err(TransportError::UnequalFibres {
                    from,
                    to,
                    source,
                    target,
                });
            }
            if map.degree() != source {
                return Err(TransportError::Degree {
                    from,
                    to,
                    expected: source,
                    actual: map.degree(),
                });
            }
            labels.insert((from, to), map);
        }
        for (from, to) in graph.arcs() {
            if !labels.contains_key(&(from, to)) {
                return Err(TransportError::Missing { from, to });
            }
        }
        for (from, to) in graph.edges() {
            let forward = &labels[&(from, to)];
            let backward = &labels[&(to, from)];
            if forward.inverse() != *backward {
                return Err(TransportError::InconsistentInverse { from, to });
            }
        }
        Ok(Self {
            graph,
            projection,
            maps: labels,
        })
    }

    fn vertex(graph: &Graph, vertex: usize) -> Result<(), TransportError> {
        if vertex < graph.vertex_count() {
            Ok(())
        } else {
            Err(TransportError::InvalidVertex {
                vertex,
                vertices: graph.vertex_count(),
            })
        }
    }

    /// The original graph.
    pub fn graph(&self) -> &'a Graph {
        self.graph
    }

    /// The original projection.
    pub fn projection(&self) -> &'a Projection {
        self.projection
    }

    /// Borrow the map from `from` to `to`. Lookup takes O(log(A + 1)) time.
    ///
    /// # Errors
    /// Checks vertices in order, then rejects loops and nonedges.
    pub fn edge(&self, from: usize, to: usize) -> Result<&Permutation, TransportError> {
        Self::vertex(self.graph, from)?;
        Self::vertex(self.graph, to)?;
        if from == to {
            return Err(TransportError::Loop { vertex: from });
        }
        self.maps
            .get(&(from, to))
            .ok_or(TransportError::Nonedge { from, to })
    }

    fn based_walk(
        &self,
        start: usize,
        destinations: &[usize],
    ) -> Result<(usize, Permutation), TransportError> {
        Self::vertex(self.graph, start)?;
        let mut result = Permutation::identity(self.projection.fibre(start)?.len());
        let mut current = start;
        for &next in destinations {
            result = self.edge(current, next)?.compose(&result)?;
            current = next;
        }
        Ok((current, result))
    }

    /// Compose the edges in order. Destinations exclude the initial vertex.
    /// An empty walk gives the identity on the starting fibre. For length L
    /// and fibre size d, composition costs O(d + L(d + log(A + 1)))
    /// plus O(log(k + 1)) for the initial fibre lookup, with O(d)
    /// temporary space. A is the number of arcs and k the occupied fibres.
    ///
    /// # Errors
    /// Checks the start and then each directed step in order.
    pub fn walk(
        &self,
        start: usize,
        destinations: &[usize],
    ) -> Result<Permutation, TransportError> {
        Ok(self.based_walk(start, destinations)?.1)
    }

    /// Compose the second walk after the first, checking their shared vertex.
    ///
    /// # Errors
    /// Validates the first walk, then the second, then the join.
    pub fn join(
        &self,
        start: usize,
        first: &[usize],
        second_start: usize,
        second: &[usize],
    ) -> Result<Permutation, TransportError> {
        let (end, a) = self.based_walk(start, first)?;
        let (_, b) = self.based_walk(second_start, second)?;
        if end != second_start {
            return Err(TransportError::JoinMismatch {
                expected: end,
                actual: second_start,
            });
        }
        Ok(b.compose(&a)?)
    }

    /// Lift a global state along a walk, including its starting ID.
    /// The result is returned only after every step succeeds.
    /// For L steps, A arcs and k occupied fibres, lookup and lifting take
    /// O((L + 1) log(k + 1) + L log(A + 1) + log(d + 1)) time, where d
    /// is the starting fibre size. The returned list uses O(L + 1) space.
    ///
    /// # Errors
    /// Checks the state first and then each step in order.
    pub fn lift(
        &self,
        global_state: usize,
        destinations: &[usize],
    ) -> Result<Vec<usize>, TransportError> {
        let mut current = self.projection.project(global_state)?;
        // Projection fibres are sorted and contain every state projecting here.
        let mut rank = self
            .projection
            .fibre(current)?
            .binary_search(&global_state)
            .map_err(|_| FibreError::OutsideFibre {
                state: global_state,
            })?;
        let mut states = vec![global_state];
        for &next in destinations {
            rank = self
                .edge(current, next)?
                .apply(rank)
                .ok_or(FibreError::OutsideFibre {
                    state: global_state,
                })?;
            let state = self.projection.fibre(next)?.get(rank).copied().ok_or(
                FibreError::OutsideFibre {
                    state: global_state,
                },
            )?;
            states.push(state);
            current = next;
        }
        Ok(states)
    }

    /// Compare arrivals at the common target. Returns the first walk after
    /// the inverse of the second, acting on target ranks.
    ///
    /// # Errors
    /// Validates both walks in order, then checks their endpoints.
    pub fn compare(
        &self,
        start: usize,
        first: &[usize],
        second: &[usize],
    ) -> Result<Permutation, TransportError> {
        let (end, a) = self.based_walk(start, first)?;
        let (other, b) = self.based_walk(start, second)?;
        if end != other {
            return Err(TransportError::JoinMismatch {
                expected: end,
                actual: other,
            });
        }
        Ok(a.compose(&b.inverse())?)
    }
}
