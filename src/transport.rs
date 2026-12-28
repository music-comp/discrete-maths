//! Transport and shortest searches between fibres of a graph.
//!
//! Local ranks are positions in the ascending global IDs of each fibre.
//! An edge map sends source ranks to target ranks. Products apply the
//! rightmost map first. Walks can be supplied explicitly or found by bounded shortest search.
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
    graph::{CycleBasis, CycleError, Graph},
    group::{GroupError, Permutation, PermutationGroup},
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
    /// The number of local frames differs from the graph vertex count.
    FrameCount { expected: usize, actual: usize },
    /// A local frame has the wrong fibre degree.
    FrameDegree {
        vertex: usize,
        expected: usize,
        actual: usize,
    },
    /// The cycle basis borrows a different graph object.
    GraphMismatch,
    /// A valid walk does not return to its starting vertex.
    OpenWalk { start: usize, end: usize },
    /// The requested vertex is not a root of this basis.
    NotRoot { vertex: usize },
    /// A cycle-basis operation failed.
    Cycle(CycleError),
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
            Self::FrameCount { expected, actual } => {
                write!(f, "expected {expected} frames, got {actual}")
            }
            Self::FrameDegree {
                vertex,
                expected,
                actual,
            } => write!(f, "frame at {vertex} needs degree {expected}, got {actual}"),
            Self::GraphMismatch => f.write_str("cycle basis belongs to a different graph"),
            Self::OpenWalk { start, end } => write!(f, "walk from {start} ends at {end}"),
            Self::NotRoot { vertex } => write!(f, "vertex {vertex} is not a basis root"),
            Self::Cycle(e) => e.fmt(f),
            Self::Fibre(e) => e.fmt(f),
            Self::Group(e) => e.fmt(f),
        }
    }
}

impl Error for TransportError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Cycle(e) => Some(e),
            Self::Fibre(e) => Some(e),
            Self::Group(e) => Some(e),
            _ => None,
        }
    }
}

impl From<CycleError> for TransportError {
    fn from(error: CycleError) -> Self {
        Self::Cycle(error)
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

impl Connection<'_> {
    fn check_basis(&self, basis: &CycleBasis<'_>) -> Result<(), TransportError> {
        if std::ptr::eq(self.graph, basis.graph()) {
            Ok(())
        } else {
            Err(TransportError::GraphMismatch)
        }
    }

    /// Relabel each fibre from old ranks to new ranks using its supplied frame.
    /// An edge becomes `g_y P_xy g_x^-1`. The result borrows the same graph
    /// and projection. The input connection and frames remain unchanged.
    /// Frame validation takes O(V log(k + 1)) time for k occupied fibres,
    /// followed by permutation work on each arc and the usual `Connection::new`
    /// validation. Storage includes the new maps and inverse frames.
    ///
    /// ```
    /// use music_comp_discrete_maths::{fibre::Projection, graph::{CycleBasis, Graph},
    ///     group::Permutation, transport::Connection};
    /// let graph = Graph::new(3, &[(0, 1), (0, 2), (1, 2)])?;
    /// let projection = Projection::new(3, vec![0, 0, 1, 1, 2, 2])?;
    /// let id = Permutation::identity(2);
    /// let swap = Permutation::new(vec![1, 0])?;
    /// let connection = Connection::new(&graph, &projection, [
    ///     (0, 1, id.clone()), (1, 0, id.clone()),
    ///     (0, 2, id.clone()), (2, 0, id.clone()),
    ///     (1, 2, swap.clone()), (2, 1, swap),
    /// ])?;
    /// let basis = CycleBasis::new(&graph, None)?;
    /// let frames = connection.tree_frames(&basis)?;
    /// let flat = connection.reframe(&frames)?;
    /// let walk = basis.walk(0)?;
    /// assert_eq!(flat.loop_map(walk[0], &walk[1..])?.images(), [1, 0]);
    /// assert_eq!(flat.holonomy(&basis, 0, 2)?.order(), 2);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    /// Checks frame count first, then degrees in vertex order. Propagates
    /// permutation and connection validation errors.
    pub fn reframe(&self, frames: &[Permutation]) -> Result<Self, TransportError> {
        let vertices = self.graph.vertex_count();
        if frames.len() != vertices {
            return Err(TransportError::FrameCount {
                expected: vertices,
                actual: frames.len(),
            });
        }
        for (vertex, frame) in frames.iter().enumerate() {
            let expected = self.projection.fibre(vertex)?.len();
            if frame.degree() != expected {
                return Err(TransportError::FrameDegree {
                    vertex,
                    expected,
                    actual: frame.degree(),
                });
            }
        }
        let inverses: Vec<_> = frames.iter().map(Permutation::inverse).collect();
        let mut maps = Vec::with_capacity(self.maps.len());
        for (&(x, y), map) in &self.maps {
            maps.push((x, y, frames[y].compose(map)?.compose(&inverses[x])?));
        }
        Connection::new(self.graph, self.projection, maps)
    }

    /// Choose frames that make every forest edge the identity in both directions.
    /// Each root retains its original ranks. Frames are returned in vertex order.
    /// One forest pass costs O(V + sum of fibre degrees + F(d + log(A + 1)))
    /// for F forest edges, maximum degree d and A arcs, plus O(V log(k + 1))
    /// fibre lookup for k occupied fibres. The output stores all local frames.
    ///
    /// # Errors
    /// Requires a basis borrowing the exact same graph object. Propagates
    /// permutation and fibre errors.
    pub fn tree_frames(&self, basis: &CycleBasis<'_>) -> Result<Vec<Permutation>, TransportError> {
        self.check_basis(basis)?;
        let mut frames: Vec<_> = (0..self.graph.vertex_count())
            .map(|v| {
                self.projection
                    .fibre(v)
                    .map(|f| Permutation::identity(f.len()))
            })
            .collect::<Result<_, _>>()?;
        for &(x, y) in basis.forest() {
            frames[y] = frames[x].compose(&self.edge(x, y)?.inverse())?;
        }
        Ok(frames)
    }

    /// Compose a closed walk on its starting fibre. Destinations exclude the
    /// start, and an empty walk is the identity. Complexity matches `walk`.
    ///
    /// # Errors
    /// Validates the full walk in step order before checking that it closes.
    pub fn loop_map(
        &self,
        start: usize,
        destinations: &[usize],
    ) -> Result<Permutation, TransportError> {
        let (end, map) = self.based_walk(start, destinations)?;
        if end != start {
            return Err(TransportError::OpenWalk { start, end });
        }
        Ok(map)
    }

    /// Generate the complete subgroup of loop maps at a forest root.
    /// Only that component's fundamental walks are used, in chord order.
    /// The limit counts distinct elements including identity. Walk work is
    /// proportional to the sum of their lengths times permutation degree and
    /// arc lookup cost, plus the scan of chords. Closure uses the time and space
    /// bounds of `PermutationGroup::new`; the limit does not bound attempted products.
    ///
    /// # Errors
    /// Checks graph identity, vertex validity and root membership in order.
    /// Propagates walk and group errors, including an exhausted limit.
    pub fn holonomy(
        &self,
        basis: &CycleBasis<'_>,
        root: usize,
        limit: usize,
    ) -> Result<PermutationGroup, TransportError> {
        self.check_basis(basis)?;
        Self::vertex(self.graph, root)?;
        if !basis.roots().contains(&root) {
            return Err(TransportError::NotRoot { vertex: root });
        }
        let mut generators = Vec::new();
        for (index, &(a, _)) in basis.chords().iter().enumerate() {
            if basis.root(a)? == root {
                let walk = basis.walk(index)?;
                generators.push(self.loop_map(walk[0], &walk[1..])?);
            }
        }
        Ok(PermutationGroup::new(
            self.projection.fibre(root)?.len(),
            &generators,
            limit,
        )?)
    }
}

mod search;
pub use search::SearchError;

mod integer;
pub use integer::{
    EdgeOffsets, IntegerConnection, IntegerLiftError, IntegerMap, ReframedIntegerConnection,
};
