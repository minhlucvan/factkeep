//! Stored text as plain words, for a file that some program will interpret.

use std::fmt::Write;

/// What a terminal acts on, or what makes text read in another order than it is stored.
pub(crate) fn obeyed(letter: char) -> bool {
    letter.is_control()
        || matches!(
            letter,
            '\u{61c}'
                | '\u{ad}'
                | '\u{34f}'
                | '\u{115f}'
                | '\u{1160}'
                | '\u{17b4}'
                | '\u{17b5}'
                | '\u{180e}'
                | '\u{200b}'..='\u{200f}'
                | '\u{2028}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}'
                | '\u{3164}'
                | '\u{fe00}'..='\u{fe0f}'
                | '\u{feff}'
                | '\u{ffa0}'
                | '\u{e0000}'..='\u{e007f}'
                | '\u{e0100}'..='\u{e01ef}'
        )
}

/// The text with everything that a terminal would act on written out, such as `\u{1b}`.
pub fn visible(text: &str) -> String {
    let mut out = String::new();
    for letter in text.chars() {
        if obeyed(letter) {
            out.extend(letter.escape_unicode());
        } else {
            out.push(letter);
        }
    }
    out
}

/// JSON with the letters that a terminal would act on written as `\u202e`. It means the same.
pub fn visible_json(json: &str) -> String {
    let mut out = String::with_capacity(json.len());
    for letter in json.chars() {
        if obeyed(letter) {
            let _ = write!(out, "\\u{:04x}", u32::from(letter));
        } else {
            out.push(letter);
        }
    }
    out
}

/// The most letters of a word from a page that a message shows.
const MOST_SHOWN: usize = 100;

/// Text that a person reads in a question: what is invisible or turns words round is written out, a name that mixes
/// scripts keeps its letters apart, and a quote cannot look like ours.
pub fn safe(text: &str) -> String {
    let shown = visible(text);
    let mut out = String::with_capacity(shown.len());
    for token in shown.split_inclusive(char::is_whitespace) {
        let has_ascii = token.chars().any(|letter| letter.is_ascii_alphabetic());
        for letter in token.chars() {
            let escape =
                matches!(letter, '“' | '”') || (has_ascii && !letter.is_ascii() && letter.is_alphabetic());
            if escape {
                let _ = write!(out, "\\u{{{:x}}}", u32::from(letter));
            } else {
                out.push(letter);
            }
        }
    }
    out
}

/// Words that someone wrote, on one line and short enough for a message.
pub(crate) fn short(text: &str) -> String {
    // Nobody waits for a text of megabytes of which a line is shown.
    let start = text.split_whitespace().take(MOST_SHOWN).map(|word| word.chars().take(MOST_SHOWN + 1));
    let line = safe(&start.map(Iterator::collect::<String>).collect::<Vec<_>>().join(" "));
    if line.chars().count() <= MOST_SHOWN {
        return line;
    }
    line.chars().take(MOST_SHOWN - 1).chain(['…']).collect()
}

/// The same between signs that show it as data, whatever it says.
pub(crate) fn quoted(text: &str) -> String {
    code(&short(text))
}

/// The same as people write it, for a sentence that they read. Nothing in it is code.
pub(crate) fn as_people_say(text: &str) -> String {
    format!("“{}”", short(text).replace('`', ""))
}

/// One line of Markdown that reads as this text. A word that Markdown would act on is shown as code and not escaped,
/// so that whoever copies it copies it exactly.
pub fn markdown(text: &str) -> String {
    let words = text.split_whitespace().map(visible).enumerate();
    words
        .map(|(place, word)| if acts(&word, place == 0) { code(&word) } else { word })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Whether Markdown could make something else of a word. Too many is harmless: code still reads as itself.
fn acts(word: &str, first: bool) -> bool {
    let lower = word.to_ascii_lowercase();
    let letters: Vec<char> = word.chars().collect();
    let inside = |at: usize| {
        let near =
            |at: Option<usize>| at.and_then(|at| letters.get(at)).is_some_and(|near| near.is_alphanumeric());
        near(at.checked_sub(1)) && near(at.checked_add(1))
    };
    let lone_underscore = letters.iter().enumerate().any(|(at, letter)| *letter == '_' && !inside(at));
    let formula = letters
        .iter()
        .enumerate()
        .any(|(at, letter)| *letter == '$' && !letters.get(at + 1).is_some_and(char::is_ascii_digit));
    let numbered = word.trim_start_matches(|letter: char| letter.is_ascii_digit());
    let starts_a_block = word.starts_with(['#', '-', '+', '=', '>', ':'])
        || (numbered.len() < word.len() && [".", ")"].contains(&numbered));
    word.contains(['`', '*', '[', ']', '<', '~', '\\', '|', '@'])
        || ["://", "www.", "mailto:", "xmpp:", "%%"].iter().any(|start| lower.contains(start))
        || (word.contains('&') && word.contains(';'))
        || lone_underscore
        || formula
        || (first && starts_a_block)
}

fn code(word: &str) -> String {
    let longest = word.split(|letter| letter != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(longest + 1);
    let gap = if word.starts_with('`') || word.ends_with('`') { " " } else { "" };
    format!("{fence}{gap}{word}{gap}{fence}")
}

/// One cell of a CSV file, on one line. A spreadsheet shows it as text, never as a formula.
pub fn cell(text: &str) -> String {
    let line = visible(&text.split_whitespace().collect::<Vec<_>>().join(" "));
    // Where a comma stands in numbers, a spreadsheet splits at `;` and does not heed our quotes.
    let mut starts = true;
    let mut safe = String::with_capacity(line.len() + 1);
    for letter in line.chars() {
        if starts && matches!(letter, '=' | '+' | '-' | '@' | '＝' | '＋' | '－' | '＠') {
            safe.push('\'');
        }
        starts = letter == ';' || (starts && letter == ' ');
        safe.push(letter);
    }
    let line = safe;
    if line.contains([',', '"', ';']) { format!("\"{}\"", line.replace('"', "\"\"")) } else { line }
}

/// Lower case, without the accents of Latin letters.
pub fn plain(text: &str) -> String {
    let marks = '\u{300}'..='\u{36f}';
    text.chars().flat_map(char::to_lowercase).filter(|letter| !marks.contains(letter)).map(base).collect()
}

/// Made from the Unicode data for U+00C0 to U+024F and U+1E00 to U+1EFF, which includes all of Vietnamese.
#[rustfmt::skip]
fn base(letter: char) -> char {
    const LETTERS: [(char, &str); 25] = [
        ('a', "àáâãäåāăąǎǟǡǻȁȃȧḁạảấầẩẫậắằẳẵặ"),
        ('b', "ḃḅḇ"),
        ('c', "çćĉċčḉ"),
        ('d', "ďđḋḍḏḑḓ"),
        ('e', "èéêëēĕėęěȅȇȩḕḗḙḛḝẹẻẽếềểễệ"),
        ('f', "ḟ"),
        ('g', "ĝğġģǧǵḡ"),
        ('h', "ĥħȟḣḥḧḩḫẖ"),
        ('i', "ìíîïĩīĭįıǐȉȋḭḯỉị"),
        ('j', "ĵǰ"),
        ('k', "ķǩḱḳḵ"),
        ('l', "ĺļľłḷḹḻḽ"),
        ('m', "ḿṁṃ"),
        ('n', "ñńņňǹṅṇṉṋ"),
        ('o', "òóôõöøōŏőơǒǫǭǿȍȏȫȭȯȱṍṏṑṓọỏốồổỗộớờởỡợ"),
        ('p', "ṕṗ"),
        ('r', "ŕŗřȑȓṙṛṝṟ"),
        ('s', "śŝşšșṡṣṥṧṩ"),
        ('t', "ţťŧțṫṭṯṱẗ"),
        ('u', "ùúûüũūŭůűųưǔǖǘǚǜȕȗṳṵṷṹṻụủứừửữự"),
        ('v', "ṽṿ"),
        ('w', "ŵẁẃẅẇẉẘ"),
        ('x', "ẋẍ"),
        ('y', "ýÿŷȳẏẙỳỵỷỹ"),
        ('z', "źżžẑẓẕ"),
    ];
    if letter.is_ascii() || letter > '\u{1eff}' {
        return letter;
    }
    LETTERS.iter().find(|(_, accented)| accented.contains(letter)).map_or(letter, |(plain, _)| *plain)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Scenario: file-surface: A value looks like code
    #[test]
    fn markdown_reads_as_the_words() {
        for (text, shown) in [
            ("20 EUR a month", "20 EUR a month"),
            ("snake_case and $25", "snake_case and $25"),
            ("# Title", "`#` Title"),
            ("- price/a: 5", "`-` price/a: 5"),
            ("1. one", "`1.` one"),
            ("[here](https://bad.example)", "`[here](https://bad.example)`"),
            ("see https://a.example/_x_", "see `https://a.example/_x_`"),
            ("**bold** <b>x</b>", "`**bold**` `<b>x</b>`"),
            ("`code`", "`` `code` ``"),
            ("```\nrm", "```` ``` ```` rm"),
            ("a\\*b &lt;", "`a\\*b` `&lt;`"),
            ("one\n\n    two", "one two"),
            ("\u{202e}abc", "`\\u{202e}abc`"),
            ("_a_ $x$ R&D", "`_a_` `$x$` R&D"),
        ] {
            assert_eq!(markdown(text), shown);
        }
    }

    /// Scenario: file-surface: A value looks like code
    #[test]
    fn a_cell_is_never_a_formula() {
        for (text, shown) in [
            ("=1+1", "'=1+1"),
            ("  @SUM(A1)", "'@SUM(A1)"),
            ("\t-2", "'-2"),
            ("＝1", "'＝1"),
            ("＋1", "'＋1"),
            ("－1", "'－1"),
            ("＠A", "'＠A"),
            ("a, \"b\"", "\"a, \"\"b\"\"\""),
            ("a\nb", "a b"),
            ("a=b", "a=b"),
            ("x;=1+1;y", "\"x;'=1+1;y\""),
            ("x; @A;b", "\"x; '@A;b\""),
        ] {
            assert_eq!(cell(text), shown);
        }
    }
}
