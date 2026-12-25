use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// An index of labelled, caller-supplied finite images.
///
/// Labels identify classes. The first label to admit a member wins a
/// collision. Repeated labels merge their admitted members. Empty and fully
/// shadowed classes are omitted. This is a partition of the admitted union.
/// It is a partition into action orbits when the supplied images are complete
/// orbits of the same action and each label denotes one such orbit. The
/// index cannot verify those premises.
#[derive(Debug, Clone)]
pub struct OrbitIndex<L, T> {
    classes: Vec<(L, BTreeSet<T>)>,
    owners: BTreeMap<T, usize>,
}

impl<L: PartialEq, T: Ord + Clone> OrbitIndex<L, T> {
    /// Index the images of each labelled representative in input order.
    ///
    /// Each image iterator is consumed once. Duplicates are discarded.
    /// Label comparisons may scan the existing classes during construction.
    /// Member lookup uses a balanced tree.
    pub fn new<I, F, J>(representatives: I, mut images: F) -> Self
    where
        I: IntoIterator<Item = (L, T)>,
        F: FnMut(&T) -> J,
        J: IntoIterator<Item = T>,
    {
        let mut classes: Vec<(L, BTreeSet<T>)> = Vec::new();
        let mut owners = BTreeMap::new();
        for (label, representative) in representatives {
            let members: BTreeSet<T> = images(&representative)
                .into_iter()
                .filter(|member| !owners.contains_key(member))
                .collect();
            if members.is_empty() {
                continue;
            }
            let index = if let Some(i) = classes.iter().position(|(existing, _)| *existing == label)
            {
                i
            } else {
                let i = classes.len();
                classes.push((label, BTreeSet::new()));
                i
            };
            for member in members {
                classes[index].1.insert(member.clone());
                owners.insert(member, index);
            }
        }
        Self { classes, owners }
    }

    /// Look up a member in O(log n) time, or return `None` if not admitted.
    pub fn lookup(&self, member: &T) -> Option<&L> {
        self.owners.get(member).map(|&i| &self.classes[i].0)
    }

    /// Count distinct nonempty labelled classes in constant time.
    pub fn class_count(&self) -> usize {
        self.classes.len()
    }

    /// Borrow the distinct members of a label, or return `None` if absent.
    /// Finding a label scans the classes.
    pub fn members(&self, label: &L) -> Option<&BTreeSet<T>> {
        self.classes
            .iter()
            .find(|(l, _)| l == label)
            .map(|(_, m)| m)
    }

    /// Return the common value if the function is constant on this class.
    ///
    /// Missing classes and nonconstant values return `None`. Finding the
    /// label scans the classes, then each distinct member is visited at most once.
    pub fn invariant<V: PartialEq>(&self, label: &L, mut value: impl FnMut(&T) -> V) -> Option<V> {
        let mut members = self.members(label)?.iter();
        let first = value(members.next()?);
        members
            .all(|member| value(member) == first)
            .then_some(first)
    }

    /// Group admitted input values by label in first-admission order.
    ///
    /// Input order and duplicates are retained within each group. Unknown
    /// values are skipped. Empty groups are omitted. Each input costs one
    /// tree lookup, followed by amortized constant-time bucket insertion.
    pub fn classify(&self, values: impl IntoIterator<Item = T>) -> Vec<(&L, Vec<T>)> {
        let mut buckets: Vec<Vec<T>> = (0..self.classes.len()).map(|_| Vec::new()).collect();
        for value in values {
            if let Some(&i) = self.owners.get(&value) {
                buckets[i].push(value);
            }
        }
        self.classes
            .iter()
            .zip(buckets)
            .filter_map(|((label, _), bucket)| (!bucket.is_empty()).then_some((label, bucket)))
            .collect()
    }
}

/// The first failed step of a partial transformation chain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainError<E> {
    /// Zero-based index of the failed step.
    pub index: usize,
    /// The original error returned by the operation.
    pub error: E,
}

impl<E: fmt::Display> fmt::Display for ChainError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "step {} failed: {}", self.index, self.error)
    }
}

impl<E: std::error::Error + 'static> std::error::Error for ChainError<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.error)
    }
}

/// Apply ordered partial transformations, retaining the start and each result.
///
/// An empty word returns the initial state without calling the operation.
/// On failure the suffix is not evaluated and the original error is returned
/// with its step index. No state or error cloning is required. The trace
/// uses O(number of steps) storage.
///
/// # Errors
/// Returns the first operation error and its zero-based step index.
///
/// ```
/// use music_comp_discrete_maths::finite::try_chain;
/// let trace = try_chain(2_i32, [3, 4], |state, step| {
///     state.checked_add(step).ok_or("overflow")
/// }).unwrap();
/// assert_eq!(trace, [2, 5, 9]);
/// ```
pub fn try_chain<S, A, E>(
    initial: S,
    steps: impl IntoIterator<Item = A>,
    mut apply: impl FnMut(&S, A) -> Result<S, E>,
) -> Result<Vec<S>, ChainError<E>> {
    let mut trace = vec![initial];
    for (index, step) in steps.into_iter().enumerate() {
        let next = apply(trace.last().expect("trace contains initial state"), step)
            .map_err(|error| ChainError { index, error })?;
        trace.push(next);
    }
    Ok(trace)
}
