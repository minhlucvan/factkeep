use std::collections::BTreeMap;

use factkeep_contract::{Act, Fact, Kind, Status};

use super::*;
use crate::index::take::tests::{Shelf, fill, on, open, page};
use crate::index::words::{Word, cut};
use crate::keys::random;

/// The addresses of what is found, in order, and whether that is all.
fn look(index: &Index, asked: &str) -> (Vec<String>, bool) {
    let found = index.search(&Asked::read(asked), None, 1_000).unwrap();
    assert_eq!((found.total, found.upto), (found.hits.len(), index.stands().unwrap().upto));
    (found.hits.iter().map(|hit| hit.rank.key.to_string()).collect(), found.complete)
}

fn finds(index: &Index, asked: &str) -> Vec<String> {
    let (found, complete) = look(index, asked);
    assert!(complete, "{asked}");
    found
}

/// Scenario: page-search: The title counts most
/// Scenario: page-search: An approved page and a draft of an agent
#[test]
fn the_best_page_comes_first() {
    let shelf = Shelf::new();
    shelf.save("a/text", page("Meadow", "Some grass"));
    shelf.save("notes/grass", page("Lawn", "Green"));
    shelf.save("z/title", page("Grass and trees", "Green"));
    shelf.save("z/both", page("Élan", "grass"));
    let (mut index, _) = shelf.fresh(500);
    assert_eq!(finds(&index, "grass"), ["z/title", "notes/grass", "z/both", "a/text"]);
    // One word in the title and the other in the address.
    assert_eq!(finds(&index, "lawn grass"), ["notes/grass"]);

    shelf.save("z/other", page("Grass at noon", "Green"));
    fill(&mut index, &shelf, 500);
    assert_eq!(finds(&index, "grass")[..2], ["z/title", "z/other"], "by title");
    shelf.decide("z/other", Act::Approve);
    fill(&mut index, &shelf, 500);
    assert_eq!(finds(&index, "grass")[..2], ["z/other", "z/title"], "the approved one is first");
    let found = index.search(&Asked::read("grass"), None, 2).unwrap();
    assert_eq!((found.hits.len(), found.total), (2, 5));
    let [best, next] = &found.hits[..] else { panic!("two were asked for") };
    assert_eq!((best.version, best.small.title.as_str()), (Version(1), "Grass at noon"));
    assert_eq!(best.yes.as_ref().and_then(|yes| yes.by.as_deref()), Some("people/ana"));
    assert!(next.yes.is_none());
    // Another version, and nobody approved that one.
    shelf.save("z/other", page("Grass at noon", "Greener"));
    fill(&mut index, &shelf, 500);
    assert_eq!(finds(&index, "grass")[..2], ["z/title", "z/other"]);
}

#[test]
fn an_approval_counts_only_while_the_sources_stand() {
    let shelf = Shelf::new();
    shelf.save("prices/zhu", Fact::new(5, Kind::Asserted, Status::Proposed));
    shelf.save("a", page("Tea", "x"));
    shelf.save("b", on(page("Tea", "x"), &[("prices/zhu", 1)]));
    shelf.decide("b", Act::Approve);
    let (mut index, _) = shelf.fresh(500);
    assert_eq!(finds(&index, "tea"), ["b", "a"]);
    shelf.save("prices/zhu", Fact::new(6, Kind::Asserted, Status::Proposed));
    fill(&mut index, &shelf, 500);
    assert_eq!(finds(&index, "tea"), ["a", "b"]);
}

/// Scenario: page-search: A long German word
#[test]
fn three_letters_are_found_inside_a_word() {
    let shelf = Shelf::new();
    shelf.save("trip", page("Trip", "Die Reisekosten im Mai, đặt phòng"));
    let (index, _) = shelf.fresh(500);
    for asked in ["kosten", "reise", "isek", "KOSTEN mai", "reisekosten", "hong"] {
        assert_eq!(finds(&index, asked), ["trip"], "{asked}");
    }
    for asked in ["ko", "os", "kosten juni", "kostenlos"] {
        assert_eq!(finds(&index, asked), Vec::<String>::new(), "{asked}");
    }
    assert_eq!(finds(&index, "re"), ["trip"], "two letters at the start");
}

/// Scenario: page-search: A very common part
#[test]
fn a_part_of_too_many_words_says_that_more_may_be_there() {
    let shelf = Shelf::new();
    let words =
        |from: usize, to: usize| (from..to).map(|at| format!("x{at}kost")).collect::<Vec<_>>().join(" ");
    shelf.save("many", page("Many", &words(100, 100 + PARTS)));
    shelf.save("long", page("Long", "averyveryverylongkostword"));
    shelf.save("begins", page("Begins", "kostbar"));
    let (mut index, _) = shelf.fresh(500);
    let (found, complete) = look(&index, "kost");
    assert!(!complete);
    assert_eq!(found, ["begins", "many"], "the longest word is the one that is left out");
    // The words of before are in no page any more, so they take no place.
    shelf.save("many", page("Many", &words(100, 100 + PARTS - 1)));
    fill(&mut index, &shelf, 500);
    assert_eq!(finds(&index, "kost"), ["begins", "long", "many"]);
}

/// Scenario: page-search: There is only a sign
/// Scenario: page-search: One word is missing
#[test]
fn nothing_is_asked_and_nothing_is_found() {
    let shelf = Shelf::new();
    shelf.save("teas/ash", page("Ash", "green leaf"));
    let (index, _) = shelf.fresh(500);
    for asked in ["", " ", "+", "🍵", "green bark", "\"", "OR", "title:ash NEAR"] {
        assert_eq!(finds(&index, asked), Vec::<String>::new(), "{asked}");
    }
}

/// Scenario: page-search: A page loses a word
/// Scenario: page-search: A page comes back from the trash
/// Scenario: saved-index: A draft waits
#[test]
fn only_what_a_list_shows_is_found_and_counted() {
    let shelf = Shelf::new();
    let mut thrown = page("Tea", "rareword");
    thrown.value["_artifact"]["trashed"] = true.into();
    let mut wrong = page("Tea", "rareword");
    wrong.status = Status::Wrong;
    shelf.save("teas/ash", page("Tea", "rareword"));
    shelf.save("sys/drafts/may/1", page("Tea", "rareword"));
    shelf.save("teas/wrong", wrong);
    shelf.save("teas/value", Fact::new("rareword", Kind::Asserted, Status::Proposed));
    let (mut index, _) = shelf.fresh(500);
    for asked in ["rareword", "rarewor", "arewo", "tea"] {
        assert_eq!(finds(&index, asked), ["teas/ash"], "{asked}");
    }
    shelf.save("teas/ash", thrown);
    fill(&mut index, &shelf, 500);
    assert_eq!(finds(&index, "rareword"), Vec::<String>::new());
    shelf.save("teas/ash", page("Tea", "rareword again"));
    fill(&mut index, &shelf, 500);
    assert_eq!(finds(&index, "rareword"), ["teas/ash"]);
    shelf.save("teas/ash", page("Tea", "again"));
    fill(&mut index, &shelf, 500);
    assert_eq!((finds(&index, "rareword"), finds(&index, "arewo")), (vec![], vec![]));
}

#[test]
fn a_part_goes_on_where_the_last_one_ended() {
    let shelf = Shelf::new();
    for at in 0..25 {
        shelf.save(&format!("p{at:02}"), page(["Tea", "Green tea", "Oak"][at % 3], "tea"));
        if at % 4 == 0 {
            shelf.decide(&format!("p{at:02}"), Act::Approve);
        }
    }
    let (index, _) = shelf.fresh(500);
    let asked = Asked::read("tea");
    let (all, mut parts, mut after) = (finds(&index, "tea"), Vec::new(), None);
    loop {
        let found = index.search(&asked, after.as_ref(), 4).unwrap();
        assert_eq!(found.total, 25);
        let Some(last) = found.hits.last() else { break };
        assert!(parts.len() < 25, "it does not end: {parts:?}");
        after = Some(last.rank.clone());
        parts.extend(found.hits.iter().map(|hit| hit.rank.key.to_string()));
    }
    assert_eq!(parts, all);
}

/// Scenario: page-search: Someone types without accents
/// Scenario: page-search: Two signs in a sentence
#[test]
fn the_line_with_the_most_words_is_shown() {
    let text = "# Teas\n\n- green\n- a leaf of Đà Nẵng tea, green\n東京都の会議室\n";
    let line = |asked: &str| line_with(text, &Asked::read(asked));
    assert_eq!(line("green").as_deref(), Some("green"));
    assert_eq!(line("green da").as_deref(), Some("a leaf of Đà Nẵng tea, green"));
    assert_eq!(line("eaf").as_deref(), Some("a leaf of Đà Nẵng tea, green"), "a part of a word");
    assert_eq!(line("会議").as_deref(), Some("東京都の会議室"));
    assert_eq!((line("議会"), line("ea"), line("+")), (None, None, None));
    let long = format!("tea {}", "ä".repeat(300));
    let cut = line_with(&long, &Asked::read("tea")).unwrap();
    assert_eq!((cut.chars().count(), cut.chars().last()), (201, Some('…')));
}

/// What a page says: title, address and text, and whether its approval holds.
type Said = BTreeMap<String, ([String; 3], bool)>;

/// The same without an index: each page is read, one after the other.
fn by_hand(pages: &Said, asked: &str) -> Vec<String> {
    let words = Asked::read(asked).words;
    let mut found = Vec::new();
    for (name, (says, holds)) in pages.iter().filter(|_| !words.is_empty()) {
        let says = says.each_ref().map(|says| cut(says));
        let has = |most: usize| words.iter().all(|word| says[..most].iter().any(|says| word.is_in(says)));
        if let Some(rank) = (1..=3).find(|most| has(*most)) {
            found.push((rank, !holds, factkeep_app::plain(&pages[name].0[0]), name.clone()));
        }
    }
    found.sort();
    found.into_iter().map(|(.., name)| name).collect()
}

/// Scenario: saved-index: Someone deletes the file
#[test]
fn every_search_finds_what_reading_each_page_finds() {
    let seed = u64::from_str_radix(&random().unwrap()[..15], 16).unwrap();
    let mut state = seed;
    let mut below = |most: usize| {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(state >> 33).unwrap() % most
    };
    let words = [
        "green",
        "Evergreen",
        "greenhouse",
        "tea",
        "Steam",
        "Reisekosten",
        "Kosten",
        "đường",
        "Đà",
        "ango",
        "mango",
        "会議",
        "東京都の会議室",
        "手机",
        "iPhone手机",
        "чай",
        "भाषा",
        "C++",
        "a",
        "an",
    ];
    let shelf = Shelf::new();
    let mut index = open(&shelf.folder, &shelf);
    let mut pages = Said::new();
    let some = |most: usize, below: &mut dyn FnMut(usize) -> usize| {
        (0..below(most)).map(|_| words[below(words.len())]).collect::<Vec<_>>().join(" ")
    };
    for _ in 0..250 {
        let name = format!("{}/p{}", ["teas", "green", "a"][below(3)], below(30));
        if below(6) == 0 && pages.contains_key(&name) {
            shelf.decide(&name, Act::Approve);
            pages.get_mut(&name).unwrap().1 = true;
        } else {
            let (title, text) = (format!("T {}", some(3, &mut below)), some(6, &mut below));
            let says = [title.clone(), name.clone(), text.clone()];
            if pages.get(&name).is_none_or(|(before, _)| *before != says) {
                shelf.save(&name, page(&title, &text));
                pages.insert(name, (says, false));
            }
        }
        if below(5) == 0 {
            fill(&mut index, &shelf, 1 + below(9));
        }
    }
    fill(&mut index, &shelf, 500);
    let (anew, _) = shelf.fresh(500);
    let mut count = 0;
    for _ in 0..300 {
        let mut asked = some(4, &mut below);
        // A piece of it, so that parts of words are asked for too.
        let signs: Vec<char> = asked.chars().collect();
        if below(2) == 0 && !signs.is_empty() {
            let from = below(signs.len());
            asked = signs[from..(from + 1 + below(6)).min(signs.len())].iter().collect();
        }
        let expected = by_hand(&pages, &asked);
        count += usize::from(!expected.is_empty());
        assert_eq!(finds(&index, &asked), expected, "seed {seed}: `{asked}`");
        assert_eq!(finds(&anew, &asked), expected, "seed {seed}: `{asked}`, built anew");
    }
    assert!(count > 60, "seed {seed}: only {count} searches found something");
}

#[test]
fn a_word_is_in_a_text_as_the_search_says() {
    let is_in = |word: Word, text: &str| word.is_in(&cut(text));
    let start = |word: &str| Word::Start(word.into());
    assert!(is_in(start("kosten"), "Die Reisekosten") && is_in(start("re"), "Die Reisekosten"));
    assert!(!is_in(start("ei"), "Die Reisekosten"));
    assert!(is_in(Word::Row("会 議".into()), "東京の会議室") && !is_in(Word::Row("議 会".into()), "会議"));
    assert!(!is_in(Word::Row("会 議".into()), "会。議"));
}
