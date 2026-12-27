//! The files of the app that `cargo xtask app` builds from `web/`. They are in the program, so it needs nothing else.

use crate::api::Answer;

#[path = "../built/list.rs"]
#[rustfmt::skip]
mod list;

use list::{FILES, SCRIPT, STYLES};

/// One built file by its name. The name changes with the content.
#[must_use]
pub fn built(name: &str) -> Option<Answer> {
    let (_, bytes) = FILES.iter().find(|(one, _)| *one == name)?;
    match name.rsplit_once('.')?.1 {
        "js" => Some(Answer::script(*bytes)),
        "css" => Some(Answer::style(*bytes)),
        "svg" => Some(Answer::sign(*bytes)),
        "txt" => Some(Answer::text(*bytes)),
        _ => None,
    }
}

/// A page of the app. `folder` is the address that has the built files, such as `/built/`.
#[must_use]
pub fn built_page(title: &str, folder: &str) -> Answer {
    // The titles are ours, and still nobody should have to know that here.
    let title = title.replace('&', "&amp;").replace('<', "&lt;");
    let styles: String =
        STYLES.iter().map(|name| format!("<link rel=\"stylesheet\" href=\"{folder}{name}\">\n")).collect();
    Answer::page(format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{title}</title>\n\
         <link rel=\"icon\" href=\"/icon.svg\">\n{styles}\
         <script type=\"module\" src=\"{folder}{SCRIPT}\"></script>\n</head>\n\
         <body>\n<main id=\"main\"></main>\n</body>\n</html>\n"
    ))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "this only runs in tests")]
mod tests {
    use super::*;

    /// Scenario: web-build: Only Rust is there
    #[test]
    fn a_page_asks_only_for_files_that_are_in_the_program() {
        let page = String::from_utf8(built_page("Tea & <milk>", "/built/").body).unwrap();
        assert!(page.contains("<title>Tea &amp; &lt;milk></title>"), "{page}");
        let asked: Vec<_> = page.split('"').filter_map(|part| part.strip_prefix("/built/")).collect();
        assert_eq!(asked.len(), 1 + STYLES.len(), "{page}");
        for name in asked {
            assert!(!built(name).unwrap().body.is_empty(), "{name}");
        }
        assert!(!page.contains("http"), "{page}");
    }

    #[test]
    fn a_file_has_its_kind_and_no_other_name_gives_one() {
        for (name, _) in FILES.iter().filter(|(name, _)| *name != "list.rs") {
            let answer = built(name).unwrap();
            let kind = answer.headers().into_iter().find(|(name, _)| *name == "Content-Type").unwrap().1;
            let wanted = match name.rsplit_once('.').unwrap().1 {
                "js" => "text/javascript",
                "css" => "text/css",
                "txt" => "text/plain",
                _ => "image/svg+xml",
            };
            assert!(kind.starts_with(wanted), "{name}: {kind}");
        }
        for name in ["", "list.rs", "../built/list.rs", "main.js", "app/main.tsx"] {
            assert!(built(name).is_none(), "{name}");
        }
    }

    /// Scenario: web-build: A person looks for the licences
    #[test]
    fn the_licences_of_the_packages_are_there() {
        let text = String::from_utf8(built("licences.txt").unwrap().body).unwrap();
        for name in ["react 19", "react-dom 19", "@base-ui/react 1", "prosemirror-view 1", "scheduler 0"] {
            assert!(text.contains(&format!("==== {name}")), "{name}");
        }
        assert!(text.matches("Permission is hereby granted").count() >= 30);
    }

    /// Everyone can read these files, and two computers have to build the same ones.
    #[test]
    fn no_file_says_on_which_computer_or_when_it_was_built() {
        let own = env!("CARGO_MANIFEST_DIR");
        for (name, bytes) in FILES {
            let text = std::str::from_utf8(bytes).unwrap();
            for folder in ["Users", "home", "private"] {
                assert!(!text.contains(&format!("/{folder}/")), "{name} holds a path of a computer");
            }
            for told in ["C:\\", "file://", "node_modules", "sourceMappingURL", own] {
                assert!(!text.contains(told), "{name} holds {told}");
            }
            // A date such as 2026-02-06. The licences have only years.
            let is_date = |at: &[u8]| {
                at.iter().zip(b"20..-..-..").all(|(one, wanted)| match wanted {
                    b'.' => one.is_ascii_digit(),
                    wanted => one == wanted,
                })
            };
            let found = bytes.windows(10).find(|at| is_date(at)).map(String::from_utf8_lossy);
            assert_eq!(found, None, "{name}");
        }
    }
}
