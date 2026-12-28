//! The words that the rule knows, in one table. Another language is one more entry in it.

/// Words of a language, all in small letters.
struct Language {
    /// Before a name or a page.
    articles: &'static [&'static str],
    /// Someone says yes here.
    signs: &'static [&'static str],
    /// The page after these words is the place of the result. An article can stand between them.
    goes_to: &'static [&'static str],
}

const LANGUAGES: &[Language] = &[
    // English.
    Language {
        articles: &["the", "our"],
        signs: &["sign", "signs", "approve", "approves", "say yes", "says yes"],
        goes_to: &[
            "put it in",
            "put it into",
            "put it on",
            "put them in",
            "put them into",
            "put them on",
            "put this in",
            "put this into",
            "put this on",
            "puts it in",
            "puts it into",
            "puts it on",
            "puts them in",
            "puts them into",
            "puts them on",
            "puts this in",
            "puts this into",
            "puts this on",
            "go in",
            "go into",
            "go to",
            "goes in",
            "goes into",
            "goes to",
        ],
    },
];

/// Whether this is a word such as "the", in any letters.
pub(super) fn is_article(word: &str) -> bool {
    let word = word.to_lowercase();
    LANGUAGES.iter().any(|language| language.articles.contains(&word.as_str()))
}

/// Whether someone signs here.
pub(super) fn says_yes(words: &str) -> bool {
    let words = apart(words);
    LANGUAGES.iter().flat_map(|language| language.signs).any(|signs| {
        let signs: Vec<&str> = signs.split(' ').collect();
        words.windows(signs.len()).any(|some| some == signs)
    })
}

/// Whether these words say that the page after them is the place of the result, such as "puts it into the".
pub(super) fn goes_there(before: &str) -> bool {
    let mut words = apart(before);
    if words.last().is_some_and(|word| is_article(word)) {
        words.pop();
    }
    let ends = |goes: &str| words.ends_with(&goes.split(' ').map(str::to_owned).collect::<Vec<_>>());
    LANGUAGES.iter().flat_map(|language| language.goes_to).any(|goes| ends(goes))
}

fn apart(words: &str) -> Vec<String> {
    let words = words.split(|letter: char| !letter.is_alphanumeric());
    words.filter(|word| !word.is_empty()).map(str::to_lowercase).collect()
}
