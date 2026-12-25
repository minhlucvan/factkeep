//! Turns the path of a note into a key.

use factkeep_contract::Key;

/// The key for a path without `.md`, or `None` if nothing in some part of it can be used.
pub fn key(path: &str) -> Option<Key> {
    // A path that is already a key stays as it is, so every key has a file of its own.
    Key::parse(path).ok().or_else(|| {
        let parts: Vec<_> = path.split('/').map(part).collect();
        Key::parse(&parts.join("/")).ok()
    })
}

/// The path of a note without its ending.
pub fn stem(path: &str) -> &str {
    path.strip_suffix(".md").unwrap_or(path)
}

/// The last part of a path, without its ending.
pub fn title(path: &str) -> &str {
    let stem = stem(path);
    stem.rsplit('/').next().unwrap_or(stem)
}

fn part(text: &str) -> String {
    let mut made = String::new();
    for c in text.chars() {
        // Marks that stand on their own follow the letter they belong to.
        if ('\u{300}'..='\u{36f}').contains(&c) {
            continue;
        }
        match plain(c) {
            Some(letters) => made.push_str(letters),
            None if c.is_ascii_alphanumeric() || c == '.' || c == '_' => made.push(c.to_ascii_lowercase()),
            None if !made.ends_with('-') => made.push('-'),
            None => {}
        }
    }
    made.trim_start_matches(['-', '.', '_']).trim_end_matches('-').to_owned()
}

/// The plain letters for an accented one.
fn plain(c: char) -> Option<&'static str> {
    let letters = match c {
        'À'..='Å' | 'à'..='å' | 'Ā'..='ą' | 'Ǎ' | 'ǎ' | 'Ạ'..='ặ' => "a",
        'Æ' | 'æ' => "ae",
        'Ç' | 'ç' | 'Ć'..='č' => "c",
        'Ð' | 'ð' | 'Ď'..='đ' => "d",
        'È'..='Ë' | 'è'..='ë' | 'Ē'..='ě' | 'Ẹ'..='ệ' => "e",
        'Ĝ'..='ģ' => "g",
        'Ĥ'..='ħ' => "h",
        'Ì'..='Ï' | 'ì'..='ï' | 'Ĩ'..='ı' | 'Ỉ'..='ị' => "i",
        'Ĵ' | 'ĵ' => "j",
        'Ķ'..='ĸ' => "k",
        'Ĺ'..='ł' => "l",
        'Ñ' | 'ñ' | 'Ń'..='ŋ' => "n",
        'Ò'..='Ö' | 'Ø' | 'ò'..='ö' | 'ø' | 'Ō'..='ő' | 'Ơ' | 'ơ' | 'Ọ'..='ợ' => "o",
        'Œ' | 'œ' => "oe",
        'Ŕ'..='ř' => "r",
        'Ś'..='š' | 'Ș' | 'ș' => "s",
        'ß' | 'ẞ' => "ss",
        'Ţ'..='ŧ' | 'Ț' | 'ț' => "t",
        'Þ' | 'þ' => "th",
        'Ù'..='Ü' | 'ù'..='ü' | 'Ũ'..='ų' | 'Ư' | 'ư' | 'Ụ'..='ự' => "u",
        'Ŵ' | 'ŵ' => "w",
        'Ý' | 'ý' | 'ÿ' | 'Ŷ'..='Ÿ' | 'Ỳ'..='ỹ' => "y",
        'Ź'..='ž' => "z",
        _ => return None,
    };
    Some(letters)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn made(path: &str) -> Option<String> {
        key(path).map(String::from)
    }

    #[test]
    fn every_vietnamese_letter_is_plain() {
        let text = "aàảãáạăằẳẵắặâầẩẫấậ/eèẻẽéẹêềểễếệ/iìỉĩíị/oòỏõóọôồổỗốộơờởỡớợ/uùủũúụưừửữứự/yỳỷỹýỵ/dđ";
        let expected = [("a", 18), ("e", 12), ("i", 6), ("o", 18), ("u", 12), ("y", 6), ("d", 2)];
        let expected: Vec<_> = expected.iter().map(|(letter, count)| letter.repeat(*count)).collect();
        assert_eq!(made(text), Some(expected.join("/")));
        assert_eq!(made(&text.to_uppercase()), Some(expected.join("/")));
    }

    #[test]
    fn a_key_stays_itself() {
        for name in ["a--b/c-", "v1.2_x", "0"] {
            assert_eq!(made(name).as_deref(), Some(name));
        }
        assert_eq!(made("_A  &  b!/.x"), Some("a-b/x".into()));
        for name in ["日本", "a/!!", ""] {
            assert_eq!(made(name), None);
        }
    }
}
