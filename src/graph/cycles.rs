//! Integral cycles on an undirected graph, with a common base per component.

use super::Graph;
use petgraph::visit::{Bfs, VisitMap};
use std::{error::Error, fmt};

/// An invalid cycle query or an unrepresentable signed result.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CycleError {
    /// A vertex is outside the graph.
    InvalidVertex { vertex: usize, vertices: usize },
    /// A fundamental cycle index is outside the basis.
    InvalidCycle { index: usize, cycles: usize },
    /// A walk contains a step from a vertex to itself.
    Loop { vertex: usize },
    /// A walk uses an absent edge.
    Nonedge { from: usize, to: usize },
    /// A walk ends at a different vertex.
    OpenWalk { start: usize, end: usize },
    /// An edge or coordinate vector has the wrong length.
    Length { expected: usize, actual: usize },
    /// An edge vector has nonzero boundary at a vertex.
    NonzeroBoundary { vertex: usize, value: i128 },
    /// A result cannot be represented as an i64.
    Overflow,
}

impl fmt::Display for CycleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidVertex { vertex, vertices } => {
                write!(f, "vertex {vertex} outside graph of size {vertices}")
            }
            Self::InvalidCycle { index, cycles } => {
                write!(f, "cycle {index} outside basis of size {cycles}")
            }
            Self::Loop { vertex } => write!(f, "loop at vertex {vertex}"),
            Self::Nonedge { from, to } => write!(f, "no edge {from} -> {to}"),
            Self::OpenWalk { start, end } => write!(f, "walk from {start} ends at {end}"),
            Self::Length { expected, actual } => {
                write!(f, "expected length {expected}, got {actual}")
            }
            Self::NonzeroBoundary { vertex, value } => write!(f, "boundary at {vertex} is {value}"),
            Self::Overflow => write!(f, "cycle result exceeds i64"),
        }
    }
}

impl Error for CycleError {}

/// A breadth-first spanning forest and its oriented fundamental cycles.
///
/// A graph-theory chord is an edge outside the spanning forest.
/// Edges point from the smaller vertex to the larger. Each generator follows
/// the tree from its root to the smaller chord endpoint, crosses the chord,
/// and returns to the root. Shared stems remain in the ordered walk.
/// Construction takes O(V + E) time and O(V + E) space. No cycle matrix is stored.
///
/// ```
/// use music_comp_discrete_maths::graph::{CycleBasis, Graph};
/// let graph = Graph::new(3, &[(0, 1), (1, 2), (0, 2)])?;
/// let basis = CycleBasis::new(&graph, None)?;
/// assert_eq!(basis.chords(), &[(1, 2)]);
/// let walk = basis.walk(0)?;
/// assert_eq!(walk, [0, 1, 2, 0]);
/// let counts = basis.counts(walk[0], &walk[1..])?;
/// assert_eq!(counts, [1, -1, 1]);
/// assert_eq!(basis.coordinates(&counts)?, [1]);
/// assert_eq!(basis.reconstruct(&[1])?, counts);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct CycleBasis<'a> {
    graph: &'a Graph,
    roots: Vec<usize>,
    component_roots: Vec<usize>,
    parents: Vec<Option<usize>>,
    forest: Vec<(usize, usize)>,
    chords: Vec<(usize, usize)>,
}

impl<'a> CycleBasis<'a> {
    /// Visit the preferred root first, then the least unseen vertex of each component.
    ///
    /// # Errors
    /// Returns an error if the preferred root is outside the graph.
    pub fn new(graph: &'a Graph, preferred_root: Option<usize>) -> Result<Self, CycleError> {
        let n = graph.vertex_count();
        if let Some(vertex) = preferred_root
            && vertex >= n
        {
            return Err(CycleError::InvalidVertex {
                vertex,
                vertices: n,
            });
        }
        let mut roots = Vec::new();
        let mut component_roots = vec![0; n];
        let mut parents = vec![None; n];
        let mut forest = Vec::new();
        let mut bfs = Bfs {
            stack: Default::default(),
            discovered: petgraph::visit::Visitable::visit_map(&graph.csr),
        };
        // Infer the visit map from the CSR once, and retain it across restarts.
        for root in preferred_root.into_iter().chain(0..n) {
            if !bfs.discovered.visit(root) {
                continue;
            }
            roots.push(root);
            bfs.stack.push_back(root);
            component_roots[root] = root;
            while let Some(&vertex) = bfs.stack.front() {
                // Bfs::next discovers these neighbours in CSR order.
                for &next in graph.csr.neighbors_slice(vertex) {
                    if !bfs.discovered.is_visited(&next) {
                        parents[next] = Some(vertex);
                        component_roots[next] = root;
                        forest.push((vertex, next));
                    }
                }
                bfs.next(&graph.csr);
            }
        }
        let chords = graph
            .edges()
            .filter(|&(a, b)| parents[a] != Some(b) && parents[b] != Some(a))
            .collect();
        Ok(Self {
            graph,
            roots,
            component_roots,
            parents,
            forest,
            chords,
        })
    }

    /// The graph borrowed by this basis.
    pub fn graph(&self) -> &'a Graph {
        self.graph
    }

    /// Component roots in traversal order, including isolates.
    pub fn roots(&self) -> &[usize] {
        &self.roots
    }

    /// Root of the component containing a vertex.
    ///
    /// # Errors
    /// Returns an error for an invalid vertex.
    pub fn root(&self, vertex: usize) -> Result<usize, CycleError> {
        self.component_roots
            .get(vertex)
            .copied()
            .ok_or(CycleError::InvalidVertex {
                vertex,
                vertices: self.graph.vertex_count(),
            })
    }

    /// Parent-to-child edges in discovery order, with parents before children.
    pub fn forest(&self) -> &[(usize, usize)] {
        &self.forest
    }

    /// Non-tree edges in graph edge order.
    pub fn chords(&self) -> &[(usize, usize)] {
        &self.chords
    }

    fn stem(&self, mut vertex: usize) -> Vec<usize> {
        let mut path = vec![vertex];
        while let Some(parent) = self.parents[vertex] {
            path.push(parent);
            vertex = parent;
        }
        path
    }

    /// Root-based walk for a chord, including both copies of the root.
    /// Takes time and space proportional to the walk length.
    ///
    /// # Errors
    /// Returns an error for an invalid cycle index.
    pub fn walk(&self, index: usize) -> Result<Vec<usize>, CycleError> {
        let &(a, b) = self.chords.get(index).ok_or(CycleError::InvalidCycle {
            index,
            cycles: self.chords.len(),
        })?;
        let mut path = self.stem(a);
        path.reverse();
        path.extend(self.stem(b));
        Ok(path)
    }

    /// Count a closed walk in graph edge order. Destinations exclude the start.
    /// Positive counts follow increasing vertex indices. Empty walks are valid.
    /// Uses O(V + E + L log(E + 2)) time and O(E) space for L steps.
    ///
    /// # Errors
    /// Rejects invalid vertices, loops, nonedges, open walks and counts outside i64.
    pub fn counts(&self, start: usize, destinations: &[usize]) -> Result<Vec<i64>, CycleError> {
        self.root(start)?;
        let edges: Vec<_> = self.graph.edges().collect();
        let mut counts = vec![0i128; edges.len()];
        let mut from = start;
        for &to in destinations {
            self.root(to)?;
            if from == to {
                return Err(CycleError::Loop { vertex: from });
            }
            let edge = (from.min(to), from.max(to));
            let index = edges
                .binary_search(&edge)
                .map_err(|_| CycleError::Nonedge { from, to })?;
            counts[index] += if from < to { 1 } else { -1 };
            from = to;
        }
        if from != start {
            return Err(CycleError::OpenWalk { start, end: from });
        }
        narrow(counts)
    }

    /// Boundary of an edge vector, incoming minus outgoing, in vertex order.
    /// Each vertex receives at most E signed i64 contributions. On targets with
    /// at most 64-bit indices their sum fits i128, including negated i64 minima.
    /// Takes O(V + E) time and O(V) space.
    ///
    /// # Errors
    /// Returns an error if the vector length differs from the edge count.
    pub fn boundary(&self, values: &[i64]) -> Result<Vec<i128>, CycleError> {
        self.check_length(values.len(), self.graph.edge_count())?;
        let mut boundary = vec![0i128; self.graph.vertex_count()];
        for ((a, b), &value) in self.graph.edges().zip(values) {
            let value = i128::from(value);
            boundary[a] -= value;
            boundary[b] += value;
        }
        Ok(boundary)
    }

    /// Extract chord coefficients of an integral circulation.
    ///
    /// # Errors
    /// Returns an error for a wrong length or nonzero boundary.
    pub fn coordinates(&self, values: &[i64]) -> Result<Vec<i64>, CycleError> {
        let boundary = self.boundary(values)?;
        if let Some((vertex, &value)) = boundary.iter().enumerate().find(|(_, v)| **v != 0) {
            return Err(CycleError::NonzeroBoundary { vertex, value });
        }
        let edges: Vec<_> = self.graph.edges().collect();
        Ok(self
            .chords
            .iter()
            .map(|edge| values[edges.binary_search(edge).expect("chord is an edge")])
            .collect())
    }

    /// Reconstruct an edge circulation from chord coefficients.
    ///
    /// Assign chord flows, then eliminate leaves in reverse discovery order.
    /// The sole remaining incident tree edge must cancel each leaf's boundary.
    /// The root's boundary vanishes by conservation. Every circulation is thus
    /// uniquely determined by its chords. Intermediate flows use i128, widening
    /// before negation. Each subtree boundary is a sum of crossing chord flows,
    /// at most E terms of magnitude 2^63 on targets with at most 64-bit indices.
    /// Time is O(V + E + (V + C) log(E + 2)), space O(V + E).
    ///
    /// # Errors
    /// Returns an error for a wrong coordinate length or an edge flow outside i64.
    pub fn reconstruct(&self, coordinates: &[i64]) -> Result<Vec<i64>, CycleError> {
        self.check_length(coordinates.len(), self.chords.len())?;
        let edges: Vec<_> = self.graph.edges().collect();
        let mut values = vec![0i128; edges.len()];
        let mut boundary = vec![0i128; self.graph.vertex_count()];
        for (&(a, b), &value) in self.chords.iter().zip(coordinates) {
            let value = i128::from(value);
            values[edges.binary_search(&(a, b)).expect("chord is an edge")] = value;
            boundary[a] -= value;
            boundary[b] += value;
        }
        for &(parent, child) in self.forest.iter().rev() {
            let edge = (parent.min(child), parent.max(child));
            let value = if parent < child {
                -boundary[child]
            } else {
                boundary[child]
            };
            values[edges.binary_search(&edge).expect("tree edge")] = value;
            boundary[parent] += boundary[child];
            boundary[child] = 0;
        }
        narrow(values)
    }

    fn check_length(&self, actual: usize, expected: usize) -> Result<(), CycleError> {
        if actual == expected {
            Ok(())
        } else {
            Err(CycleError::Length { expected, actual })
        }
    }
}

fn narrow(values: Vec<i128>) -> Result<Vec<i64>, CycleError> {
    values
        .into_iter()
        .map(|v| i64::try_from(v).map_err(|_| CycleError::Overflow))
        .collect()
}
