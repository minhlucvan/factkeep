//! Reading and changing presentations.

mod files;

use factkeep_office::card;
use files::{Parts, changed, lines, links, on_slide, presentation, refused, shape, words};

fn deck() -> Parts {
    let need = "<a:r><a:rPr lang=\"en\"/><a:t>We need </a:t></a:r><a:r><a:rPr lang=\"en\" b=\"1\"/><a:t>40</a:t></a:r><a:r><a:t> boxes</a:t></a:r>";
    let field = "<a:fld id=\"{1}\" type=\"slidenum\"><a:t>2</a:t></a:fld>";
    presentation(&[
        &shape("title", &[need, "", field]),
        &shape("", &["<a:r><a:t>40 boxes</a:t></a:r><a:br/><a:r><a:t>again</a:t></a:r>"]),
        &shape("ctrTitle", &["<a:r><a:t>Milk plan</a:t></a:r>"]),
    ])
}

/// Scenario: office-files: The card of a presentation
#[test]
fn a_card_names_the_slides() {
    let parts = deck().replaced("ppt/slides/slide2.xml", "<p:sld ", "<p:sld show=\"0\" ");
    let card = card(&parts.pack());
    let slides: Vec<_> = card.slides.iter().map(|slide| (slide.title.as_deref(), slide.hidden)).collect();
    assert_eq!(slides, [(Some("Milk plan"), false), (Some("We need 40 boxes 2"), false), (None, true)]);
    assert_eq!(card.kind.unwrap().to_string(), "PowerPoint");
}

/// Scenario: office-files: Slides read in the order of the show
#[test]
fn slides_read_in_the_order_of_the_show() {
    let parts = deck()
        .with(
            "ppt/slides/_rels/slide1.xml.rels",
            links(&[("r1", "notesSlide", "../notesSlides/notesSlide1.xml")]),
        )
        .with(
            "ppt/notesSlides/notesSlide1.xml",
            deck()
                .text("ppt/slides/slide3.xml")
                .replace("p:sld", "p:notes")
                .replace("Milk plan", "Say 40 boxes"),
        );
    let expected = [
        "slide 1, paragraph 1: Milk plan",
        "slide 2, paragraph 1: We need 40 boxes",
        "slide 2, paragraph 3: 2",
        "slide 2, notes, paragraph 1: Say 40 boxes",
        "slide 3, paragraph 1: 40 boxes\nagain",
    ];
    assert_eq!(lines(&parts.pack()), expected);
    // The notes do not count when words on the slide are changed.
    changed(&parts, &[on_slide(2, "40 boxes", "55 boxes")]);
}

/// Scenario: office-files: Only the named slide counts
#[test]
fn only_the_named_slide_counts() {
    let parts = deck();
    let (differing, new) = changed(&parts, &[on_slide(2, "40 boxes", "55 boxes")]);
    assert_eq!(differing, ["ppt/slides/slide1.xml"]);
    let expected = parts
        .text("ppt/slides/slide1.xml")
        .replace("<a:t>40</a:t>", "<a:t>55 boxes</a:t>")
        .replace("<a:t> boxes</a:t>", "<a:t></a:t>");
    assert_eq!(new.text("ppt/slides/slide1.xml"), expected);
}

#[test]
fn what_is_not_there_once_is_refused() {
    let parts = deck();
    assert!(refused(&parts, &[on_slide(1, "40 boxes", "1")]).contains("not there"));
    assert!(refused(&parts, &[on_slide(4, "40 boxes", "1")]).contains("the presentation has 3"));
    assert!(refused(&parts, &[on_slide(0, "40 boxes", "1")]).contains("the presentation has 3"));
    assert!(refused(&parts, &[on_slide(3, "boxes\nagain", "1")]).contains("a line break"));
    assert!(refused(&parts, &[on_slide(2, "2", "3")]).contains("a field"));
    assert!(refused(&parts, &[words("40 boxes", "1")]).contains("PowerPoint"));
    let locked =
        parts.replaced("ppt/presentation.xml", "</p:presentation>", "<p:modifyVerifier/></p:presentation>");
    assert!(refused(&locked, &[on_slide(2, "40 boxes", "1")]).contains("password"));
}
