//! The boxes of a page that say what must be true: reading them, and copying them into another page.

/// A box with words beside it, ticked or not.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tick {
    /// The words beside it, as a person reads them, in one line.
    pub words: String,
    /// The heading above it, if there is one.
    pub heading: String,
    /// Whether it is ticked.
    pub ticked: bool,
}

/// All boxes of a page, from the first to the last. What stands in code is none.
pub fn ticks(text: &str) -> Vec<Tick> {
    // Not written yet: the tests below say what it must do.
    let _ = text;
    Vec::new()
}

/// The text of a page with the boxes of another one at its end, each below its heading and none ticked. A box whose words
/// it has already is left out. `None` if nothing is left to add.
pub fn with_ticks(text: &str, from: &str) -> Option<String> {
    // Not written yet: the tests below say what it must do.
    let _ = (text, from);
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULES: &str = "# A letter\n\nWrite it in one go.\n\n## Done when\n\n- [ ] Between 120 and **170** words\n- [x] It names \
                         the [day](/days/friday)\n- no box\n\n```\n- [ ] in code\n```\n\n## Afterwards\n\n1. [ ] Ana has read it\n";

    fn tick(words: &str, heading: &str, ticked: bool) -> Tick {
        Tick { words: words.into(), heading: heading.into(), ticked }
    }

    #[test]
    fn the_boxes_of_a_page() {
        let all = [
            tick("Between 120 and 170 words", "Done when", false),
            tick("It names the day", "Done when", true),
            tick("Ana has read it", "Afterwards", false),
        ];
        assert_eq!(ticks(RULES), all);
        assert_eq!(ticks("- [ ] Alone"), [tick("Alone", "", false)]);
        assert_eq!(ticks("- one\n  - [ ] below another\n"), [tick("below another", "", false)]);
        assert_eq!(ticks("Words, and [ ] in a line"), []);
    }

    /// Scenario: work-pages: The boxes are copied
    #[test]
    fn the_boxes_come_with_their_headings_and_not_ticked() {
        let text = with_ticks("Write to our customers.\n", RULES).unwrap();
        assert!(text.starts_with("Write to our customers.\n\n## Done when\n\n"), "{text}");
        assert!(!text.contains("[x]") && !text.contains("one go") && !text.contains("no box"), "{text}");
        assert!(!text.contains("in code"), "{text}");
        assert!(text.contains("[day](/days/friday)"), "the words stay as they are written: {text}");
        let mut all = ticks(RULES);
        all.iter_mut().for_each(|one| one.ticked = false);
        assert_eq!(ticks(&text), all);
    }

    /// Scenario: work-pages: It has boxes already
    #[test]
    fn the_others_are_added_and_the_text_stays() {
        let own = "My words\n\n- [x] It names the day\n- [ ] Tom likes it\n";
        let text = with_ticks(own, RULES).unwrap();
        assert!(text.starts_with(own), "{text}");
        assert_eq!(ticks(&text).len(), 4, "one is there already: {text}");
        assert_eq!(with_ticks(&text, RULES), None);
        assert_eq!(with_ticks(own, "No boxes"), None);
    }

    #[test]
    fn code_that_is_open_at_the_end_does_not_swallow_them() {
        let text = with_ticks("```\nnever closed", "- [ ] It is good").unwrap();
        assert_eq!(ticks(&text), [tick("It is good", "", false)]);
    }
}
