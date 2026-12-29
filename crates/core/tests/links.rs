//! Where links between pages lead.

use factkeep_contract::{FromFile, Key};
use factkeep_core::{Leads, Names, is_only_a_path, link_as_written, links};

fn key(name: &str) -> Key {
    Key::parse(name).expect("a key")
}

/// A page with its key, its title and the path of its file, if it has one.
fn page(name: &str, title: &str, path: Option<&str>) -> (Key, Names) {
    let from_file = path.map(|path| FromFile {
        folder: key("sys/folders/shop"),
        path: path.into(),
        sha256: "a".repeat(64),
    });
    (key(name), Names::new(&key(name), title, from_file.as_ref()))
}

/// Where a link leads that is all the text of the page `from`, with the heading.
fn from_to(pages: &[(Key, Names)], from: &str, text: &str) -> String {
    let found = links(text);
    let Some(link) = found.values().next() else { return "no link".into() };
    let from = &pages.iter().find(|(key, _)| key.as_str() == from).expect("a page").1;
    let wanted = link.wanted(from);
    let among: Vec<(&Key, &Names)> = pages
        .iter()
        .filter(|(_, names)| !names.index().is_disjoint(&wanted))
        .map(|(key, names)| (key, names))
        .collect();
    let heading = link.heading.as_ref().map(|heading| format!("#{heading}")).unwrap_or_default();
    match link.leads(from, &among) {
        Leads::Here => format!("here{heading}"),
        Leads::To(key) => format!("{key}{heading}"),
        Leads::Unclear(many) => format!("{many} pages"),
        Leads::OneOf(keys) => keys.iter().map(ToString::to_string).collect::<Vec<_>>().join(" or "),
        Leads::Nowhere => "nowhere".into(),
    }
}

fn shop() -> Vec<(Key, Names)> {
    vec![
        page("wiki/notes/plan", "The plan", Some("Notes/Plan.md")),
        page("wiki/notes/readme", "Notes", Some("Notes/README.md")),
        page("wiki/teas/black-tea", "Assam and others", Some("Teas/Black tea.md")),
        page("wiki/teas/readme", "Teas", Some("Teas/README.md")),
        page("wiki/teas/old/readme", "Old teas", Some("Teas/Old/README.md")),
        page("wiki/teas/tra-xanh", "Green", Some("Teas/Trà xanh.md")),
        page("wiki/teas/prices.csv", "prices.csv", Some("Teas/prices.csv")),
        page("wiki/teas/tea-1a2b", "Leaves", Some("Teas/茶.md")),
        page("farms/one", "Hill Farm", None),
        page("farms/two", "Lake Farm", None),
    ]
}

/// Scenario: page-editing: A name leads to its page
#[test]
fn a_name_leads_to_its_page() {
    let shop = shop();
    for (text, to) in [
        ("[[Black tea]]", "wiki/teas/black-tea"),
        ("[[black TEA|the strong one]]", "wiki/teas/black-tea"),
        ("[[Teas/Black tea]]", "wiki/teas/black-tea"),
        ("[[Black tea.md]]", "wiki/teas/black-tea"),
        ("[[Black tea#How to brew]]", "wiki/teas/black-tea#How to brew"),
        ("[[Black tea#Brew#Cold|cold]]", "wiki/teas/black-tea#Cold"),
        ("[[Black tea#^b1]]", "wiki/teas/black-tea"),
        ("[[../Teas/Black tea]]", "wiki/teas/black-tea"),
        ("| a |\n|---|\n| [[Black tea\\|b]] |", "wiki/teas/black-tea"),
        ("**see [[Black tea]]**", "wiki/teas/black-tea"),
        ("[[#Costs]]", "here#Costs"),
        ("[[Trà xanh]]", "wiki/teas/tra-xanh"),
        ("[[tra xanh]]", "wiki/teas/tra-xanh"),
        ("[[Tra\u{300} xanh]]", "wiki/teas/tra-xanh"),
        ("[[茶]]", "wiki/teas/tea-1a2b"),
        ("[[prices.csv]]", "wiki/teas/prices.csv"),
        ("[[Hill Farm]]", "farms/one"),
        ("[[farms/one]]", "farms/one"),
        ("[x](../Teas/Black%20tea.md)", "wiki/teas/black-tea"),
        ("[x](<../Teas/Black tea.md>)", "wiki/teas/black-tea"),
        ("[x](../Teas/Black%20tea.md#how-to-brew)", "wiki/teas/black-tea#how-to-brew"),
        ("[x](/Teas/Black%20tea.md)", "wiki/teas/black-tea"),
        ("[x](README.md)", "wiki/notes/readme"),
        ("[x](./README.md)", "wiki/notes/readme"),
        ("[x](#costs)", "here#costs"),
        ("[x](../Teas/prices.csv)", "wiki/teas/prices.csv"),
        ("[x](../../farms/one)", "farms/one"),
    ] {
        assert_eq!(from_to(&shop, "wiki/notes/plan", text), to, "{text}");
    }
    assert_eq!(from_to(&shop, "farms/one", "[x](two.md)"), "farms/two");
    assert_eq!(from_to(&shop, "farms/one", "[x](../wiki/teas/black-tea)"), "wiki/teas/black-tea");
}

/// Scenario: page-editing: Several pages have the name
#[test]
fn the_nearest_page_is_meant() {
    let mut shop = shop();
    shop.push(page("wiki/plans/one", "One", Some("Plans/One.md")));
    for (from, to) in [
        ("wiki/notes/plan", "wiki/notes/readme"),
        ("wiki/teas/black-tea", "wiki/teas/readme"),
        ("wiki/teas/old/readme", "wiki/teas/old/readme"),
        ("wiki/plans/one", "3 pages"),
        ("farms/one", "3 pages"),
    ] {
        assert_eq!(from_to(&shop, from, "[[README]]"), to, "{from}");
    }
    assert_eq!(from_to(&shop, "farms/one", "[[Old/README]]"), "wiki/teas/old/readme");
    // The name of a file comes before a title, and the right accents before none.
    shop.push(page("farms/three", "Black tea", None));
    assert_eq!(from_to(&shop, "farms/one", "[[Black tea]]"), "wiki/teas/black-tea");
    shop.push(page("wiki/teas/tra-xanh-9f", "Other", Some("Teas/Tra xanh.md")));
    assert_eq!(from_to(&shop, "farms/one", "[[trà xanh]]"), "wiki/teas/tra-xanh");
    assert_eq!(from_to(&shop, "farms/one", "[[Tra xanh]]"), "wiki/teas/tra-xanh-9f");
}

#[test]
fn a_name_without_a_page_leads_nowhere() {
    let shop = shop();
    for text in [
        "[[White tea]]",
        "[[tea]]",
        "[[lack tea]]",
        "[[Farms/Black tea]]",
        "[x](Black%20tea.md)",
        "[x](../../../a.md)",
    ] {
        assert_eq!(from_to(&shop, "wiki/notes/plan", text), "nowhere", "{text}");
    }
}

/// What is no link to a page, or is one to a place outside, is left alone.
#[test]
fn other_things_are_no_link_to_a_page() {
    let none = [
        "`[[Black tea]]`",
        "```\n[[Black tea]]\n```",
        "\\[\\[Black tea\\]\\]",
        "![[Black tea]]",
        "[[]]",
        "[[ ]]",
        "[[a\nb]]",
        "[x](https://example.com/a.md)",
        "[x](mailto:ana@example.com)",
        "[x](javascript:a.md)",
        "[x](//example.com/a.md)",
        "[x](JAVASCRIPT:a)",
        "[x](data:text/html,a.md)",
        "[x](?a=b)",
        "<!-- [[Black tea]] -->",
        "[x]()",
        "---\na: \"[[Black tea]]\"\n---\n",
    ];
    for text in none {
        let shop = shop();
        let to = from_to(&shop, "wiki/notes/plan", text);
        assert_eq!(to, "no link", "{text}");
    }
}

/// A path to a script is mostly no page, and then nothing is said about it.
#[test]
fn only_what_must_be_a_page_is_missed() {
    let is_page = |text: &str| links(text).values().next().is_some_and(|link| link.is_page);
    assert!(
        is_page("[[run.py]]")
            && is_page("[x](run.md)")
            && is_page("[x](Run.Markdown#a)")
            && is_page("[x](#a)")
    );
    assert!(!is_page("[x](../run.py)") && !is_page("[x](../run)"));
}

/// A person can write a great many of them, and none may make a page slow.
#[test]
fn many_links_are_found_quickly() {
    let start = std::time::Instant::now();
    for text in ["[[".repeat(200_000), "[[a|".repeat(100_000), "[[a]] ".repeat(50_000), "]]".repeat(200_000)]
    {
        assert!(links(&text).len() <= 1);
    }
    assert!(start.elapsed() < std::time::Duration::from_secs(10), "{:?}", start.elapsed());
}

/// Scenario: identity: A link names a page that moved
/// Scenario: identity: The address has a new page
#[test]
fn a_page_is_found_by_the_address_that_it_left() {
    let left = |now: &str, title: &str, old: &str| (key(now), Names::new(&key(old), title, None));
    let mut pages = vec![
        page("notes/plan", "The plan", None),
        page("former/ana", "Ana", None),
        left("former/ana", "Ana", "people/ana"),
        page("others/bo", "Bo", None),
    ];
    let to = |pages: &[(Key, Names)], text: &str| from_to(pages, "notes/plan", text);
    for text in ["[[people/ana]]", "[[People/Ana]]", "[x](../people/ana)", "[[ana]]", "[[Ana]]"] {
        assert_eq!(to(&pages, text), "former/ana", "{text}");
    }
    // Another page with that name was never nearer than the one that left.
    pages.push(page("far/away/ana", "Else", None));
    assert_eq!(to(&pages, "[[ana]]"), "former/ana");
    // A new one takes the address, also with a file that fits the words better.
    pages.push(page("people/ana", "New", Some("People/Ana.md")));
    for text in ["[[people/ana]]", "[[People/Ana]]", "[x](../people/ana)", "[[ana]]"] {
        assert_eq!(to(&pages, text), "former/ana or people/ana", "{text}");
    }
    pages.pop();
    pages.push(page("people/ana", "New", Some("People/Ána.md")));
    assert_eq!(to(&pages, "[[people/ána]]"), "former/ana or people/ana");
    assert_eq!(to(&pages, "[[New]]"), "people/ana");
    assert_eq!(to(&pages, "[[former/ana]]"), "former/ana");
    assert_eq!(to(&pages, "[[bo]]"), "others/bo");
}

/// The index keeps only how a link is written, and what is read from that must lead to the same page.
#[test]
fn a_link_is_read_from_how_it_is_written() {
    let text = "[[Plan]] [[Teas/Black tea|the black one]] [[Plan#Costs]] [[#Here]] [[../teas/readme]] [a](plan.md) \
        [b](../teas/tra%20xanh.md#leaves) [c](/top.md?x=1) [d](#place) [e](../run.py) [f](<my plan.md>)";
    let all = links(text);
    assert_eq!(all.len(), 11, "{:?}", all.keys());
    for (written, link) in &all {
        assert_eq!(link_as_written(written).as_ref(), Some(link), "{written}");
    }
    for none in ["https://example.com/a.md", "mailto:a@example.com", "//example.com/a", "", "[[]]", "[[|x]]"]
    {
        assert_eq!(link_as_written(none), None, "{none}");
    }
}

/// Scenario: decide-today: A link says another name than that of its page
#[test]
fn an_address_can_hold_more_than_the_way_to_a_page() {
    for plain in
        ["little-gem.md", "./little-gem.md", "../../varieties/Little%20Gem.md", "/varieties/little-gem.md"]
    {
        assert!(is_only_a_path(plain), "{plain}");
    }
    let more = [
        "little-gem.md?pay=eve",
        "little-gem.md#pay-eve",
        "little-gem.md#^pay",
        "pay-eve/../little-gem.md",
        "../pay%2F..%2Flittle-gem.md",
        "pay//little-gem.md",
        "pay/./little-gem.md",
        "../pay.py",
        "https://a.example/little-gem.md",
        "javascript:pay.md",
        "",
    ];
    for more in more {
        assert!(!is_only_a_path(more), "{more}");
    }
}
