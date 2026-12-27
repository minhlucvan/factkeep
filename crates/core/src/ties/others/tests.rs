use serde_json::json;

use super::*;

const TO: &str = "../products/milk#price";

fn described() -> Vec<Property> {
    serde_json::from_value(json!([
        {"id": "p-1", "name": "Price", "field": "price", "was": ["cost"], "type": "number", "unit": "EUR"},
        {"id": "p-2", "field": "state", "type": "status", "choices": [
            {"id": "c-1", "word": "Open"}, {"id": "c-2", "word": "Finished", "was": ["Done"]}]},
        {"id": "p-3", "field": "next", "type": "date"},
    ]))
    .unwrap()
}

/// Milk with these fields in its approved version 2, and in version 3 that waits.
fn with_milk<T>(approved: Option<&str>, proposed: Option<&str>, look: impl Fn(&Other) -> T) -> T {
    let page = |front: &str| format!("---\n{front}\n---\n\nMilk.\n");
    let (approved, proposed) = (approved.map(page), proposed.map(page));
    look(&Other {
        name: "Milk",
        properties: &described(),
        approved: approved.as_deref().map(|text| (Version(2), text)),
        proposed: proposed.as_deref().map(|text| (Version(3), text)),
    })
}

fn told(text: &str, approved: Option<&str>, proposed: Option<&str>) -> Vec<TieThere> {
    with_milk(approved, proposed, |milk| {
        ties_there(text, &|to| to.starts_with("../products/milk").then_some(*milk))
    })
}

fn shown(held: &str, version: u64, is_approved: bool) -> Shown {
    Shown { held: held.into(), version: Version(version), is_approved }
}

/// Scenario: ties: The price of another page changes
#[test]
fn the_words_are_compared_with_the_other_page() {
    let text = "We pay [1.50](../products/milk#price), **[1,50 EUR](../products/milk.md#cost)** and [1.60](../products/milk#price), \
                or [1.50](#price), [1.50](https://example.com/milk#price), `[1.50](../products/milk#price)`.\n\n- [1.50](../products/milk#price)\n";
    let all = told(text, Some("price: 1.60"), None);
    let judged: Vec<_> = all.iter().map(|tie| (tie.says.as_str(), tie.judged)).collect();
    use Judged::{Agrees, Differs};
    assert_eq!(judged, [("1.50", Differs), ("1,50 EUR", Differs), ("1.60", Agrees), ("1.50", Differs)]);
    assert!(all.iter().all(|tie| tie.shown == shown("1.60", 2, true)));
    assert_eq!(
        differing(&all),
        [
            "the text says `1.50` twice, and `Price` of the page `Milk` says `1.60`",
            "the text says `1,50 EUR`, and `Price` of the page `Milk` says `1.60`",
        ]
    );
}

/// Scenario: ties: The new value is only proposed
#[test]
fn a_proposed_value_is_never_the_one_that_is_shown() {
    let text = "It costs [1.50](../products/milk#price).";
    let agrees = &told(text, Some("price: 1.50"), Some("price: 1.70"))[0];
    assert_eq!((&agrees.shown, agrees.judged), (&shown("1.50", 2, true), Judged::Agrees));
    assert_eq!(agrees.proposed.as_deref(), Some("1.70"));
    let differs = told(text, Some("price: 1.60"), Some("price: 1.70"));
    assert_eq!(
        differing(&differs),
        ["the text says `1.50`, and `Price` of the page `Milk` says `1.60`; `1.70` is proposed"]
    );
    // A page that took the proposed value too early does not agree.
    let early = &told("[1.70](../products/milk#price)", Some("price: 1.50"), Some("price: 1.70"))[0];
    assert_eq!((early.shown.held.as_str(), early.judged), ("1.50", Judged::Differs));
    // The same value in another writing is no news, and neither is one from before the last yes.
    assert_eq!(told(text, Some("price: 1.50"), Some("price: 1.5"))[0].proposed, None);
    let old = with_milk(Some("price: 1.50"), Some("price: 1.70"), |milk| {
        let old = Other { approved: milk.approved.map(|(_, text)| (Version(4), text)), ..*milk };
        ties_there(text, &|_| Some(old))
    });
    assert_eq!(old[0].proposed, None);
}

/// Scenario: ties: Nobody approved the other page
#[test]
fn a_value_that_nobody_approved_says_so() {
    let text = "It costs [1.50](../products/milk#price).";
    // In the second case the approved version has no price yet.
    for approved in [None, Some("state: Open")] {
        let all = told(text, approved, Some("price: 1.70"));
        assert_eq!((&all[0].shown, &all[0].proposed), (&shown("1.70", 3, false), &None));
        assert_eq!(
            differing(&all),
            ["the text says `1.50`, and `Price` of the page `Milk` says `1.70`, and nobody approved it"]
        );
        assert!(!told("[1.70](../products/milk#price)", approved, Some("price: 1.70"))[0].shown.is_approved);
    }
}

/// Scenario: ties: A reader may not see the other page
#[test]
fn what_nobody_may_know_is_the_same_as_what_never_was() {
    let text = "It costs [1.50](../products/milk#price), [1.70](../pay/ana#salary).";
    assert_eq!(ties_there(text, &|_| None), []);
    for (front, link) in [
        ("price: 1.50\ncost: 1.60", "[1.50](../products/milk#price)"),
        ("price:", "[1.50](../products/milk#price)"),
        ("price: 1.50", "[see the prices](../products/milk#price)"),
        ("price: 1.50", "[1.50](../products/milk#nothing)"),
        ("price: 1.50", "[1.50](../products/milk)"),
        ("price: 1.50", "[1.50 USD](../products/milk#price)"),
        ("state: Open", "[the state](../products/milk#state)"),
    ] {
        assert_eq!(told(link, Some(front), None), [], "{front}: {link}");
    }
}

/// Whatever the caller finds, these lead to no page of the space.
#[test]
fn a_link_out_of_the_space_is_no_tie() {
    for to in [
        "https://example.com/milk#price",
        "//example.com/milk#price",
        "mailto:ann#price",
        "#price",
        "../milk",
    ] {
        let all = with_milk(Some("price: 1.50"), None, |milk| {
            ties_there(&format!("[1.60]({to})"), &|_| Some(*milk))
        });
        assert_eq!(all, [], "{to}");
    }
}

fn take(
    text: &str,
    says: &str,
    seen: &Shown,
    approved: Option<&str>,
    proposed: Option<&str>,
) -> Result<String, Untaken> {
    with_milk(approved, proposed, |milk| taken(text, TO, says, seen, milk))
}

/// Scenario: ties: A person takes the new value
#[test]
fn only_the_places_that_said_the_same_change() {
    let text = "---\nprice: 1.50\n---\nWe pay [1.50](../products/milk#price) or [1,50](../products/milk#price).\r\n\
                - **[1.50](../products/milk#price \"x\")**, [1.50](#price), [1.50](../products/tea#price), 1.50\n";
    let made = take(text, "1.50", &shown("1.60", 2, true), Some("price: 1.60"), None).unwrap();
    assert_eq!(made, text.replace("[1.50](../products/milk", "[1.60](../products/milk"));
    let made = take(text, "1,50", &shown("1.60", 2, true), Some("price: 1.60"), None).unwrap();
    assert_eq!(made, text.replace("[1,50]", "[1,60]"), "in the writing of the words");
    // A new proposal changes nothing of what they saw, and what nobody approved can be taken too.
    assert!(take(text, "1.50", &shown("1.60", 2, true), Some("price: 1.60"), Some("price: 1.70")).is_ok());
    assert!(
        take(text, "1.50", &shown("1.70", 3, false), None, Some("price: 1.70")).unwrap().contains("[1.70]")
    );
    assert_eq!(take(text, "1.50", &shown("1.5", 2, true), Some("price: 1.5"), None).unwrap(), text);
    let link = |words: &str, place: &str| format!("[{words}](../products/milk#{place})");
    for (place, says, front, held, wanted) in [
        ("price", "1.50 EUR", "price: 1.60", "1.60", "1.60 EUR"),
        ("price", "1.500,00", "price: 1600", "1600", "1.600,00"),
        ("next", "2026-04-11", "next: 2026-05-02 14:30", "2026-05-02 14:30", "2026-05-02"),
        ("state", "Open", "state: Finished", "Finished", "Finished"),
    ] {
        let to = format!("../products/milk#{place}");
        let made = with_milk(Some(front), None, |milk| {
            taken(&link(says, place), &to, says, &shown(held, 2, true), milk)
        });
        assert_eq!(made, Ok(link(wanted, place)));
    }
}

/// Scenario: ties: The other page changed before the press
#[test]
fn nothing_is_taken_that_the_person_did_not_see() {
    let text = "[1.50](../products/milk#price)";
    let now = shown("1.65", 2, true);
    for seen in
        [shown("1.60", 1, true), shown("1.65", 1, true), shown("1.65", 2, false), shown("1.60", 2, true)]
    {
        let refused = take(text, "1.50", &seen, Some("price: 1.65"), None).unwrap_err();
        assert_eq!(refused, Untaken::Changed(now.clone()), "{seen:?}");
        assert!(refused.to_string().contains("it says `1.65` now."), "{refused}");
    }
    assert_eq!(take(text, "1.55", &now, Some("price: 1.65"), None), Err(Untaken::Gone));
    assert_eq!(take(text, "1.50", &now, Some("state: Open"), None), Err(Untaken::Gone));
}

#[test]
fn nothing_is_written_that_could_mean_something_else() {
    for (says, front, held) in [
        // It can be 1500 or one and a half.
        ("1.500", "price: 1.60", "1.60"),
        ("40", "price: 40.5", "40.5"),
        ("1\\.50", "price: 1.60", "1.60"),
        ("1.50", "price: cheap", "cheap"),
    ] {
        let text = format!("[{says}](../products/milk#price)");
        let refused = take(&text, &says.replace('\\', ""), &shown(held, 2, true), Some(front), None);
        assert_eq!(refused, Err(Untaken::ByHand(held.into())), "{says}");
    }
}
