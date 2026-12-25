//! Compares words without regard to case or accents.

use factkeep_contract::{Fact, Key};
use serde_json::Value;

/// Whether every word is somewhere in the fact. Expects words that went through [`plain`].
pub(crate) fn holds_all(key: &Key, fact: &Fact, words: &[String]) -> bool {
    if words.is_empty() {
        return true;
    }
    let mut all = format!("{key}\n{}\n", fact.text);
    collect(&fact.value, &mut all);
    for evidence in &fact.evidence {
        all += &evidence.source;
        all.push('\n');
        all += evidence.quote.as_deref().unwrap_or_default();
        all.push('\n');
    }
    let all = plain(&all);
    words.iter().all(|word| all.contains(word.as_str()))
}

/// Adds the words of a value, without the quotes and escapes that JSON puts around them.
fn collect(value: &Value, all: &mut String) {
    match value {
        Value::String(text) => *all += text,
        Value::Array(items) => items.iter().for_each(|item| collect(item, all)),
        Value::Object(fields) => {
            for (name, inner) in fields {
                *all += name;
                all.push('\n');
                collect(inner, all);
            }
        }
        plain => *all += &plain.to_string(),
    }
    all.push('\n');
}

/// Lower case, without the accents of Latin letters.
pub(crate) fn plain(text: &str) -> String {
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
