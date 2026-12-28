//! The order of the pages below a page, as people put them. It is only about looking.

use std::collections::{BTreeMap, BTreeSet};

/// These pages in the order that people gave them, and then all others as they come. `id` says what a page is, if the
/// store knows.
#[must_use]
pub fn in_order<T>(pages: Vec<T>, id: impl Fn(&T) -> Option<&str>, order: &[String]) -> Vec<T> {
    let mut places: BTreeMap<&str, usize> = BTreeMap::new();
    for (place, one) in order.iter().enumerate() {
        places.entry(one).or_insert(place);
    }
    let mut pages: Vec<(usize, T)> = pages
        .into_iter()
        .map(|page| (id(&page).and_then(|id| places.get(id)).copied().unwrap_or(usize::MAX), page))
        .collect();
    pages.sort_by_key(|(place, _)| *place);
    pages.into_iter().map(|(_, page)| page).collect()
}

/// The order after somebody put one page right after another one, or at the top. `by_name` are the pages that are there,
/// by their names. `None` means that one of the two is not there, or that both are the same page.
///
/// It names as few pages as it can: from where all others stand by their names, it ends. A page that went away keeps its
/// place in it, and comes back to there.
#[must_use]
pub fn put_after(order: &[String], by_name: &[&str], page: &str, after: Option<&str>) -> Option<Vec<String>> {
    let is_there = |id: &str| by_name.contains(&id);
    if !is_there(page) || after.is_some_and(|after| after == page || !is_there(after)) {
        return None;
    }
    let mut seen = BTreeSet::new();
    let mut all: Vec<&str> = order.iter().map(String::as_str).chain(by_name.iter().copied()).collect();
    all.retain(|id| *id != page && seen.insert(*id));
    let place =
        after.map_or(0, |after| all.iter().position(|id| *id == after).map_or(all.len(), |at| at + 1));
    all.insert(place, page);
    let names: BTreeMap<&str, usize> = by_name.iter().enumerate().map(|(place, id)| (*id, place)).collect();
    // From the end, as long as each stands before the next one by its name too.
    let mut end = all.len();
    let mut next = usize::MAX;
    while let Some(name) =
        end.checked_sub(1).and_then(|last| names.get(all[last])).filter(|name| **name < next)
    {
        (end, next) = (end - 1, *name);
    }
    all.truncate(end);
    Some(all.into_iter().map(str::to_owned).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown<'a>(by_name: &[&'a str], order: &[String]) -> Vec<&'a str> {
        in_order(by_name.to_vec(), |id| Some(id), order)
    }

    fn list(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| (*id).to_owned()).collect()
    }

    /// Scenario: page-look: A page is dragged to another place
    #[test]
    fn a_page_is_put_somewhere_else_and_a_new_one_comes_after() {
        let all = ["buying", "money", "shop", "website"];
        let order = put_after(&[], &all, "shop", None).unwrap();
        assert_eq!(order, ["shop"], "the others stand by their names");
        assert_eq!(
            shown(&["bakery", "buying", "money", "shop", "website"], &order),
            ["shop", "bakery", "buying", "money", "website"]
        );
        let order = put_after(&order, &all, "buying", Some("website")).unwrap();
        assert_eq!(shown(&all, &order), ["shop", "money", "website", "buying"]);
        let back = put_after(&order, &all, "buying", Some("shop")).unwrap();
        assert_eq!(put_after(&back, &all, "shop", Some("money")).unwrap(), [""; 0], "all by name again");
        for (page, after) in [("shop", Some("shop")), ("gone", None), ("shop", Some("gone"))] {
            assert_eq!(put_after(&order, &all, page, after), None);
        }
    }

    /// Scenario: page-look: A page goes away and comes back
    #[test]
    fn a_page_that_comes_back_stands_where_it_stood() {
        let order = list(&["d", "x", "c", "a"]);
        assert_eq!(shown(&["a", "c", "d"], &order), ["d", "c", "a"]);
        let moved = put_after(&order, &["a", "c", "d"], "a", None).unwrap();
        assert_eq!(shown(&["a", "c", "d"], &moved), ["a", "d", "c"]);
        assert_eq!(shown(&["a", "c", "d", "x"], &moved), ["a", "d", "x", "c"], "after d, as before");
    }

    /// Scenario: page-look: The list is wrong
    #[test]
    fn what_is_no_page_here_does_nothing() {
        let order = list(&["c", "F1-elsewhere", "c", "no id at all", "a", "c", ""]);
        assert_eq!(shown(&["a", "b", "c"], &order), ["c", "a", "b"]);
        let nameless = in_order(vec![None, Some("a"), Some("c")], |id| *id, &order);
        assert_eq!(nameless, [Some("c"), Some("a"), None], "a page without an id comes after");
    }

    #[test]
    fn random_moves_do_what_a_list_does() {
        let mut dice = 7_u64;
        let mut below = |most: usize| {
            dice = dice.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            usize::try_from((dice >> 33) % most as u64).unwrap()
        };
        let names: Vec<String> = (0..12).map(|at| format!("p{at:02}")).collect();
        for _ in 0..300 {
            let mut all: Vec<&str> = names.iter().map(String::as_str).collect();
            let mut order: Vec<String> = Vec::new();
            for _ in 0..20 {
                if below(4) == 0 && all.len() > 3 {
                    all.remove(below(all.len()));
                }
                let mut wanted = shown(&all, &order);
                let page = wanted.remove(below(wanted.len()));
                let at = below(wanted.len() + 1);
                let after = at.checked_sub(1).map(|at| wanted[at]);
                order = put_after(&order, &all, page, after).unwrap();
                wanted.insert(at, page);
                assert_eq!(shown(&all, &order), wanted);
                // The last one is named because the ones after it would not stand so by themselves.
                if let Some((last, shorter)) = order.split_last() {
                    assert!(!all.contains(&last.as_str()) || shown(&all, shorter) != wanted, "{order:?}");
                }
            }
        }
    }
}
