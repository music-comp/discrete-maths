//! Bounded breadth-first search over an implicit lifted graph.

use std::{
    cell::RefCell,
    collections::{BTreeMap, HashSet},
    error::Error,
    fmt,
};

use petgraph::visit::{Bfs, GraphBase, IntoNeighbors, Visitable};

use super::{Connection, IntegerLiftError, TransportError};

/// A search could not be performed or completed within its discovery budget.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SearchError {
    /// An endpoint or transport operation failed.
    Transport(TransportError),
    /// A checked integer step failed.
    IntegerLift(IntegerLiftError),
    /// The endpoint payload fails the supplied validity policy.
    InvalidPayload { state: usize },
    /// Discovering another distinct state would exceed the limit.
    Limit { limit: usize },
}

impl fmt::Display for SearchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Transport(error) => write!(f, "lifted search: {error}"),
            Self::IntegerLift(error) => write!(f, "lifted search: {error}"),
            Self::InvalidPayload { state } => write!(f, "invalid search payload at state {state}"),
            Self::Limit { limit } => write!(
                f,
                "lifted search exceeded its {limit}-state discovery limit"
            ),
        }
    }
}

impl Error for SearchError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Transport(error) => Some(error),
            Self::IntegerLift(error) => Some(error),
            _ => None,
        }
    }
}

impl From<TransportError> for SearchError {
    fn from(error: TransportError) -> Self {
        Self::Transport(error)
    }
}

impl From<IntegerLiftError> for SearchError {
    fn from(error: IntegerLiftError) -> Self {
        Self::IntegerLift(error)
    }
}

struct SearchState<T> {
    ids: BTreeMap<(usize, T), usize>,
    nodes: Vec<((usize, T), Option<usize>)>,
    done: bool,
    error: Option<SearchError>,
}

// Bfs requests neighbours one node at a time. Interning here keeps the graph
// implicit and stops expansion at the exact discovery that finds the goal or
// exceeds the budget, before evaluating any later siblings.
struct LiftView<'a, 'c, T, V, A> {
    connection: &'a Connection<'c>,
    state: RefCell<SearchState<T>>,
    goal: (usize, T),
    limit: usize,
    valid: V,
    advance: A,
}

impl<T, V, A> GraphBase for LiftView<'_, '_, T, V, A> {
    type NodeId = usize;
    type EdgeId = (usize, usize);
}

impl<T, V, A> Visitable for LiftView<'_, '_, T, V, A> {
    type Map = HashSet<usize>;

    fn visit_map(&self) -> Self::Map {
        HashSet::new()
    }

    fn reset_map(&self, map: &mut Self::Map) {
        map.clear();
    }
}

impl<T: Clone + Ord, V, A> IntoNeighbors for &LiftView<'_, '_, T, V, A>
where
    V: Fn(usize, &T) -> bool,
    A: Fn(usize, &T, usize) -> Result<Option<(usize, T)>, SearchError>,
{
    type Neighbors = std::vec::IntoIter<usize>;

    fn neighbors(self, node: usize) -> Self::Neighbors {
        let mut state = self.state.borrow_mut();
        let (source, payload) = state.nodes[node].0.clone();
        let mut neighbors = Vec::new();
        let base = self
            .connection
            .projection
            .project(source)
            .map_err(TransportError::from);
        let base = match base {
            Ok(base) => base,
            Err(error) => {
                state.error = Some(error.into());
                return neighbors.into_iter();
            }
        };
        for &target in self.connection.graph.neighbors(base).expect("checked base") {
            let (lifted, next_payload) = match (self.advance)(source, &payload, target) {
                Ok(Some(next)) => next,
                Ok(None) => continue,
                Err(error) => {
                    state.error = Some(error);
                    break;
                }
            };
            if !(self.valid)(lifted, &next_payload) {
                continue;
            }
            let key = (lifted, next_payload);
            if let Some(&id) = state.ids.get(&key) {
                neighbors.push(id);
                continue;
            }
            if state.nodes.len() == self.limit {
                state.error = Some(SearchError::Limit { limit: self.limit });
                break;
            }
            let id = state.nodes.len();
            state.done = key == self.goal;
            state.ids.insert(key.clone(), id);
            state.nodes.push((key, Some(node)));
            neighbors.push(id);
            if state.done {
                break;
            }
        }
        neighbors.into_iter()
    }
}

impl Connection<'_> {
    /// Find a shortest lift between global states, including both endpoints.
    ///
    /// Base neighbours are visited in ascending order, with first discovery
    /// breaking ties. The limit counts distinct discovered states, including
    /// start and goal. Only complete exploration returns `Ok(None)`.
    ///
    /// ```
    /// use music_comp_discrete_maths::{
    ///     fibre::Projection, graph::Graph, group::Permutation, transport::Connection,
    /// };
    /// let graph = Graph::new(3, &[(0, 1), (1, 2)])?;
    /// let projection = Projection::new(3, vec![0, 1, 2])?;
    /// let id = Permutation::identity(1);
    /// let connection = Connection::new(&graph, &projection, [
    ///     (0, 1, id.clone()), (1, 0, id.clone()),
    ///     (1, 2, id.clone()), (2, 1, id),
    /// ])?;
    /// assert_eq!(connection.shortest_lift(0, 2, 3)?, Some(vec![0, 1, 2]));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    /// Rejects invalid endpoints before checking the limit. Returns a limit
    /// error before discovering a state beyond the budget.
    pub fn shortest_lift(
        &self,
        start: usize,
        goal: usize,
        limit: usize,
    ) -> Result<Option<Vec<usize>>, SearchError> {
        Ok(self
            .shortest_lift_by(
                (start, ()),
                (goal, ()),
                limit,
                |_, _| true,
                |_, _, _| Some(()),
            )?
            .map(|path| path.into_iter().map(|(state, ())| state).collect()))
    }

    /// Find a shortest lift with caller-defined ordered payloads.
    ///
    /// The policy receives a source global ID, its payload and the target
    /// global ID. Returning `None` blocks that direction. The connection
    /// transports the global ID, and `valid` filters the resulting pair.
    /// Both policies must be deterministic. The complete (global ID,
    /// payload) pair identifies a state. The returned path includes endpoints.
    ///
    /// Neighbours are considered in ascending base ID order. The budget counts
    /// distinct valid discoveries, including the start and goal, and never
    /// requests an allocation of that size. For D discoveries and E examined
    /// base steps, storage is O(D) plus the current neighbour list. Ordered
    /// interning costs O(log(D + 1)) comparisons per candidate, in addition
    /// to payload, policy and connection lookup costs.
    ///
    /// # Errors
    /// Checks the start ID and payload, then the goal ID and payload, before
    /// checking the budget. Exhaustion is reported before exceeding it.
    /// `Ok(None)` means the reachable state space was fully explored.
    pub fn shortest_lift_by<T: Clone + Ord>(
        &self,
        start: (usize, T),
        goal: (usize, T),
        limit: usize,
        valid: impl Fn(usize, &T) -> bool,
        advance: impl Fn(usize, &T, usize) -> Option<T>,
    ) -> Result<Option<Vec<(usize, T)>>, SearchError> {
        self.search_by(start, goal, limit, valid, |source, payload, target| {
            let lifted = self.lift(source, &[target])?[1];
            Ok(advance(source, payload, lifted).map(|next| (lifted, next)))
        })
    }

    pub(super) fn search_by<T: Clone + Ord>(
        &self,
        start: (usize, T),
        goal: (usize, T),
        limit: usize,
        valid: impl Fn(usize, &T) -> bool,
        advance: impl Fn(usize, &T, usize) -> Result<Option<(usize, T)>, SearchError>,
    ) -> Result<Option<Vec<(usize, T)>>, SearchError> {
        for (id, payload) in [&start, &goal] {
            self.projection.project(*id).map_err(TransportError::from)?;
            if !valid(*id, payload) {
                return Err(SearchError::InvalidPayload { state: *id });
            }
        }
        if limit == 0 {
            return Err(SearchError::Limit { limit });
        }
        if start == goal {
            return Ok(Some(vec![start]));
        }
        let mut ids = BTreeMap::new();
        ids.insert(start.clone(), 0);
        let view = LiftView {
            connection: self,
            state: RefCell::new(SearchState {
                ids,
                nodes: vec![(start, None)],
                done: false,
                error: None,
            }),
            goal,
            limit,
            valid,
            advance,
        };
        let mut bfs = Bfs::new(&view, 0);
        while bfs.next(&view).is_some() {
            let mut state = view.state.borrow_mut();
            if let Some(error) = state.error.take() {
                return Err(error);
            }
            if state.done {
                let mut path = Vec::new();
                let mut index = Some(state.nodes.len() - 1);
                while let Some(id) = index {
                    let (key, parent) = &state.nodes[id];
                    path.push(key.clone());
                    index = *parent;
                }
                path.reverse();
                return Ok(Some(path));
            }
        }
        Ok(None)
    }
}
