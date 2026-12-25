//! Where the artifact with a key lies in a folder, and back.

use factkeep_contract::{Key, path_problem};

/// What ends the name of a folder that is one artifact.
pub(crate) const FOLDER: &str = ".folder";

/// Where an artifact lies, without its ending. A segment that is no good name of a file stands between two `_`,
/// which no key has at its start.
pub(crate) fn path_of(key: &Key) -> String {
    let on_disk = |segment: &str| {
        let odd = path_problem([segment]).is_some() || segment.ends_with(FOLDER);
        if odd { format!("_{segment}_") } else { segment.to_owned() }
    };
    key.as_str().split('/').map(on_disk).collect::<Vec<_>>().join("/")
}

/// The key of what lies at this path, which has no ending any more.
pub(crate) fn key_of(path: &str) -> Result<Key, String> {
    let in_key = |part: &str| {
        part.strip_prefix('_').and_then(|rest| rest.strip_suffix('_')).unwrap_or(part).to_owned()
    };
    let text = path.split('/').map(in_key).collect::<Vec<_>>().join("/");
    Key::parse(&text).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_finds_its_way_back() {
        for text in ["reports/weekly", "con", "a/nul.x/b", "a.", "site.folder/x", "x_", "v1.2"] {
            let key = Key::parse(text).unwrap();
            let path = path_of(&key);
            assert_eq!(path_problem([&*path]), None);
            assert_eq!(key_of(&path).unwrap(), key, "{path}");
        }
    }
}
