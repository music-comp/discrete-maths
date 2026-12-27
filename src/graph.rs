//! Indexed, undirected simple graphs and their unweighted shortest paths.
//!
//! Vertex identities are the positions in `0..vertex_count`. Neighbours and
//! edges are exposed in ascending index order. Shortest paths follow the
//! predecessor order of a breadth-first traversal of those neighbours.

use petgraph::{
    Undirected,
    algo::{all_simple_paths, astar, connected_components, dijkstra, has_path_connecting},
    csr::Csr,
    graph::{DiGraph, NodeIndex},
    visit::{Bfs, NodeFiltered},
};
use std::{
    collections::{BTreeMap, hash_map::RandomState},
    error::Error,
    fmt,
};

/// An invalid vertex, a forbidden loop, or an unrepresentable path count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphError {
    /// A vertex is outside the graph's index range.
    VertexOutOfRange {
        /// The supplied index.
        vertex: usize,
        /// The number of vertices.
        vertex_count: usize,
    },
    /// A simple graph cannot contain a self-loop.
    SelfLoop {
        /// The repeated endpoint.
        vertex: usize,
    },
    /// A shortest-path count does not fit in `u64`.
    PathCountOverflow {
        /// The traversal source.
        source: usize,
        /// The first vertex whose count overflowed in breadth-first order.
        vertex: usize,
    },
}

impl fmt::Display for GraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::VertexOutOfRange {
                vertex,
                vertex_count,
            } => write!(f, "vertex {vertex} outside graph of size {vertex_count}"),
            Self::SelfLoop { vertex } => write!(f, "self-loop at vertex {vertex}"),
            Self::PathCountOverflow { source, vertex } => write!(
                f,
                "shortest-path count from {source} to {vertex} exceeds u64"
            ),
        }
    }
}

impl Error for GraphError {}

/// Distances and shortest-path counts indexed by vertex.
/// Unreachable vertices have distance `None` and count zero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DistanceCounts {
    /// The shortest distance from the source, when reachable.
    pub distances: Vec<Option<usize>>,
    /// The number of shortest paths, including the empty source-to-source path.
    pub counts: Vec<u64>,
}

/// An immutable indexed undirected simple graph.
#[derive(Debug, Clone)]
pub struct Graph {
    csr: Csr<(), (), Undirected, usize>,
}

/// A compact induced graph with a reversible mapping to its parent indices.
#[derive(Debug, Clone)]
pub struct InducedGraph {
    graph: Graph,
    parent_vertices: Vec<usize>,
}

impl InducedGraph {
    /// Parent indices in ascending order, indexed by local vertex.
    pub fn parent_vertices(&self) -> &[usize] {
        &self.parent_vertices
    }

    /// Local index of a selected parent vertex, or `None` when absent.
    pub fn local_index(&self, parent: usize) -> Option<usize> {
        self.parent_vertices.binary_search(&parent).ok()
    }

    /// The compact graph, including selected isolates.
    pub fn graph(&self) -> &Graph {
        &self.graph
    }
}

impl Graph {
    /// Build a graph with all `vertex_count` positions, including isolates.
    /// Duplicate edges in either orientation are ignored.
    ///
    /// # Errors
    /// Returns the first out-of-range endpoint or self-loop, checking each
    /// edge's first endpoint, second endpoint, then loop status in input order.
    pub fn new(vertex_count: usize, edges: &[(usize, usize)]) -> Result<Self, GraphError> {
        let mut graph = Self {
            csr: Csr::with_nodes(vertex_count),
        };
        for &(a, b) in edges {
            graph.validate(a)?;
            graph.validate(b)?;
            if a == b {
                return Err(GraphError::SelfLoop { vertex: a });
            }
            graph.csr.add_edge(a, b, ());
        }
        Ok(graph)
    }

    /// Build a graph by testing each pair `i < j` once, in lexicographic order.
    pub fn from_predicate(
        vertex_count: usize,
        mut adjacent: impl FnMut(usize, usize) -> bool,
    ) -> Self {
        let mut csr = Csr::with_nodes(vertex_count);
        for i in 0..vertex_count {
            for j in (i + 1)..vertex_count {
                if adjacent(i, j) {
                    csr.add_edge(i, j, ());
                }
            }
        }
        Self { csr }
    }

    /// Restrict the graph to the supplied vertices, retaining all edges between them.
    ///
    /// Repeated vertices are ignored. Local indices follow ascending parent order.
    ///
    /// # Errors
    /// Returns the first invalid vertex in input order.
    pub fn induced_subgraph(&self, vertices: &[usize]) -> Result<InducedGraph, GraphError> {
        for &vertex in vertices {
            self.validate(vertex)?;
        }
        let mut parent_vertices = vertices.to_vec();
        parent_vertices.sort_unstable();
        parent_vertices.dedup();
        let mut csr = Csr::with_nodes(parent_vertices.len());
        for (local, &parent) in parent_vertices.iter().enumerate() {
            for &neighbour in self.csr.neighbors_slice(parent) {
                if let Ok(other) = parent_vertices.binary_search(&neighbour)
                    && local < other
                {
                    csr.add_edge(local, other, ());
                }
            }
        }
        Ok(InducedGraph {
            graph: Graph { csr },
            parent_vertices,
        })
    }

    /// Individually unavoidable internal vertices, in ascending order.
    ///
    /// Returns `None` for disconnected endpoints and an empty list for identical
    /// endpoints or when no single internal vertex separates them. Longer
    /// bypasses count. A single petgraph witness path limits the candidates,
    /// since every separator must lie on that path. Each candidate is tested
    /// by filtered reachability. This uses at most path-length reachability
    /// searches, each O(V + E), in addition to the witness search.
    ///
    /// # Errors
    /// Returns an error for an invalid source or target, in that order.
    pub fn separators_between(
        &self,
        source: usize,
        target: usize,
    ) -> Result<Option<Vec<usize>>, GraphError> {
        self.validate(source)?;
        self.validate(target)?;
        if source == target {
            return Ok(Some(Vec::new()));
        }
        let Some((_, path)) = astar(&self.csr, source, |v| v == target, |_| 1usize, |_| 0usize)
        else {
            return Ok(None);
        };
        let mut separators = Vec::new();
        for vertex in path {
            if vertex == source || vertex == target {
                continue;
            }
            let filtered = NodeFiltered::from_fn(&self.csr, |v: usize| v != vertex);
            if !has_path_connecting(&filtered, source, target, None) {
                separators.push(vertex);
            }
        }
        separators.sort_unstable();
        Ok(Some(separators))
    }

    /// Number of vertices, including isolates.
    pub fn vertex_count(&self) -> usize {
        self.csr.node_count()
    }

    /// Number of distinct undirected edges.
    pub fn edge_count(&self) -> usize {
        self.csr.edge_count()
    }

    /// Degree of a vertex, or `None` for an invalid index.
    pub fn degree(&self, vertex: usize) -> Option<usize> {
        (vertex < self.vertex_count()).then(|| self.csr.out_degree(vertex))
    }

    /// Count vertices by degree, including isolates.
    pub fn degree_distribution(&self) -> BTreeMap<usize, usize> {
        let mut result = BTreeMap::new();
        for i in 0..self.vertex_count() {
            *result.entry(self.csr.out_degree(i)).or_insert(0) += 1;
        }
        result
    }

    /// Borrow the ascending neighbours of a vertex, or return `None` for an invalid index.
    pub fn neighbors(&self, vertex: usize) -> Option<&[usize]> {
        (vertex < self.vertex_count()).then(|| self.csr.neighbors_slice(vertex))
    }

    /// Return the ascending common neighbours of two vertices.
    ///
    /// Returns `None` if either index is invalid. Equal vertices return their
    /// own neighbours. Intersects the borrowed CSR slices in O(deg(a)+deg(b))
    /// time, allocating only the result.
    pub fn common_neighbors(&self, a: usize, b: usize) -> Option<Vec<usize>> {
        let (mut left, mut right) = (self.neighbors(a)?, self.neighbors(b)?);
        let mut common = Vec::new();
        while let (Some(&x), Some(&y)) = (left.first(), right.first()) {
            match x.cmp(&y) {
                std::cmp::Ordering::Less => left = &left[1..],
                std::cmp::Ordering::Greater => right = &right[1..],
                std::cmp::Ordering::Equal => {
                    common.push(x);
                    left = &left[1..];
                    right = &right[1..];
                }
            }
        }
        Some(common)
    }

    /// Iterate unique edges `(i, j)`, with `i < j`, in lexicographic order.
    pub fn edges(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.arcs().filter(|(i, j)| i < j)
    }

    /// Iterate both orientations of each edge in lexicographic order.
    pub fn arcs(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        (0..self.vertex_count())
            .flat_map(|i| self.csr.neighbors_slice(i).iter().map(move |&j| (i, j)))
    }

    /// Iterate two-step walks from `source`, ordered by middle then final vertex.
    /// Returns `None` for an invalid source. Walks may return to the source.
    pub fn two_step_walks(&self, source: usize) -> Option<impl Iterator<Item = [usize; 3]> + '_> {
        self.neighbors(source).map(|neighbors| {
            neighbors.iter().flat_map(move |&middle| {
                self.csr
                    .neighbors_slice(middle)
                    .iter()
                    .map(move |&end| [source, middle, end])
            })
        })
    }

    fn validate(&self, vertex: usize) -> Result<(), GraphError> {
        let vertex_count = self.vertex_count();
        if vertex < vertex_count {
            Ok(())
        } else {
            Err(GraphError::VertexOutOfRange {
                vertex,
                vertex_count,
            })
        }
    }

    /// Whether all vertices are connected. The empty graph is connected.
    pub fn is_connected(&self) -> bool {
        self.vertex_count() == 0 || connected_components(&self.csr) == 1
    }

    /// Shortest unweighted distances from a vertex.
    ///
    /// # Errors
    /// Returns an error if the source is out of range.
    pub fn distances_from(&self, source: usize) -> Result<Vec<Option<usize>>, GraphError> {
        self.validate(source)?;
        Ok(self.labels(source))
    }

    fn labels(&self, source: usize) -> Vec<Option<usize>> {
        let labels = dijkstra(&self.csr, source, None, |_| 1usize);
        (0..self.vertex_count())
            .map(|v| labels.get(&v).copied())
            .collect()
    }

    /// Shortest distance, or `None` when the vertices are disconnected.
    ///
    /// # Errors
    /// Returns an error for an invalid source or target, in that order.
    pub fn distance(&self, source: usize, target: usize) -> Result<Option<usize>, GraphError> {
        self.validate(source)?;
        self.validate(target)?;
        Ok(dijkstra(&self.csr, source, Some(target), |_| 1usize)
            .get(&target)
            .copied())
    }

    /// Maximum finite distance from a vertex. An isolate has eccentricity zero.
    ///
    /// # Errors
    /// Returns an error if the source is out of range.
    pub fn eccentricity(&self, source: usize) -> Result<usize, GraphError> {
        Ok(self
            .distances_from(source)?
            .into_iter()
            .flatten()
            .max()
            .unwrap_or(0))
    }

    /// Maximum finite eccentricity, or zero for an empty graph.
    pub fn diameter(&self) -> usize {
        (0..self.vertex_count())
            .map(|v| self.eccentricity(v).expect("vertex in range"))
            .max()
            .unwrap_or(0)
    }

    /// Vertices of minimum finite eccentricity, in ascending order.
    pub fn center(&self) -> Vec<usize> {
        let eccentricities: Vec<_> = (0..self.vertex_count())
            .map(|v| self.eccentricity(v).expect("vertex in range"))
            .collect();
        let minimum = eccentricities.iter().copied().min();
        eccentricities
            .iter()
            .enumerate()
            .filter_map(|(v, &e)| (Some(e) == minimum).then_some(v))
            .collect()
    }

    // Build the reverse shortest-path DAG in BFS predecessor-event order.
    // DiGraph visits outgoing edges in reverse insertion order.
    fn dag(&self, source: usize, labels: &[Option<usize>]) -> (Vec<usize>, DiGraph<(), (), usize>) {
        let mut bfs = Bfs::new(&self.csr, source);
        let mut order = Vec::new();
        let mut events = Vec::new();
        while let Some(v) = bfs.next(&self.csr) {
            order.push(v);
            for &w in self.csr.neighbors_slice(v) {
                if labels[w] == labels[v].map(|d| d + 1) {
                    events.push((w, v));
                }
            }
        }
        let mut dag = DiGraph::with_capacity(self.vertex_count(), events.len());
        for _ in 0..self.vertex_count() {
            dag.add_node(());
        }
        for (child, parent) in events.into_iter().rev() {
            dag.add_edge(NodeIndex::new(child), NodeIndex::new(parent), ());
        }
        (order, dag)
    }

    /// All shortest paths in breadth-first predecessor order.
    /// Disconnected vertices have no paths. A vertex has one path to itself.
    ///
    /// # Errors
    /// Returns an error for an invalid source or target, in that order.
    pub fn shortest_paths(
        &self,
        source: usize,
        target: usize,
    ) -> Result<Vec<Vec<usize>>, GraphError> {
        self.validate(source)?;
        self.validate(target)?;
        if source == target {
            return Ok(vec![vec![source]]);
        }
        let labels = self.labels(source);
        let (order, dag) = self.dag(source, &labels);
        if !order.contains(&target) {
            return Ok(Vec::new());
        }
        Ok(all_simple_paths::<Vec<_>, _, RandomState>(
            &dag,
            NodeIndex::new(target),
            NodeIndex::new(source),
            0,
            None,
        )
        .map(|path| path.into_iter().rev().map(NodeIndex::index).collect())
        .collect())
    }

    fn counts(
        source: usize,
        order: &[usize],
        dag: &DiGraph<(), (), usize>,
    ) -> Result<Vec<u64>, GraphError> {
        let mut counts = vec![0u64; dag.node_count()];
        counts[source] = 1;
        for &v in order.iter().skip(1) {
            for parent in dag.neighbors(NodeIndex::new(v)) {
                counts[v] = counts[v]
                    .checked_add(counts[parent.index()])
                    .ok_or(GraphError::PathCountOverflow { source, vertex: v })?;
            }
        }
        Ok(counts)
    }

    /// Distances and exact shortest-path counts from one source.
    ///
    /// # Errors
    /// Returns an error for an invalid source or a count exceeding `u64::MAX`.
    pub fn distances_and_counts_from(&self, source: usize) -> Result<DistanceCounts, GraphError> {
        let distances = self.distances_from(source)?;
        let (order, dag) = self.dag(source, &distances);
        let counts = Self::counts(source, &order, &dag)?;
        Ok(DistanceCounts { distances, counts })
    }

    /// Vertices strictly between the endpoints on at least one shortest path.
    /// Results are in ascending index order, and disconnected pairs yield none.
    ///
    /// # Errors
    /// Returns an error for an invalid source or target, in that order.
    pub fn passing_points(&self, source: usize, target: usize) -> Result<Vec<usize>, GraphError> {
        self.validate(source)?;
        self.validate(target)?;
        if source == target {
            return Ok(Vec::new());
        }
        let a = self.distances_from(source)?;
        let Some(total) = a[target] else {
            return Ok(Vec::new());
        };
        let b = self.distances_from(target)?;
        Ok((0..self.vertex_count())
            .filter(|&v| {
                if v == source || v == target {
                    return false;
                }
                matches!((a[v], b[v]), (Some(x), Some(y)) if x <= total && y == total - x)
            })
            .collect())
    }

    /// Endpoint-excluding, normalized undirected betweenness for each vertex.
    /// The denominator uses the entire graph's vertex count, even if disconnected.
    /// Graphs with fewer than three vertices have all-zero scores.
    ///
    /// # Errors
    /// Returns an error if a shortest-path count exceeds `u64::MAX`.
    pub fn betweenness_centrality(&self) -> Result<Vec<f64>, GraphError> {
        let n = self.vertex_count();
        let mut scores = vec![0.0; n];
        if n < 3 {
            return Ok(scores);
        }
        for source in 0..n {
            let labels = self.labels(source);
            let (order, dag) = self.dag(source, &labels);
            let counts = Self::counts(source, &order, &dag)?;
            let mut delta = vec![0.0; n];
            for &w in order.iter().rev() {
                for v in dag.neighbors(NodeIndex::new(w)).map(NodeIndex::index) {
                    delta[v] += (counts[v] as f64 / counts[w] as f64) * (1.0 + delta[w]);
                }
                if w != source {
                    scores[w] += delta[w];
                }
            }
        }
        let norm = (n - 1) as f64 * (n - 2) as f64;
        for value in &mut scores {
            *value /= norm;
        }
        Ok(scores)
    }
}

mod cycles;
pub use cycles::{CycleBasis, CycleError};
