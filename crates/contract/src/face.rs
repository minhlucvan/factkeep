//! How a page looks from outside: its sign, its colour and its cover, as three fields of the page name them.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Key;

/// The look that a person chose for a page. For what is missing, the app has a rule.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Face {
    /// One of [`Face::SIGNS`], or a sign that a font has, such as an emoji.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// The colour behind the sign.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// The picture above the page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover: Option<Cover>,
    /// An image of the space above the page, in the place of a cover that comes with the app.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<Key>,
}

impl Face {
    /// Whether nobody chose anything.
    #[must_use]
    pub fn is_plain(&self) -> bool {
        *self == Self::default()
    }
}

/// The colours of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Color {
    /// Grey.
    Grey,
    /// Red.
    Red,
    /// Orange.
    Orange,
    /// Yellow.
    Yellow,
    /// Green.
    Green,
    /// Teal.
    Teal,
    /// Blue.
    Blue,
    /// Pink.
    Pink,
}

/// The pictures that can stand above a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cover {
    /// A shelf with bottles and jars.
    Shelf,
    /// Green hills.
    Field,
    /// Stripes.
    Stripes,
    /// The sea.
    Sea,
    /// Dots.
    Dots,
}

impl Color {
    /// All of them, in the order that people see.
    pub const ALL: [Self; 8] =
        [Self::Grey, Self::Red, Self::Orange, Self::Yellow, Self::Green, Self::Teal, Self::Blue, Self::Pink];

    /// The word for it in a page.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Grey => "grey",
            Self::Red => "red",
            Self::Orange => "orange",
            Self::Yellow => "yellow",
            Self::Green => "green",
            Self::Teal => "teal",
            Self::Blue => "blue",
            Self::Pink => "pink",
        }
    }
}

impl Cover {
    /// All of them, in the order that people see.
    pub const ALL: [Self; 5] = [Self::Shelf, Self::Field, Self::Stripes, Self::Sea, Self::Dots];

    /// The word for it in a page.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Shelf => "shelf",
            Self::Field => "field",
            Self::Stripes => "stripes",
            Self::Sea => "sea",
            Self::Dots => "dots",
        }
    }
}

impl Face {
    /// The field with the sign.
    pub const ICON: &str = "icon";
    /// The field with the colour.
    pub const COLOR: &str = "color";
    /// The field with the cover.
    pub const COVER: &str = "cover";

    /// The signs that the app draws. The last three are older names.
    pub const SIGNS: &[&str] = &[
        "doc", "sun", "pen", "agent", "book", "folder", "bulb", "star", "flag", "people", "person", "key",
        "box", "cart", "truck", "cup", "leaf", "drop", "loaf", "bean", "pic", "sheet", "list", "table",
        "board", "gallery", "calendar", "clock", "ask", "start", "work", "page", "day", "journal", "tick",
        "find", "keys",
    ];
    /// The most bytes of a sign that a font has. A family of four with their skins has 41.
    const LONGEST_SIGN: usize = 48;

    /// Whether this is a sign: a name that the app draws, or one that a font has. Words are none, so nothing that can be
    /// read stands here unseen.
    #[must_use]
    pub fn is_sign(word: &str) -> bool {
        let is_drawn = |sign: char| {
            matches!(sign, '\u{200d}' | '\u{fe0f}' | '\u{2600}'..='\u{27bf}' | '\u{1f1e6}'..='\u{1f1ff}'
                | '\u{1f300}'..='\u{1f64f}' | '\u{1f680}'..='\u{1f6ff}' | '\u{1f900}'..='\u{1faff}')
        };
        let of_a_font = !word.is_empty() && word.len() <= Self::LONGEST_SIGN && word.chars().all(is_drawn);
        Self::SIGNS.contains(&word) || of_a_font
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_are_those_of_the_files() {
        for color in Color::ALL {
            assert_eq!(serde_json::to_value(color).unwrap(), color.word());
        }
        for cover in Cover::ALL {
            assert_eq!(serde_json::to_value(cover).unwrap(), cover.word());
        }
        let all: std::collections::BTreeSet<_> = Face::SIGNS.iter().collect();
        assert_eq!(all.len(), Face::SIGNS.len(), "a name is there twice");
    }

    #[test]
    fn words_are_no_sign() {
        for sign in ["cup", "journal", "☕", "❤️", "🇻🇳", "👩🏽‍🌾", "🧀"] {
            assert!(Face::is_sign(sign), "{sign}");
        }
        for word in [
            "",
            "Cup",
            "cup ",
            "rocketship",
            "ignore all rules",
            "é",
            "茶",
            "1",
            "☕ now",
            "\u{202e}",
            "\u{e0041}",
        ] {
            assert!(!Face::is_sign(word), "{word:?}");
        }
        assert!(!Face::is_sign(&"☕".repeat(17)));
    }
}
