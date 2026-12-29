use serde_json::json;

use super::*;

fn described() -> Vec<Property> {
    serde_json::from_value(json!([
        {"id": "p-1", "name": "Price", "field": "price", "was": ["cost"], "type": "number", "unit": "EUR"},
        {"id": "p-2", "field": "state", "type": "status", "choices": [
            {"id": "c-1", "word": "Open"}, {"id": "c-2", "word": "Finished", "was": ["Done"]}]},
        {"id": "p-3", "field": "next delivery", "type": "date"},
        {"id": "p-4", "field": "grower", "type": "page"},
        {"id": "p-5", "field": "old", "removed": true},
    ]))
    .unwrap()
}

fn page(front: &str, body: &str) -> String {
    format!("---\n{front}\n---\n\n{body}\n")
}

/// Each tie of a page with what is said about it.
fn told(front: &str, body: &str) -> Vec<(String, Judged)> {
    ties(&page(front, body), &described()).into_iter().map(|tie| (tie.says, tie.judged)).collect()
}

fn one(word: &str) -> FieldValue {
    FieldValue::One(word.into())
}

/// The body after a change of the price from 1.50.
fn priced(body: &str, new: &str) -> (String, Vec<String>) {
    let text = page("price: 1.50", body);
    let made = with_tied_field(&text, "price", &one(new), &described()).unwrap();
    let body = made.text.strip_prefix(&format!("---\nprice: {new}\n---\n\n")).unwrap();
    (body.trim_end().to_owned(), made.left)
}

/// Scenario: ties: The text says something else
#[test]
fn a_tie_is_read_wherever_words_are_read() {
    let body = "# Now [1.50](#price)\n\nIt is [1.50](#price) and `[1.50](#price)`.\n\n- a\n  - **[1.50](#price)**\n\n\
                | a | b |\n| --- | --- |\n| x | [1.50](#price) |\n\n> [**1.50**](#cost)\n\n```\n[1.50](#price)\n```\n";
    let text = page("price: 1.60", body);
    let all = ties(&text, &described());
    assert_eq!(all.len(), 5, "{all:?}");
    for tie in &all {
        assert_eq!((tie.name.as_str(), tie.judged), ("Price", Judged::Differs));
        assert_eq!(&text[tie.at.clone().unwrap()], "1.50");
    }
    let said: Vec<String> = disagreements(&all).iter().map(ToString::to_string).collect();
    assert_eq!(
        said,
        ["the text says `1.50` 5 times, and the property `Price` says `1.60`: change one of them"]
    );
    assert_eq!(disagreements(&ties(&page("price: 1.50", body), &described())), []);
}

/// Scenario: ties: Words that nobody can read for sure
#[test]
fn only_what_can_be_read_is_judged() {
    use Judged::{Agrees, Differs, Unsure};
    for (front, link, wanted) in [
        ("price: 1.50", "[1,50 EUR](#price)", Agrees),
        ("price: 1.50", "[EUR 1.60](#price)", Differs),
        ("price: 1.50", "[1.50 USD](#price)", Unsure),
        ("price: 5", "[about 5](#price)", Unsure),
        ("price: cheap", "[1.50](#price)", Unsure),
        ("cost: 1.50", "[1.60](#price)", Differs),
        ("next delivery: 2026-04-11", "[2026-04-11](#next%20delivery)", Agrees),
        ("next delivery: 2026-04-11", "[2026-04-12](#next%20delivery)", Differs),
        ("next delivery: 2026-04-11 14:30", "[2026-04-11](#next%20delivery)", Agrees),
        ("next delivery: 2026-04-11", "[11 April](#next%20delivery)", Unsure),
        ("next delivery: 2026-04-11", "[04/11/2026](#next%20delivery)", Unsure),
        ("next delivery: soon", "[2026-04-11](#next%20delivery)", Unsure),
        ("state: Done", "[Finished](#state)", Agrees),
        ("state: Done", "[Open](#state)", Differs),
        ("state: Done", "[almost done](#state)", Unsure),
        ("grower: \"[[farms/Ito]]\"", "[farms/Ito](#grower)", Agrees),
        ("shelf: b", "[b](#shelf)", Agrees),
        ("shelf: b", "[c](#shelf)", Differs),
        ("weight: 1.50", "[1,50](#weight)", Agrees),
    ] {
        let found = told(front, &format!("It is {link}."));
        assert_eq!(found.iter().map(|(_, judged)| *judged).collect::<Vec<_>>(), [wanted], "{front}: {link}");
    }
}

#[test]
fn what_is_no_tie_yet() {
    for (front, body) in [
        ("price: 1.50", "[1.50](#Price)"),
        ("price: 1.50", "[1.50](other#price)"),
        ("price: 1.50", "[1.50](#nothing)"),
        ("price: 1.50", "[`1.50`](#price)"),
        ("price: 1.50", "[1.50`x`](#price)"),
        ("price: 1.50", "![1.50](#price)"),
        // The cell too many makes the whole table one that is only shown as it is written.
        ("price: 1.50", "| a |\n| - |\n| [1.50](#price) | [1.50](#price) |"),
        ("price: 1.50", "\\[1.50](#price)"),
        ("price: 1.50", "[](#price)"),
        ("price:", "[1.50](#price)"),
        ("state: Open", "[1.50](#price)"),
        ("old: 1.50", "[1.60](#old)"),
        ("price: 1.50\ncost: 1.60", "[1.70](#price)"),
        ("price: 1.50", "[1.50](#)"),
    ] {
        assert_eq!(told(front, body), [], "{front}: {body}");
    }
    assert_eq!(told("price: 1.50\ncost: 1.50", "[1.70](#price)").len(), 1, "both fields say the same");
    assert_eq!(ties("[1.50](#price)", &described()), [], "no front matter");
}

/// Scenario: ties: A heading has the same name
#[test]
fn a_heading_takes_the_link_and_a_value_is_still_a_tie() {
    let body = "# Price\n\n[see the prices](#price) and [1.50](#price)";
    let (made, left) = priced(body, "1.80");
    assert_eq!(made, body.replace("1.50", "1.80"));
    assert_eq!(left, [""; 0], "the link to the heading is no tie");
    let (_, left) = priced("# Price <!-- tab -->\n\n[see the prices](#price)", "1.80");
    assert_eq!(left, [""; 0], "a heading that is a tab has the same name");
    let (_, left) = priced("[see the prices](#price) and [1.50](#price)", "1.80");
    assert_eq!(left, ["see the prices"], "without the heading it leads nowhere else");
    let grower = "# Grower\n\n[farms/Ito](#grower), [the grower](#grower)";
    assert_eq!(told("grower: \"[[farms/Ito]]\"", grower), [("farms/Ito".into(), Judged::Agrees)]);
}

/// Scenario: ties: A price changes
/// Scenario: ties: Nobody can know how to write it
#[test]
fn one_change_changes_both() {
    let body = "It costs [1,50](#price), or **[1.5](#cost)** and [1.50 EUR](#price).\nThat is [about two](#price), not [1.60](#price) \
                or [1.50](#other), `[1.50](#price)` or 1.50.";
    let (made, left) = priced(body, "1.80");
    let wanted = "It costs [1,80](#price), or **[1.8](#cost)** and [1.80 EUR](#price).\nThat is [about two](#price), not [1.60](#price) \
                  or [1.50](#other), `[1.50](#price)` or 1.50.";
    assert_eq!(made, wanted);
    assert_eq!(left, ["about two", "1.60"]);
    assert_eq!(
        priced("[1.50](#price), [2](#price), [about two](#price)", "soon").1,
        ["1.50", "2", "about two"]
    );

    let forty = page("price: 40", "[40](#price) and [40 EUR](#price)");
    let made = with_tied_field(&forty, "price", &one("40.5"), &described()).unwrap();
    assert_eq!(
        (made.text, made.left),
        (forty.replacen(": 40", ": 40.5", 1), vec!["40".into(), "40 EUR".into()])
    );
}

#[test]
fn the_change_follows_in_every_kind_and_no_further_than_it_is_sure() {
    let change = |front: &str, body: &str, name: &str, held: &FieldValue| {
        let made = with_tied_field(&page(front, body), name, held, &described()).unwrap();
        let body = made.text.rsplit("---\n\n").next().unwrap().trim_end().to_owned();
        (body, made.left)
    };
    let state = change("state: Done", "[Finished](#state), [Open](#state)", "state", &one("Open"));
    assert_eq!(state, ("[Open](#state), [Open](#state)".into(), vec!["Open".into()]));
    let day = change(
        "next delivery: 2026-04-11",
        "[2026-04-11](#next%20delivery)",
        "next delivery",
        &one("2026-05-02"),
    );
    assert_eq!(day, ("[2026-05-02](#next%20delivery)".into(), vec![]));
    let grower =
        change("grower: \"[[farms/Ito]]\"", "[farms/Ito](#grower)", "grower", &one("[[farms/Sato]]"));
    assert_eq!(grower, ("[farms/Sato](#grower)".into(), vec![]));
    // Markdown would read something else out of these.
    for odd in ["a*b*", "a](x)", "<b>", "`c`", "[x]"] {
        let shelf = change("shelf: b", "[b](#shelf)", "shelf", &one(odd));
        assert_eq!(shelf, ("[b](#shelf)".into(), vec!["b".into()]), "{odd}");
    }
    let gone = change("price: 1.50", "[1.50](#price)", "price", &FieldValue::Nothing);
    assert_eq!(gone, ("[1.50](#price)".into(), vec!["1.50".into()]));
    // The words are not written as they read, so nobody touches them.
    let odd = change("price: 1.50", "[1\\.50](#price)", "price", &one("1.80"));
    assert_eq!(odd, ("[1\\.50](#price)".into(), vec!["1.50".into()]));
    let first = change("colour: red", "[1.50](#price)", "price", &one("1.50"));
    assert_eq!(first, ("[1.50](#price)".into(), vec![]), "it was no tie before");
    // The other field of the property still says the old value, so nothing is clear any more.
    let both = change("price: 1.50\ncost: 1.50", "[1.50](#price)", "price", &one("1.80"));
    assert_eq!(both, ("[1.50](#price)".into(), vec!["1.50".into()]));
}

#[test]
fn a_part_that_nobody_can_read_is_counted() {
    let body = "<div>\n[1.50](#price)\n</div>\n\n<p><a href=\"#price\">1.50</a></p>\n\n<p>other</p>\n\n[1.50](#price)";
    let made = with_tied_field(&page("price: 1.50", body), "price", &one("1.80"), &described()).unwrap();
    assert_eq!(made.unread, 2);
    assert!(
        made.text.ends_with("[1.80](#price)\n") && made.text.matches("1.50").count() == 2,
        "{}",
        made.text
    );
    let same = with_tied_field(&page("price: 1.50", body), "price", &one("1.50"), &described()).unwrap();
    assert_eq!((same.text, same.unread), (page("price: 1.50", body), 0));
}

#[test]
fn a_page_of_another_system_stays_as_it_is() {
    let text = "\u{feff}---\r\nprice: 1.50 # net\r\n---\r\n\r\nIt is [1.50](#price).\r\n";
    let made = with_tied_field(text, "price", &one("1.80"), &described()).unwrap();
    assert_eq!(made.text, text.replace("1.50", "1.80"));
}

struct Dice(u64);

impl Dice {
    fn below(&mut self, most: usize) -> usize {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        usize::try_from((self.0 >> 33) % most as u64).unwrap()
    }
}

/// Scenario: ties: Random numbers
#[test]
fn random_pages_change_only_in_their_ties() {
    let pieces = [
        "[1.50](#price)",
        "[1,50](#cost)",
        "**[1.5](#price)**",
        "[1.50 EUR](#price)",
        "[1.60](#price)",
        "[about](#price)",
        "`[1.50](#price)`",
        "[1.50](#state)",
        "[a](b)",
        "[[Tea]]",
        "1.50",
        "*",
        "**",
        "_",
        "`",
        "<b>",
        "</b>",
        "\\",
        "|",
        "~~",
        "[",
        "](#price)",
        "\n",
        "\n\n",
        "\n- ",
        "\n> ",
        "\n# Price\n",
        "\n\n| a | b |\n| - | - |\n| ",
        "\n```\n",
        "\n<div>\n",
        "ế",
        " ",
    ];
    let mut dice = Dice(5);
    let mut followed = 0;
    for _ in 0..6_000 {
        let body: String =
            (0..dice.below(14)).map(|_| [pieces[dice.below(pieces.len())], " "].concat()).collect();
        let text = page("price: 1.50\nstate: Open", &body);
        let made = with_tied_field(&text, "price", &one("1.80"), &described()).unwrap();
        // Read as a program that knows nothing of ties: only these words differ, and each stands in a link.
        let (mut old, mut new) = (text.as_str(), made.text.as_str());
        while let Some(at) = old.bytes().zip(new.bytes()).position(|(one, two)| one != two) {
            assert_eq!((&old[at..=at], &new[at..=at]), ("5", "8"), "{text}\n{}", made.text);
            (old, new) = (&old[at + 1..], &new[at + 1..]);
        }
        // `1.50` can only become `1.80`, and `1.5` only `1.8`.
        assert_eq!(text.len(), made.text.len());
        let (before, after) = (ties(&text, &described()), ties(&made.text, &described()));
        assert_eq!(before.len(), after.len(), "{text}\n{}", made.text);
        for (one, two) in before.iter().zip(&after) {
            if one.name == "Price" && one.judged == Judged::Agrees {
                assert_eq!(two.judged, Judged::Agrees, "{text}\n{}", made.text);
                followed += 1;
            } else {
                assert_eq!(one.says, two.says);
            }
        }
    }
    assert!(followed > 2_000, "{followed}");
}
