//! A code with which the desktop app signs its window in. Whoever can write in the folder of the server can make keys
//! anyway, so such a code gives them nothing new. It works once and for a moment, and lies there only as a hash.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use factkeep_app::Error;
use factkeep_contract::Timestamp;

use crate::folder::{make_private, unusable};
use crate::keys::{hash, random};

/// A folder with one empty file for each code that nobody used. Its name is the end and the hash.
const CODES: &str = "windows";
/// How long a code works.
pub const LASTS_SECONDS: i64 = 60;

/// Makes a code. Those that nobody used in time go.
pub(crate) fn make(folder: &Path, now: Timestamp) -> Result<String, Error> {
    let codes = folder.join(CODES);
    make_private(&codes)?;
    for (name, ends) in known(&codes)? {
        if ends <= now.as_millis() {
            remove(&codes.join(name))?;
        }
    }
    let code = random()?;
    let place = codes.join(format!("{}-{}", now.as_millis() + LASTS_SECONDS * 1000, hash(code.as_bytes())));
    fs::write(&place, "").map_err(|error| unusable(&place, &error))?;
    Ok(code)
}

/// Uses a code up. Says whether it was good. Of two who come at once, only one can remove the file.
pub(crate) fn spend(folder: &Path, code: &str, now: Timestamp) -> Result<bool, Error> {
    let (codes, wanted) = (folder.join(CODES), hash(code.as_bytes()));
    let found = known(&codes)?
        .into_iter()
        .find(|(name, _)| name.split_once('-').is_some_and(|(_, hash)| hash == wanted));
    let Some((name, ends)) = found else { return Ok(false) };
    Ok(remove(&codes.join(name))? && now.as_millis() < ends)
}

fn known(codes: &Path) -> Result<Vec<(String, i64)>, Error> {
    let entries = match fs::read_dir(codes) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(unusable(codes, &error)),
    };
    let names = entries.flatten().filter_map(|entry| entry.file_name().into_string().ok());
    Ok(names
        .filter_map(|name| {
            let ends = name.split_once('-')?.0.parse().ok()?;
            Some((name, ends))
        })
        .collect())
}

fn remove(place: &Path) -> Result<bool, Error> {
    match fs::remove_file(place) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(unusable(place, &error)),
    }
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a failure should stop the test")]
mod tests {
    use super::*;

    /// Scenario: desktop-app: The link that signs in is used twice
    #[test]
    fn a_code_works_once_and_for_a_minute() {
        let folder = std::env::temp_dir().join(format!("factkeep-window-{}", random().unwrap()));
        let folder = folder.as_path();
        let at = |millis: i64| Timestamp::from_millis(millis).unwrap();
        let end = LASTS_SECONDS * 1000;
        assert!(!spend(folder, "", at(0)).unwrap(), "there is none yet");
        let code = make(folder, at(0)).unwrap();
        assert!(!spend(folder, "fk_0", at(1)).unwrap());
        assert!(spend(folder, &code, at(end - 1)).unwrap());
        assert!(!spend(folder, &code, at(end - 1)).unwrap());
        let late = make(folder, at(0)).unwrap();
        assert!(!spend(folder, &late, at(end)).unwrap());
        // One that nobody used does not stay, and no file holds a code.
        let old = make(folder, at(0)).unwrap();
        let new = make(folder, at(end)).unwrap();
        let names: Vec<_> = known(&folder.join(CODES)).unwrap();
        assert_eq!(names.len(), 1, "{names:?}");
        assert!(!names[0].0.contains(&new) && !names[0].0.contains(&old));
        fs::remove_dir_all(folder).unwrap();
    }
}
