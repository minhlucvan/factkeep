//! The signs that a page can name are those that the app draws.

use std::collections::BTreeSet;

use factkeep_contract::Face;

/// The names in the list that begins with this line.
fn names<'a>(file: &'a str, begin: &str) -> BTreeSet<&'a str> {
    let (_, list) =
        file.split_once(begin).unwrap_or_else(|| panic!("no `{begin}`: name the list as it is now"));
    let lines = list.lines().skip(1).take_while(|line| !line.starts_with('}'));
    lines.filter_map(|line| line.trim().split_once(':')).map(|(name, _)| name).collect()
}

#[test]
fn the_app_draws_each_sign_and_has_no_other_for_a_page() {
    let old = include_str!("../../server/page/signs.js");
    let new = include_str!("../../../web/design/signs.tsx");
    let known: BTreeSet<&str> = Face::SIGNS.iter().copied().collect();
    for (file, list) in [(old, "const ICONS = {"), (new, "const PAGES = {")] {
        let unknown: Vec<_> = names(file, list).difference(&known).copied().collect();
        assert!(unknown.is_empty(), "add {unknown:?} from `{list}` to `Face::SIGNS`");
    }
    let mut drawn: BTreeSet<&str> = names(new, "const TOOLS = {");
    drawn.extend(names(old, "const ICONS = {").iter().chain(&names(new, "const PAGES = {")));
    // The old page gives these three words the drawings of others.
    drawn.extend(["page", "day", "journal"]);
    let missing: Vec<_> = known.difference(&drawn).collect();
    assert!(missing.is_empty(), "nothing draws {missing:?}");
}
