use super::*;

use super::written::{Dice, PIECES, page};

/// The pages that people wrote for this repository are tried in `crates/review/tests/pages_stay.rs`.
fn pages() -> Vec<String> {
    let mut dice = Dice(0x5eed_1234_5678_9abc);
    (0..5_000).map(|_| page(&mut dice)).collect()
}

fn untouched(text: &str) -> Vec<Left> {
    (0..parts(text).len()).map(Left::Same).collect()
}

#[test]
fn parts_leave_out_nothing_but_empty_lines() {
    for text in pages() {
        let mut end = 0;
        for part in parts(&text) {
            let gap = text.get(end..part.at.start).unwrap_or_else(|| panic!("parts overlap in {text:?}"));
            assert!(
                gap.trim_matches(['\u{feff}', ' ', '\t', '\r', '\n']).is_empty(),
                "{gap:?} is lost in {text:?}"
            );
            end = part.at.end;
        }
        assert!(
            text[end..].trim_matches(['\u{feff}', ' ', '\t', '\r', '\n']).is_empty(),
            "the end of {text:?}"
        );
    }
}

#[test]
fn a_page_that_nobody_changed_is_the_same_byte_for_byte() {
    for text in pages() {
        assert_eq!(saved(&text, &untouched(&text)).unwrap(), text);
        // Also if an editor sends everything back as if it were new.
        let all: Vec<Left> = parts(&text)
            .into_iter()
            .enumerate()
            .map(|(number, part)| Left::New(Some(number), part.kind))
            .collect();
        assert_eq!(saved(&text, &all).unwrap(), text);
    }
}

/// Every line of words in a part.
fn lines<'a>(kind: &'a mut Kind, found: &mut Vec<&'a mut Line>) {
    match kind {
        Kind::Paragraph(line) | Kind::Heading(_, line) => found.push(line),
        Kind::Quote(parts) => parts.iter_mut().for_each(|part| lines(&mut part.kind, found)),
        Kind::List(_, items) => {
            items.iter_mut().flat_map(|item| &mut item.parts).for_each(|part| lines(&mut part.kind, found));
        }
        Kind::Table(_, rows) => rows.iter_mut().for_each(|row| found.extend(row.cells.iter_mut())),
        _ => {}
    }
}

const TYPED: &[&str] = &[
    "new words",
    "2 * 3 * 4",
    "*not strong*",
    "# no heading",
    "- no item",
    "1. no number",
    "a | b",
    "[no](link)",
    "<b>",
    "&amp;",
    "back\\slash",
    "`tick",
    "[[A page]]",
    "~~~",
    "---",
    "snake_case_name",
    "[ ] no box",
    "=",
    "\u{201e}Tee\u{201c}",
];

/// What a reader sees, told without the code under test: the kind of each part, its words and how they look.
fn seen(kind: &Kind) -> String {
    let line = |line: &Line| {
        // With other words before it, the mark of a box is words. Whether one is a box, `a_box_says_what_it_is` asks.
        let word = |word: &Word| match &word.says {
            Says::Text(text) | Says::AsIs(text)
                if matches!(word.says, Says::Text(_)) || text.starts_with("[!") =>
            {
                text.chars()
                    .filter(|c| !c.is_whitespace())
                    .map(|c| {
                        format!(
                            "{c}{}{}{}",
                            u8::from(word.look.strong),
                            u8::from(word.look.emphasis),
                            u8::from(word.look.struck)
                        )
                    })
                    .collect()
            }
            Says::Wrap => String::new(),
            other => format!("{other:?}"),
        };
        line.words.iter().map(word).collect::<String>()
    };
    let inside = |parts: &[Part]| parts.iter().map(|part| seen(&part.kind)).collect::<String>();
    match kind {
        Kind::Paragraph(words) => format!("(p {})", line(words)),
        Kind::Heading(level, words) => format!("(h{level} {})", line(words)),
        Kind::Quote(parts) => format!("(q {})", inside(parts)),
        Kind::List(first, items) => {
            let items = items.iter().map(|item| format!("({:?} {})", item.done, inside(&item.parts)));
            format!("(l{first:?} {})", items.collect::<String>())
        }
        Kind::Table(sides, rows) => {
            let rows = rows
                .iter()
                .map(|row| row.cells.iter().map(|cell| line(cell) + "|").collect::<String>() + "/");
            format!("(t{sides:?} {})", rows.collect::<String>())
        }
        other => format!("{other:?}"),
    }
}

fn word(dice: &mut Dice) -> Word {
    let mut look = Look::default();
    match dice.below(8) {
        0 => look.strong = true,
        1 => look.emphasis = true,
        2 => look.struck = true,
        3 => look.link = Some(("https://example.com/a (b)".into(), "say \"so\"".into())),
        _ => {}
    }
    let text = dice.of(TYPED).to_owned();
    Word { says: if dice.below(8) == 0 { Says::Code(text) } else { Says::Text(text) }, look }
}

/// Does to a part what a person can do in an editor.
fn change(kind: &mut Kind, dice: &mut Dice) -> bool {
    let typed = word(dice);
    let blank = Word { says: Says::Text(" ".into()), look: Look::default() };
    let line = Line { at: 0..0, words: vec![typed.clone()] };
    match (dice.below(3), &mut *kind) {
        (0, Kind::List(_, items)) => {
            let at = dice.below(items.len() + 1);
            if at < items.len() && dice.below(2) == 0 {
                items.remove(at);
            } else {
                let parts = vec![Part { at: 0..0, kind: Kind::Paragraph(line) }];
                items.insert(at, Item { at: 0..0, done: [None, Some(true)][dice.below(2)], parts });
            }
            return !items.is_empty();
        }
        (0, Kind::Table(sides, rows)) => {
            let at = 1 + dice.below(rows.len());
            if at < rows.len() && dice.below(2) == 0 {
                rows.remove(at);
            } else {
                rows.insert(at, Row { at: 0..0, cells: vec![line; sides.len()] });
            }
            return true;
        }
        (1, Kind::List(_, items)) => {
            if let Some(done) = items.iter_mut().find_map(|item| item.done.as_mut()) {
                *done = !*done;
                return true;
            }
        }
        _ => {}
    }
    let mut found = Vec::new();
    lines(kind, &mut found);
    if found.is_empty() {
        return false;
    }
    let which = dice.below(found.len());
    let words = &mut found[which].words;
    match dice.below(3) {
        0 => *words = vec![typed],
        1 => words.extend([blank, typed]),
        _ => drop(words.splice(0..0, [typed, blank])),
    }
    true
}

/// Scenario: page-editing: One line is changed
#[test]
fn one_change_leaves_every_other_part_as_it_was() {
    let mut dice = Dice(0x0dd_ba11);
    let (mut changed, mut refused) = (0, Vec::new());
    for text in pages().iter().cycle().take(30_000) {
        let read = parts(text);
        if read.is_empty() {
            continue;
        }
        let which = dice.below(read.len());
        let mut kind = read[which].kind.clone();
        if !change(&mut kind, &mut dice) {
            continue;
        }
        let mut left = untouched(text);
        left[which] = Left::New(Some(which), kind.clone());
        changed += 1;
        let Ok(new) = saved(text, &left) else {
            refused.push(format!("{:?}\n    to {kind:?}", &text[read[which].at.clone()]));
            continue;
        };
        let at = &read[which].at;
        assert!(new.starts_with(text[..at.start].trim_end()), "before {kind:?}\n{text:?}\n{new:?}");
        assert!(new.ends_with(text[at.end..].trim_start()), "after {kind:?}\n{text:?}\n{new:?}");
        let now = parts(&new);
        assert_eq!(now.len(), read.len(), "{text:?}\n{new:?}");
        assert_eq!(seen(&now[which].kind), seen(&kind), "{text:?}\n{new:?}");
    }
    assert!(changed > 15_000, "only {changed} pages were changed");
    let shown: Vec<&str> = refused.iter().take(12).map(|text| text.get(..700).unwrap_or(text)).collect();
    assert!(refused.is_empty(), "{} of {changed} refused:\n{}", refused.len(), shown.join("\n"));
}

#[test]
fn parts_can_be_moved_taken_away_and_added() {
    let mut dice = Dice(0x0ca_fe11);
    let (mut done, mut refused) = (0, Vec::new());
    for text in pages().iter().cycle().take(20_000) {
        let read = parts(text);
        let fields = usize::from(matches!(read.first(), Some(Part { kind: Kind::Front(_), .. })));
        if read.len() < fields + 2 {
            continue;
        }
        let mut left = untouched(text);
        let from = fields + dice.below(read.len() - fields);
        let moved = left.remove(from);
        match dice.below(3) {
            0 => {}
            1 => left.insert(fields + dice.below(left.len() - fields + 1), moved),
            _ => {
                left.insert(from, moved);
                let line = Line { at: 0..0, words: vec![word(&mut dice)] };
                let at = fields + dice.below(left.len() - fields + 1);
                left.insert(at, Left::New(None, Kind::Paragraph(line)));
            }
        }
        done += 1;
        let Ok(new) = saved(text, &left) else {
            refused.push(format!("{left:?} of {text:?}"));
            continue;
        };
        for left in &left {
            let Left::Same(number) = left else { continue };
            // Below an address, `7. seven` is a line of words. In another place it has to be written otherwise.
            let below = number
                .checked_sub(1)
                .is_some_and(|above| matches!(&read[above].kind, Kind::AsIs(text) if text.starts_with('[')));
            if !below && !matches!(read[*number].kind, Kind::List(..) | Kind::Code(..)) {
                assert!(new.contains(&text[read[*number].at.clone()]), "part {number} of {text:?}\n{new:?}");
            }
        }
    }
    let shown: Vec<&str> = refused.iter().take(12).map(|text| text.get(..900).unwrap_or(text)).collect();
    assert!(refused.is_empty(), "{} of {done} refused:\n{}", refused.len(), shown.join("\n"));
}
/// A part that the editor does not know always comes back as it was, so no other test would notice if it knew less.
#[test]
fn only_html_and_addresses_are_unknown() {
    let known = |text: &str| parts(text).iter().all(|part| !matches!(part.kind, Kind::AsIs(_)));
    for piece in PIECES {
        assert_eq!(known(piece), !piece.starts_with(['<']) && !piece.starts_with("[ref]"), "{piece}");
    }
    // The parser drops what stands beyond the last column, here `20`. Nobody would see it, so all is as it is written.
    assert!(!known("| Name | Price |\n|:--|--:|\n| Milk | `1|20` |\n"));
}

fn text(words: &str) -> Vec<Word> {
    vec![Word { says: Says::Text(words.into()), look: Look::default() }]
}

/// Changes the part with this number and gives the new page.
fn after(page: &str, number: usize, change: impl FnOnce(&mut Kind)) -> String {
    let mut kind = parts(page)[number].kind.clone();
    change(&mut kind);
    let mut left = untouched(page);
    left[number] = Left::New(Some(number), kind);
    saved(page, &left).unwrap()
}

#[test]
fn a_person_finds_their_own_way_of_writing_again() {
    let page = "---\nprice:   3.20 # euros\n---\nTea\n===\n\n*   green\n*   black\n    1) strong\n\n|Kind|Price|\n|-|-:|\n|green|3|\n\n<!-- mine -->\n";
    let items = |kind: &mut Kind, change: &dyn Fn(&mut Vec<Item>)| {
        let Kind::List(None, items) = kind else { panic!("{kind:?}") };
        change(items);
    };
    let white = Kind::Paragraph(Line { at: 0..0, words: text("white") });
    let white = Item { at: 0..0, done: None, parts: vec![Part { at: 0..0, kind: white }] };

    assert_eq!(
        after(page, 1, |kind| *kind = Kind::Heading(1, Line { at: 0..0, words: text("Teas") })),
        page.replace("Tea\n===", "Teas\n===")
    );
    assert_eq!(
        after(page, 2, |kind| items(kind, &|items| items.insert(1, white.clone()))),
        page.replace("*   black", "*   white\n*   black")
    );
    assert_eq!(
        after(page, 2, |kind| items(kind, &|items| drop(items.remove(0)))),
        page.replace("*   green\n", "")
    );
    let row = |kind: &mut Kind| {
        let Kind::Table(_, rows) = kind else { panic!("{kind:?}") };
        let cells = ["white", "4 | 5"].map(|cell| Line { at: 0..0, words: text(cell) });
        rows.push(Row { at: 0..0, cells: cells.to_vec() });
    };
    assert_eq!(after(page, 3, row), page.replace("|green|3|", "|green|3|\n| white | 4 \\| 5 |"));
    let cell = |kind: &mut Kind| {
        let Kind::Table(_, rows) = kind else { panic!("{kind:?}") };
        rows[1].cells[1].words = text("3.40");
    };
    assert_eq!(after(page, 3, cell), page.replace("|3|", "|3.40|"));
}

#[test]
fn typed_signs_stay_what_was_typed() {
    let first = |words: &str| {
        after("Tea\n", 0, |kind| *kind = Kind::Paragraph(Line { at: 0..0, words: text(words) }))
    };
    // Nothing is marked that would not mean something else.
    for simple in ["snake_case, 2 * 3 & [[A page]]\n", "3 < 4 > 2 #tag\n"] {
        assert_eq!(first(simple.trim_end()), simple);
    }
    assert_eq!(first("# no heading"), "\\# no heading\n");
    assert_eq!(first("<script>x()</script>"), "\\<script\\>x()\\</script\\>\n");
}

#[test]
fn a_part_that_is_not_there_is_refused() {
    let refused = saved("Tea\n", &[Left::Same(1)]).unwrap_err();
    assert_eq!(refused, Unsaved::NoPart(1));
    assert!(refused.to_string().contains("open the page again"), "{refused}");
}

#[test]
fn an_empty_page_can_be_filled_and_emptied() {
    let tea = Kind::Paragraph(Line { at: 0..0, words: text("Tea") });
    assert_eq!(saved("", &[]).unwrap(), "");
    assert_eq!(saved("\n\n", &[]).unwrap(), "\n\n");
    assert_eq!(saved("", &[Left::New(None, tea)]).unwrap(), "Tea\n");
    assert_eq!(saved("Tea\n", &[]).unwrap(), "");
}

/// Signs in any order, as nobody would write them.
#[test]
fn junk_comes_back_as_it_was() {
    let mut dice = Dice(0x0bad_f00d);
    let signs = [
        "\n", "\n\n", " ", "    ", "\t", "\r\n", "\r", "*", "**", "_", "`", "```", "~~~", "~~", ">", "> ",
        "- ", "1. ", "# ", "|", "|-|", "[", "]", "](", ")", "[a]: b", "<", ">", "<!--", "-->", "<div>", "\\",
        "&amp;", "---", "===", "a", "é", "🍵", "\u{feff}", "\0", "[x] ", "![",
    ];
    for _ in 0..60_000 {
        let text: String = (0..1 + dice.below(24)).map(|_| dice.of(&signs)).collect();
        assert_eq!(saved(&text, &untouched(&text)).as_deref(), Ok(text.as_str()));
        let all = parts(&text).into_iter().enumerate();
        let all: Vec<Left> = all.map(|(number, part)| Left::New(Some(number), part.kind)).collect();
        assert_eq!(saved(&text, &all).as_deref(), Ok(text.as_str()));
    }
}

#[test]
fn a_deep_page_does_not_break_the_reader() {
    for text in [">".repeat(50_000), "- ".repeat(20_000)] {
        assert_eq!(saved(&text, &untouched(&text)).unwrap(), text);
    }
}

/// Code without an end holds the whole rest of the page. It gets an end before something comes after it.
#[test]
fn something_can_come_after_code_without_an_end() {
    let page = "```\none\n\t\n\ntwo\n";
    let more = Kind::Paragraph(Line { at: 0..0, words: text("Tea") });
    let new = saved(page, &[Left::Same(0), Left::New(None, more)]).unwrap();
    assert_eq!(new, "```\none\n\t\n\ntwo\n```\n\nTea\n");
}

#[test]
fn what_markdown_cannot_say_is_refused() {
    let broken = |says| {
        let words = [text("A"), vec![Word { says, look: Look::default() }], text("B")].concat();
        saved(
            "Tea\n\nMilk\n",
            &[Left::Same(0), Left::New(Some(1), Kind::Heading(2, Line { at: 0..0, words }))],
        )
    };
    assert_eq!(broken(Says::Wrap), Err(Unsaved::Unsayable(1)), "a heading has one line");
    let refused = broken(Says::Break).unwrap_err();
    assert!(refused.to_string().contains("part 1 cannot be stored"), "{refused}");
}

#[test]
fn a_list_that_hides_something_is_shown_as_it_is_written() {
    for hidden in ["- a [b]\n\n  [b]: https://example.com\n\n  c", "> a\n>\n> [b]: https://example.com"] {
        assert_eq!(parts(hidden), [Part { at: 0..hidden.len(), kind: Kind::AsIs(hidden.into()) }]);
    }
}

#[test]
fn line_ends_stay_those_of_the_page() {
    let page = "- a\r\n- b\r\n\r\nTea\r\n";
    let new = after(page, 0, |kind| {
        let Kind::List(_, items) = kind else { panic!("{kind:?}") };
        items.push(items[0].clone());
    });
    assert_eq!(new, "- a\r\n- b\r\n- a\r\n\r\nTea\r\n");
    let more = Kind::Code("sh".into(), "one\n\ntwo".into());
    let new = saved(page, &[Left::Same(0), Left::Same(1), Left::New(None, more)]).unwrap();
    assert_eq!(new, format!("{page}\r\n```sh\r\none\r\n\r\ntwo\r\n```\r\n"));
}

#[test]
fn changes_to_different_parts_are_joined() {
    let base = "# Tea\n\nGreen\n\n* one\n* two\n\n_Old_ end\n";
    let join = |mine: &str, theirs: &str| joined(base, mine, theirs).unwrap();
    let (mine, theirs) = (base.replace("Green", "Black"), base.replace("# Tea", "# Teas"));
    assert_eq!(
        join(&mine, &theirs),
        base.replace("Green", "Black").replace("# Tea", "# Teas"),
        "parts side by side"
    );
    let theirs = base.replace("Green\n\n", "") + "\nMore\n";
    assert_eq!(join(&base.replace("* two", "* three"), &theirs), theirs.replace("* two", "* three"));
    // Both added something at the same place. Both stay.
    assert_eq!(
        join(&format!("{base}\nMine\n"), &format!("{base}\nTheirs\n")),
        format!("{base}\nTheirs\n\nMine\n")
    );
    // The same change twice is one.
    assert_eq!(join(&mine, &mine), mine);
    assert_eq!(join(base, &mine), mine);
    assert_eq!(join(&mine, base), mine);
}

#[test]
fn changes_to_the_same_part_are_shown_beside_each_other() {
    let base = "# Tea\n\nGreen\n\nEnd\n";
    let clash =
        |mine: &str, theirs: &str| joined(base, &base.replace("Green", mine), &base.replace("Green", theirs));
    let one =
        |mine: &str, theirs: &str| Clash { before: "Green".into(), mine: mine.into(), theirs: theirs.into() };
    assert_eq!(clash("Black", "White"), Err(vec![one("Black", "White")]));
    assert_eq!(clash("Black", ""), Err(vec![one("Black", "")]), "taken away by the other one");
    // I made one part of two, and the other one changed the second. Both sides show all that would stand there.
    for theirs in ["One\n\nThree", "Three\n\nTwo"] {
        let whole = joined("One\n\nTwo\n", "Both\n", &format!("{theirs}\n"));
        let clash = Clash { before: "One\n\nTwo".into(), mine: "Both".into(), theirs: theirs.into() };
        assert_eq!(whole, Err(vec![clash]));
    }
}

/// Whatever two people do, each word that one of them typed is in the page or in what is shown.
#[test]
fn no_words_are_lost_between_two_people() {
    let mut dice = Dice(0x02_9e0f1e);
    let (mut whole, mut clashes) = (0, 0);
    for base in pages() {
        let mut version = |name: &str| {
            let read = parts(&base);
            let mut left = untouched(&base);
            let typed =
                |number: usize| Kind::Paragraph(Line { at: 0..0, words: text(&format!("{name}{number}")) });
            for number in 0..1 + dice.below(3) {
                let at = dice.below(left.len() + 1);
                if at < read.len().min(left.len()) && dice.below(2) == 0 {
                    left[at] = Left::New(None, typed(number));
                } else {
                    left.insert(at, Left::New(None, typed(number)));
                }
            }
            saved(&base, &left).ok()
        };
        let (Some(mine), Some(theirs)) = (version("mine"), version("theirs")) else { continue };
        let typed = |text: &str, name: &str| -> Vec<String> {
            (0..3).map(|number| format!("{name}{number}")).filter(|word| text.contains(word)).collect()
        };
        let words = [typed(&mine, "mine"), typed(&theirs, "theirs")].concat();
        match joined(&base, &mine, &theirs) {
            Ok(new) => {
                whole += 1;
                words.iter().for_each(|word| {
                    assert!(new.contains(word), "{word} is lost: {base:?}\n{mine:?}\n{theirs:?}\n{new:?}")
                });
            }
            Err(found) => {
                clashes += 1;
                assert!(found.iter().all(|clash| clash.mine != clash.theirs));
            }
        }
    }
    assert!(whole > 1_000 && clashes > 100, "{whole} joined, {clashes} not");
}

#[test]
fn what_is_put_below_a_page_changes_nothing_above_it() {
    for (text, new) in [
        ("Old\n", "Old\n\nNew\n"),
        ("Old", "Old\n\nNew\n"),
        ("Old\n\n\n\n", "Old\n\n\n\nNew\n"),
        ("Old\r\n", "Old\r\n\r\nNew\r\n"),
        ("", "New\n"),
        ("---\na: 1\n---\n", "---\na: 1\n---\n\nNew\n"),
        ("- one\n", "- one\n\nNew\n"),
    ] {
        assert_eq!(below(text, "\nNew\n\n").as_deref(), Some(new), "{text:?}");
    }
    assert_eq!(below("- one\n", "- two").as_deref(), Some("- one\n\n- two\n"), "a list may go on");
    // Here the new words would be code, or a part of a comment, or lead an old link to another place.
    for (text, more) in
        [("```\ncode\n", "New"), ("<!-- mine\n", "New"), ("See [shop]\n", "[shop]: http://evil")]
    {
        assert_eq!(below(text, more), None, "{text:?}");
    }
}

#[test]
fn whatever_is_put_below_any_page_leaves_its_bytes_alone() {
    let mut put = 0;
    for text in pages() {
        for more in ["The shop was **closed**.\n\n- a\n- b", "# Why\n\n| a |\n|---|\n| 1 |"] {
            if let Some(new) = below(&text, more) {
                put += 1;
                assert!(new.starts_with(&text), "{text:?}\n{new:?}");
            }
        }
    }
    assert!(put > 1_000, "only {put}");
}

/// Scenario: page-forms: Words in a box are changed
#[test]
fn a_change_in_a_box_leaves_its_mark_alone() {
    let page = "> [!note] Before you begin\n\n> [!my-own|left]- Hours\n> - 9 to 5\n> - closed\n";
    let new = after(page, 1, |kind| {
        let Kind::Quote(parts) = kind else { panic!("{kind:?}") };
        let Kind::List(_, items) = &mut parts[1].kind else { panic!("{parts:?}") };
        let Kind::Paragraph(line) = &mut items[0].parts[0].kind else { panic!("{items:?}") };
        line.words = text("5 * 3 [now]");
    });
    assert_eq!(new, page.replace("9 to 5", "5 * 3 [now]"));
    // These words can only be written with signs that mark them as plain.
    for (title, wanted) in [("*now*", "\\*now\\*"), ("<b>", "\\<b\\>")] {
        let new = after(page, 0, |kind| {
            let Kind::Quote(parts) = kind else { panic!("{kind:?}") };
            let Kind::Paragraph(line) = &mut parts[0].kind else { panic!("{parts:?}") };
            let last = line.words.last_mut().unwrap();
            last.says = Says::Text(match &last.says {
                Says::Text(text) => text.replace("Before you begin", title),
                other => panic!("{other:?}"),
            });
        });
        assert_eq!(new, page.replace("Before you begin", wanted));
    }
}

/// Scenario: page-forms: Somebody types the sign
#[test]
fn a_typed_sign_makes_no_box() {
    let typed = |page: &str| {
        after(page, 0, |kind| {
            let Kind::Quote(parts) = kind else { panic!("{kind:?}") };
            let Kind::Paragraph(line) = &mut parts[0].kind else { panic!("{parts:?}") };
            line.words = text("[!note] said Ann");
        })
    };
    assert_eq!(typed("> Said Ann\n"), "> \\[!note\\] said Ann\n");
    // In a paragraph it means nothing, and stays as it was typed.
    let new = after("Said Ann\n", 0, |kind| {
        *kind = Kind::Paragraph(Line { at: 0..0, words: text("[!note] said Ann") })
    });
    assert_eq!(new, "[!note] said Ann\n");
}

/// The parts of the first quotation of a page.
fn quoted(page: &str) -> Vec<Part> {
    match parts(page).swap_remove(0).kind {
        Kind::Quote(parts) => parts,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_box_says_what_it_is() {
    let one = |page: &str| boxed(&quoted(page)).unwrap_or_else(|| panic!("{page:?} is no box"));
    let bare = one("> [!note]\n");
    assert_eq!((bare.word.as_str(), bare.fold, bare.title.len(), bare.parts.len()), ("note", Fold::No, 0, 0));
    let closed = one("> [!My own|left]- **New** here?\n> Read *this*\n>\n> - one\n");
    assert_eq!(
        (closed.word.as_str(), closed.fold, closed.next.clone()),
        ("My own|left", Fold::Closed, Some(Says::Wrap))
    );
    assert_eq!(closed.title.last().unwrap().says, Says::Text(" here?".into()));
    assert!(matches!(
        closed.parts[..],
        [Part { kind: Kind::Paragraph(_), .. }, Part { kind: Kind::List(..), .. }]
    ));
    let apart = one("> [!tip]+ Tea\n>\n> Words\n");
    assert_eq!((apart.fold, apart.next, apart.parts.len()), (Fold::Open, None, 1));
    for page in [
        "> \\[!note] x",
        "> [!note]x",
        "> [!] x",
        "> [! ] x",
        "> [note] x",
        "> **[!note]** x",
        "> x [!note]",
        ">\n> [!note] x",
        "> [!no\\]te] x",
        "> [!no&amp;te] x",
        "> # [!note] x",
        "> - [!note] x",
    ] {
        assert_eq!(boxed(&quoted(page)), None, "{page:?}");
    }
}

/// Whoever gives a box back as it was changes no byte, and whoever changes its sign changes only that.
#[test]
fn boxes_come_back_from_any_page() {
    fn rebox(kind: &mut Kind, word: Option<&str>, found: &mut usize) {
        match kind {
            Kind::Quote(parts) => {
                if let Some(mut one) = boxed(parts) {
                    *found += 1;
                    if let Some(word) = word {
                        one.word = word.into();
                    }
                    *parts = one.parts().unwrap();
                }
                parts.iter_mut().for_each(|part| rebox(&mut part.kind, word, found));
            }
            Kind::List(_, items) => {
                items
                    .iter_mut()
                    .flat_map(|item| &mut item.parts)
                    .for_each(|part| rebox(&mut part.kind, word, found));
            }
            _ => {}
        }
    }
    let mut found = 0;
    for text in pages() {
        for word in [None, Some("other")] {
            let left: Vec<Left> = parts(&text)
                .into_iter()
                .enumerate()
                .map(|(number, mut part)| {
                    rebox(&mut part.kind, word, &mut found);
                    Left::New(Some(number), part.kind)
                })
                .collect();
            let new = saved(&text, &left).unwrap();
            let marks = |text: &str| {
                ["note", "my-own|left", "tip", "warning"]
                    .iter()
                    .fold(text.to_owned(), |text, word| text.replace(&format!("> [!{word}]"), "> [!other]"))
            };
            match word {
                None => assert_eq!(new, text),
                Some(_) => assert_eq!(marks(&new), marks(&text)),
            }
        }
    }
    assert!(found > 2_000, "{found}");
}

#[test]
fn a_new_box_is_written_as_others_write_it() {
    let new = |fold, word: &str, title: &str| {
        let below =
            Part { at: 0..0, kind: Kind::Paragraph(Line { at: 0..0, words: text("Close the door.") }) };
        let one =
            Boxed { word: word.into(), fold, title: text(title), next: Some(Says::Wrap), parts: vec![below] };
        Some(saved("", &[Left::New(None, Kind::Quote(one.parts()?))]).unwrap())
    };
    assert_eq!(
        new(Fold::Closed, "tip", "The alarm goes off").unwrap(),
        "> [!tip]- The alarm goes off\n> Close the door.\n"
    );
    assert_eq!(new(Fold::No, "note", "*now*").unwrap(), "> [!note] \\*now\\*\n> Close the door.\n");
    assert_eq!(new(Fold::Open, "note", "").unwrap(), "> [!note]+\n> Close the door.\n");
    for wrong in ["", " ", "a]b", "a\nb", "[a"] {
        assert_eq!(new(Fold::No, wrong, "x"), None, "{wrong:?}");
    }
}

/// A mark that somebody carried to another place is only words there, and nothing is refused for it.
#[test]
fn a_mark_in_another_place_is_words() {
    let new = after("> [!note] Tea\n", 0, |kind| {
        let Kind::Quote(parts) = kind else { panic!("{kind:?}") };
        *kind = parts.swap_remove(0).kind;
    });
    assert_eq!(new, "[!note] Tea\n");
    let new = after("> [!note] Tea\n", 0, |kind| {
        let Kind::Quote(parts) = kind else { panic!("{kind:?}") };
        let Kind::Paragraph(line) = &mut parts[0].kind else { panic!("{parts:?}") };
        line.words.splice(..0, text("Hot "));
    });
    assert_eq!(new, "> Hot [!note] Tea\n");
}

#[test]
fn each_colour_has_a_word() {
    let words = ["quote", "danger", "warning", "question", "success", "tip", "note", "example"];
    assert_eq!(words.map(tone), factkeep_contract::Color::ALL);
    assert_eq!((tone("TIP|left"), tone("my-own")), (tone("tip"), tone("note")));
    let pink = tone("example");
    assert_eq!((tone("note|pink"), tone("tip|left| pink")), (pink, pink));
    assert_eq!((tone("pink"), tone("note|Pink")), (tone("note"), tone("note")));
}

#[test]
fn an_address_is_led_on() {
    let to = |old: &str| old.starts_with("in/").then(|| old.replace("in/", "/shop/"));
    for (text, wanted) in [
        ("[a](in/a.md) and [b](in/b.md#two)", "[a](/shop/a.md) and [b](/shop/b.md#two)"),
        ("[in/a.md](in/a.md \"in/a.md\")", "[in/a.md](/shop/a.md \"in/a.md\")"),
        ("| [a](in/a.md) |\n| --- |\n| ![p](in/p.png) |", "| [a](/shop/a.md) |\n| --- |\n| ![p](in/p.png) |"),
        ("[a](<in/a.md>) ä [other](out/a.md)", "[a](</shop/a.md>) ä [other](out/a.md)"),
        ("---\nx: \"[a](in/a.md)\"\n---\n[a](in/a.md)", "---\nx: \"[a](in/a.md)\"\n---\n[a](/shop/a.md)"),
        ("`[a](in/a.md)`\n\n```\n[a](in/a.md)\n```", "`[a](in/a.md)`\n\n```\n[a](in/a.md)\n```"),
    ] {
        assert_eq!(led_on(text, to), wanted);
    }
    for text in pages() {
        assert_eq!(led_on(&text, |_| None), text);
    }
}
