use std::collections::{BTreeMap, BTreeSet};

/// Follows links from source to dependent, and returns `start` with everything above it. Loops end.
pub(crate) fn spread<N: Ord + Copy>(links: impl Iterator<Item = (N, N)>, start: BTreeSet<N>) -> BTreeSet<N> {
    let mut above: BTreeMap<N, Vec<N>> = BTreeMap::new();
    for (source, dependent) in links {
        above.entry(source).or_default().push(dependent);
    }
    let mut to_visit: Vec<N> = start.iter().copied().collect();
    let mut found = start;
    while let Some(node) = to_visit.pop() {
        for &dependent in above.get(&node).into_iter().flatten() {
            if found.insert(dependent) {
                to_visit.push(dependent);
            }
        }
    }
    found
}
