//! Reading and changing documents.

mod files;

use factkeep_office::{Edit, Suggestion, card, change};
use files::{PLAN, Parts, changed, document, lines, links, refused, story, words};

const MAIN: &str = "word/document.xml";

fn run(text: &str) -> String {
    format!("<w:r><w:t xml:space=\"preserve\">{text}</w:t></w:r>")
}

fn paragraph(inner: &str) -> String {
    format!("<w:p>{inner}</w:p>")
}

fn suggest(old: &str, new: &str) -> Edit {
    let suggest = Some(Suggestion { author: "agents/<buyer>".into(), date: "2026-12-27T09:30:00Z".into() });
    Edit::Words { old: old.into(), new: new.into(), suggest }
}

/// Scenario: office-files: The card of a document
#[test]
fn a_card_names_the_headings() {
    let own = "<w:p><w:pPr><w:pStyle w:val=\"Own\"/></w:pPr><w:r><w:t>Milk</w:t></w:r></w:p>\
               <w:p><w:pPr><w:outlineLvl w:val=\"2\"/></w:pPr><w:r><w:t>Tea</w:t></w:r></w:p>";
    let card = card(&document(&format!("{PLAN}{own}")).pack());
    let headings: Vec<_> =
        card.headings.iter().map(|at| (at.level, at.words.as_str(), at.place.to_string())).collect();
    assert_eq!(
        headings,
        [
            (1, "Weekly plan", "paragraph 1".into()),
            (1, "Milk", "paragraph 3".into()),
            (3, "Tea", "paragraph 4".into())
        ]
    );
    assert_eq!((card.kind.unwrap().to_string(), card.pieces), ("Word".into(), 4));
}

/// Scenario: office-files: Words that Word split read as one
#[test]
fn split_words_read_as_one() {
    let tracked = "<w:del w:id=\"1\"><w:r><w:delText>30</w:delText></w:r></w:del><w:ins w:id=\"2\"><w:r><w:t>40</w:t></w:r></w:ins>\
        <w:moveFrom w:id=\"3\"><w:r><w:t>gone</w:t></w:r></w:moveFrom>";
    let body = [
        PLAN.to_owned(),
        paragraph(""),
        paragraph(&format!("{}{tracked}{}", run("Now "), run(" boxes"))),
        paragraph("<w:r><w:t>a</w:t><w:tab/><w:t> b </w:t><w:br/><w:t>c</w:t></w:r>"),
    ];
    let found = lines(&document(&body.concat()).pack());
    let expected = [
        "paragraph 1: Weekly plan",
        "paragraph 2: Order 40 boxes of milk & tea.",
        "paragraph 4: Now 40 boxes",
        // Word leaves out spaces at the ends unless the file says to keep them.
        "paragraph 5: a\tb\nc",
    ];
    assert_eq!(found, expected);
}

#[test]
fn headers_notes_and_text_boxes_are_read() {
    let choice = |text: &str| {
        format!("<w:drawing><w:txbxContent>{}</w:txbxContent></w:drawing>", paragraph(&run(text)))
    };
    let body = format!(
        "<w:p>{}<w:r><mc:AlternateContent><mc:Choice Requires=\"wps\">{}</mc:Choice><mc:Fallback>{}</mc:Fallback></mc:AlternateContent></w:r>{}</w:p>",
        run("out"),
        choice("box"),
        choice("box"),
        run("side")
    );
    let parts = document(&body)
        .with(
            "word/_rels/document.xml.rels",
            links(&[("r1", "header", "header1.xml"), ("r2", "footnotes", "footnotes.xml")]),
        )
        .with("word/header1.xml", story("hdr", &paragraph(&run("Top"))))
        .with(
            "word/footnotes.xml",
            story("footnotes", &format!("<w:footnote>{}</w:footnote>", paragraph(&run("Note")))),
        );
    let expected = [
        "paragraph 1: outside",
        "paragraph 2: box",
        "header 1, paragraph 1: Top",
        "footnotes, paragraph 1: Note",
    ];
    assert_eq!(lines(&parts.pack()), expected);
    let (differing, _) = changed(&parts, &[words("Note", "Remark")]);
    assert_eq!(differing, ["word/footnotes.xml"]);
}

/// Scenario: office-files: Split words are replaced
#[test]
fn split_words_are_replaced() {
    let parts = document(PLAN);
    let (differing, new) = changed(&parts, &[words("40 boxes", "55 <big> boxes")]);
    assert_eq!(differing, [MAIN]);
    let expected = parts
        .text(MAIN)
        .replace("<w:t>4</w:t>", "<w:t>55 &lt;big&gt; boxes</w:t>")
        .replace("<w:t>0 bo</w:t>", "<w:t></w:t>")
        .replace("<w:t>xes of", "<w:t xml:space=\"preserve\"> of");
    assert_eq!(new.text(MAIN), expected);
    assert_eq!(lines(&new.pack())[1], "paragraph 2: Order 55 <big> boxes of milk & tea.");
}

#[test]
fn several_edits_look_at_the_old_text() {
    let edits = [words("milk", "tea"), words("tea", "milk"), words("Order", ""), words("4", "5")];
    let (_, new) = changed(&document(PLAN), &edits);
    assert_eq!(lines(&new.pack())[1], "paragraph 2:  50 boxes of tea & milk.");
    assert!(refused(&document(PLAN), &[words("40 boxes", "a"), words("boxes of", "b")]).contains("edit 1"));
}

/// Scenario: office-files: The words are not there once
#[test]
fn words_must_be_there_once() {
    let body = format!("{PLAN}{}", paragraph(&run("aaa milk")));
    let parts = document(&body);
    assert!(refused(&parts, &[words("90 boxes", "1")]).contains("`90 boxes` are not there"));
    assert!(refused(&parts, &[words("milk", "1")]).contains("2 times, in paragraph 2; paragraph 3"));
    assert!(refused(&parts, &[words("aa", "1")]).contains("2 times"));
    assert!(refused(&parts, &[words("plan Order", "1")]).contains("not there"));
    for edit in [words("", "a"), words("Order", "Order"), words("Order", "a\nb"), words("Order", "a\u{0}")] {
        refused(&parts, &[edit]);
    }
}

/// Scenario: office-files: A tracked change
#[test]
fn a_change_can_be_tracked() {
    let parts = document(PLAN);
    let (differing, new) = changed(&parts, &[suggest("40 boxes", "55 boxes")]);
    assert_eq!(differing, [MAIN]);
    let by = "w:author=\"agents/&lt;buyer&gt;\" w:date=\"2026-12-27T09:30:00Z\"";
    let text = new.text(MAIN);
    for expected in [
        format!(
            "<w:del w:id=\"8\" {by}><w:r w:rsidR=\"00B1\"><w:rPr><w:b/></w:rPr><w:delText>4</w:delText></w:r></w:del>"
        ),
        format!(
            "<w:ins w:id=\"11\" {by}><w:r w:rsidR=\"00B1\"><w:rPr><w:b/></w:rPr><w:t>55 boxes</w:t></w:r></w:ins>"
        ),
        "<w:r w:rsidR=\"00C3\"><w:t xml:space=\"preserve\"> of milk &amp; tea.</w:t></w:r></w:p>".into(),
    ] {
        assert!(text.contains(&expected), "{expected}\nis not in\n{text}");
    }
    assert_eq!(text.matches("<w:del ").count(), 3);
    assert_eq!(lines(&new.pack())[1], "paragraph 2: Order 55 boxes of milk & tea.");
    // A second change may not touch what waits for a person.
    assert!(refused(&new, &[words("55 boxes", "60 boxes")]).contains("tracked change"));
}

#[test]
fn a_tracked_change_may_only_take_out() {
    let body = paragraph("<w:r><w:t xml:space=\"preserve\">a b </w:t><w:t>c</w:t></w:r>");
    let edits = [suggest("b c", ""), words("a", "x")];
    let (_, new) = changed(&document(&body), &edits);
    assert_eq!(lines(&new.pack()), ["paragraph 1: x "]);
    assert!(!new.text(MAIN).contains("<w:ins"));
}

/// The names of Word may stand without a prefix. The marks of a tracked change cannot.
#[test]
fn a_document_without_prefixes() {
    let main = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
    let parts = document("").with(
        MAIN,
        format!("<document xmlns=\"{main}\"><body><p><r><t>Order tea</t></r></p></body></document>"),
    );
    let (_, new) = changed(&parts, &[words("tea", "milk")]);
    assert_eq!(lines(&new.pack()), ["paragraph 1: Order milk"]);
    assert!(refused(&parts, &[suggest("tea", "milk")]).contains("tracked change"));
}

#[test]
fn a_tracked_change_needs_a_name_and_a_time() {
    for (author, date) in [("", "2026-12-27T09:30:00Z"), ("a", "yesterday"), ("a", "2026-13-27T09:30:00Z")] {
        let suggest = Some(Suggestion { author: author.into(), date: date.into() });
        let message =
            refused(&document(PLAN), &[Edit::Words { old: "milk".into(), new: "cream".into(), suggest }]);
        assert!(message.contains("tracked change needs"), "{message}");
    }
}

/// Scenario: office-files: Words that are more than words
#[test]
fn words_that_are_more_than_words_are_refused() {
    let field = "<w:r><w:fldChar w:fldCharType=\"begin\"/></w:r><w:r><w:instrText>DATE</w:instrText></w:r><w:r><w:fldChar w:fldCharType=\"separate\"/></w:r>\
        <w:r><w:t>May 3</w:t></w:r><w:r><w:fldChar w:fldCharType=\"end\"/></w:r>";
    for (inner, why) in [
        (field.to_owned(), "a field"),
        (format!("<w:fldSimple w:instr=\"DATE\">{}</w:fldSimple>", run("May 3")), "a field"),
        (format!("<w:sdt><w:sdtContent>{}</w:sdtContent></w:sdt>", run("May 3")), "a content control"),
        (
            format!(
                "<w:r><w:pict><w:txbxContent>{}</w:txbxContent></w:pict></w:r>",
                paragraph(&run("May 3"))
            ),
            "a text box",
        ),
        (format!("<w:ins w:id=\"1\">{}</w:ins>", run("May 3")), "a tracked change"),
        (format!("{}<w:hyperlink r:id=\"r9\">{}</w:hyperlink>", run("May"), run(" 3")), "a link"),
        (format!("{}<w:r><w:drawing/></w:r>{}", run("May"), run(" 3")), "a picture"),
    ] {
        let parts = document(&paragraph(&inner));
        assert!(lines(&parts.pack()).iter().any(|line| line.ends_with(": May 3")), "{inner}");
        for edit in [words("May 3", "May 4"), suggest("May 3", "May 4")] {
            let message = refused(&parts, &[edit]);
            assert!(message.contains(why), "{message}");
        }
    }
    // Words that stand whole in a link can be changed.
    let link = document(&paragraph(&format!("<w:hyperlink r:id=\"r9\">{}</w:hyperlink>", run("May 3"))));
    changed(&link, &[words("May 3", "May 4")]);
}

#[test]
fn a_locked_or_tracking_document_is_refused() {
    let with = |setting: &str| {
        document(PLAN)
            .with("word/_rels/document.xml.rels", links(&[("r1", "settings", "settings.xml")]))
            .with("word/settings.xml", story("settings", setting))
    };
    let locked = with("<w:documentProtection w:edit=\"readOnly\" w:enforcement=\"1\"/>");
    assert!(refused(&locked, &[words("milk", "cream")]).contains("protected"));
    let tracking = with("<w:trackRevisions/>");
    assert!(refused(&tracking, &[words("milk", "cream")]).contains("author"));
    changed(&tracking, &[suggest("milk", "cream")]);
    changed(&with("<w:trackRevisions w:val=\"0\"/>"), &[words("milk", "cream")]);
}

#[test]
fn the_answer_has_the_whole_paragraph() {
    let done = change(&document(PLAN).pack(), &[words("40 boxes", "55 boxes")]).unwrap();
    let at = &done.places[0];
    assert_eq!(at.before.as_ref().unwrap().to_string(), "Order 40 boxes of milk & tea.");
    assert_eq!(at.after.as_ref().unwrap().to_string(), "Order 55 boxes of milk & tea.");
    assert_eq!(Parts::unpack(&done.bytes).0.len(), 6);
}
