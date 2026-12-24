//! Checked one-dimensional assignment and ranked paths through layered choices.
//!
//! Coordinates and costs have no domain-specific interpretation. Candidate
//! identity is its index, even when several candidates have equal values.

use petgraph::{Directed, Direction, graph::Graph, visit::EdgeRef};
use std::{collections::BinaryHeap, error::Error, fmt};

/// The sum of finite costs cannot be represented by `u64`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CostOverflow;

impl fmt::Display for CostOverflow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("cost exceeds u64")
    }
}

impl Error for CostOverflow {}

/// Add two costs, accepting `u64::MAX` as a finite result.
///
/// # Errors
/// Returns [`CostOverflow`] when the sum exceeds `u64::MAX`.
pub fn add_cost(left: u64, right: u64) -> Result<u64, CostOverflow> {
    left.checked_add(right).ok_or(CostOverflow)
}

/// A distance or assignment could not be computed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssignmentError {
    /// The two coordinate slices must have equal length.
    LengthMismatch {
        /// Number of source coordinates.
        from: usize,
        /// Number of target coordinates.
        to: usize,
    },
    /// The total absolute distance exceeds `u64`.
    CostOverflow,
}

impl fmt::Display for AssignmentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { from, to } => {
                write!(f, "coordinate counts differ: {from} and {to}")
            }
            Self::CostOverflow => CostOverflow.fmt(f),
        }
    }
}

impl Error for AssignmentError {}

impl From<CostOverflow> for AssignmentError {
    fn from(_: CostOverflow) -> Self {
        Self::CostOverflow
    }
}

fn equal_lengths(from: &[i64], to: &[i64]) -> Result<(), AssignmentError> {
    if from.len() == to.len() {
        Ok(())
    } else {
        Err(AssignmentError::LengthMismatch {
            from: from.len(),
            to: to.len(),
        })
    }
}

/// Sum absolute differences between coordinates at corresponding positions.
///
/// # Errors
/// Returns [`AssignmentError`] for unequal lengths or an overflowing sum.
///
/// # Examples
/// ```
/// use music_comp_discrete_maths::optimisation::{positional_l1, rank_assignment};
/// assert_eq!(positional_l1(&[0, 10], &[9, 1]).unwrap(), 18);
/// assert_eq!(rank_assignment(&[0, 10], &[9, 1]).unwrap().total_cost(), 2);
/// ```
pub fn positional_l1(from: &[i64], to: &[i64]) -> Result<u64, AssignmentError> {
    equal_lengths(from, to)?;
    from.iter().zip(to).try_fold(0, |sum, (&a, &b)| {
        add_cost(sum, a.abs_diff(b)).map_err(Into::into)
    })
}

/// A minimum-cost pairing, in the original source order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RankAssignment {
    target_indices: Vec<usize>,
    total_cost: u64,
}

impl RankAssignment {
    /// Target position paired with each source position.
    pub fn target_indices(&self) -> &[usize] {
        &self.target_indices
    }

    /// Sum of absolute differences in this pairing.
    pub fn total_cost(&self) -> u64 {
        self.total_cost
    }
}

/// Match equal ranks in two independently sorted coordinate slices.
///
/// Each side is ordered by (coordinate, original index), so repeated
/// coordinates have deterministic identities. For x <= y and a <= b,
/// |x-a| + |y-b| <= |x-b| + |y-a|. Uncrossing inverted pairs therefore
/// yields a minimum-cost assignment. Time is O(n log n), space O(n).
///
/// # Errors
/// Returns [`AssignmentError`] for unequal lengths or an overflowing sum.
pub fn rank_assignment(from: &[i64], to: &[i64]) -> Result<RankAssignment, AssignmentError> {
    equal_lengths(from, to)?;
    let ranks = |values: &[i64]| {
        let mut pairs: Vec<_> = values.iter().copied().zip(0..values.len()).collect();
        pairs.sort_unstable();
        pairs
    };
    let mut target_indices = vec![0; from.len()];
    let mut total_cost = 0;
    for ((a, i), (b, j)) in ranks(from).into_iter().zip(ranks(to)) {
        target_indices[i] = j;
        total_cost = add_cost(total_cost, a.abs_diff(b))?;
    }
    Ok(RankAssignment {
        target_indices,
        total_cost,
    })
}

/// A layered path could not be ranked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayeredPathError {
    /// An extension of a retained prefix overflowed at the destination layer.
    CostOverflow {
        /// Zero-based destination layer.
        layer: usize,
    },
}

impl fmt::Display for LayeredPathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CostOverflow { layer } => write!(f, "path cost exceeds u64 at layer {layer}"),
        }
    }
}

impl Error for LayeredPathError {}

/// A ranked path, with candidate indices and the costs of its consecutive edges.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayeredPath {
    indices: Vec<usize>,
    edge_costs: Vec<u64>,
    total_cost: u64,
}

impl LayeredPath {
    /// Candidate index at each layer.
    pub fn indices(&self) -> &[usize] {
        &self.indices
    }

    /// Cost of each edge, in forward order.
    pub fn edge_costs(&self) -> &[u64] {
        &self.edge_costs
    }

    /// Sum of edge costs.
    pub fn total_cost(&self) -> u64 {
        self.total_cost
    }
}

#[derive(Debug, Clone, Copy)]
struct State {
    cost: u64,
    previous: Option<(usize, usize)>,
    edge_cost: u64,
}

// A tuple's ordinary order is the required worst-first heap order.
type Ranked = (u64, usize, usize);

fn retain_best(heap: &mut BinaryHeap<Ranked>, candidate: Ranked, k: usize) {
    if heap.len() < k {
        heap.push(candidate);
    } else if heap.peek().is_some_and(|worst| candidate < *worst) {
        *heap.peek_mut().expect("nonempty bounded heap") = candidate;
    }
}

/// Return up to `k` paths through layers of indexed candidates.
///
/// The callback receives the zero-based destination layer, previous candidate
/// and destination candidate. `None` means no edge. For each destination it
/// is called once per reachable predecessor, in ascending predecessor order.
/// The complete incoming star is built before its prefix costs are checked,
/// so callbacks for later predecessors of that destination can precede an
/// overflow error. Later destinations and layers are not visited after error.
///
/// Paths are ordered by total cost, then lexicographically by candidate indices
/// read backwards. Repeated candidates remain distinct. Zero `k`, no layers,
/// or an unreachable final layer yields no paths. A single layer yields
/// zero-cost singletons. Every extension of a retained prefix is checked,
/// including extensions that would lose the top-`k` selection.
///
/// Each layer uses a transient incoming star of O(previous width) space,
/// clearing its edges for each destination. Stored backpointers are bounded
/// by `k` times the sum of layer widths, plus the initial states. Each
/// destination scans the previous width and constructs its incoming edges.
/// Processing its retained prefixes costs O(log(min(k, prefixes) + 1)) each.
/// No storage is reserved from `k`.
///
/// # Errors
/// Returns [`LayeredPathError`] at the first layer with an overflowing
/// retained-prefix extension.
///
/// # Examples
/// ```
/// use music_comp_discrete_maths::optimisation::top_k_layered_paths;
/// let paths = top_k_layered_paths(&[2, 2], 2, |_, from, to| {
///     Some(from.abs_diff(to) as u64)
/// }).unwrap();
/// assert_eq!(paths[0].indices(), &[0, 0]);
/// assert_eq!(paths[1].indices(), &[1, 1]);
/// ```
pub fn top_k_layered_paths(
    widths: &[usize],
    k: usize,
    mut edge_cost: impl FnMut(usize, usize, usize) -> Option<u64>,
) -> Result<Vec<LayeredPath>, LayeredPathError> {
    if k == 0 || widths.is_empty() || widths[0] == 0 || widths.get(1) == Some(&0) {
        return Ok(Vec::new());
    }
    if widths.len() == 1 {
        return Ok((0..widths[0])
            .take(k)
            .map(|i| LayeredPath {
                indices: vec![i],
                edge_costs: Vec::new(),
                total_cost: 0,
            })
            .collect());
    }
    let first: Vec<_> = (0..widths[0])
        .map(|_| {
            vec![State {
                cost: 0,
                previous: None,
                edge_cost: 0,
            }]
        })
        .collect();
    let mut states = vec![first];
    for layer in 1..widths.len() {
        let previous = &states[layer - 1];
        let mut current = Vec::new();
        // Reuse one weighted petgraph star per layer. Node indices match
        // predecessor candidate indices, including unreachable candidates.
        let mut star = Graph::<(), u64, Directed, usize>::default();
        let sources: Vec<_> = previous.iter().map(|_| star.add_node(())).collect();
        let target = star.add_node(());
        for destination in 0..widths[layer] {
            star.clear_edges();
            for (source, &node) in sources.iter().enumerate() {
                if !previous[source].is_empty()
                    && let Some(cost) = edge_cost(layer, source, destination)
                {
                    star.add_edge(node, target, cost);
                }
            }
            let mut heap = BinaryHeap::new();
            // Directed petgraph incidences are in reverse insertion order.
            let incoming: Vec<_> = star
                .edges_directed(target, Direction::Incoming)
                .map(|edge| (edge.source().index(), *edge.weight()))
                .collect();
            for (source, weight) in incoming.into_iter().rev() {
                for (rank, state) in previous[source].iter().enumerate() {
                    let cost = add_cost(state.cost, weight)
                        .map_err(|_| LayeredPathError::CostOverflow { layer })?;
                    retain_best(&mut heap, (cost, source, rank), k);
                }
            }
            current.push(
                heap.into_sorted_vec()
                    .into_iter()
                    .map(|(cost, source, rank)| {
                        State {
                            cost,
                            previous: Some((source, rank)),
                            // Reconstruct the weight from the stored prefix totals.
                            edge_cost: cost - previous[source][rank].cost,
                        }
                    })
                    .collect::<Vec<_>>(),
            );
        }
        if current.iter().all(Vec::is_empty) {
            return Ok(Vec::new());
        }
        states.push(current);
    }
    let last = states.len() - 1;
    let mut finals = BinaryHeap::new();
    for (candidate, paths) in states[last].iter().enumerate() {
        for (rank, state) in paths.iter().enumerate() {
            retain_best(&mut finals, (state.cost, candidate, rank), k);
        }
    }
    Ok(finals
        .into_sorted_vec()
        .into_iter()
        .map(|(total_cost, mut candidate, mut rank)| {
            let mut indices = Vec::with_capacity(states.len());
            let mut edge_costs = Vec::with_capacity(last);
            indices.push(candidate);
            for layer in (1..=last).rev() {
                let state = states[layer][candidate][rank];
                edge_costs.push(state.edge_cost);
                (candidate, rank) = state.previous.expect("noninitial state has a predecessor");
                indices.push(candidate);
            }
            indices.reverse();
            edge_costs.reverse();
            LayeredPath {
                indices,
                edge_costs,
                total_cost,
            }
        })
        .collect())
}
