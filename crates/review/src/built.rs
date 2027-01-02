//! The files of the app that `cargo xtask app` builds from `web/`. They are in the program, so it needs nothing else.

use crate::api::Answer;

#[path = "../built/list.rs"]
#[rustfmt::skip]
mod list;

use list::{FILES, SCRIPT, STYLES};

/// One built file by its name. `takes_packed` says whether the browser can unpack it.
#[must_use]
pub fn built(name: &str, takes_packed: bool) -> Option<Answer> {
    let (_, bytes, packed) = FILES.iter().find(|(one, ..)| *one == name)?;
    let answer = match name.rsplit_once('.')?.1 {
        "js" => Answer::script(*bytes).kept(),
        "css" => Answer::style(*bytes).kept(),
        "svg" => Answer::sign(*bytes).kept(),
        // A picture of the tour, such as a capture of a screen. Its name is fixed, so a browser asks again after a new one.
        "webp" => Answer::picture(*bytes),
        // What the reader of PDFs needs for some files. No page runs or shows it.
        "bcmap" | "pfb" | "wasm" => Answer::part_of_reader(*bytes).kept(),
        // Its name is always the same.
        "txt" => Answer::text(*bytes),
        _ => return None,
    };
    // Packing makes a file of a few words larger, and then nobody gets it packed.
    let is_smaller = packed.len() < bytes.len();
    Some(if takes_packed && is_smaller { answer.packed(*packed) } else { answer })
}

/// The built script whose name begins with this, such as `frame-client` or `frame-client-abc1234`. `None` if there is none.
#[must_use]
pub fn built_named(prefix: &str) -> Option<&'static str> {
    FILES.iter().find_map(|(name, ..)| {
        let stem = name.strip_suffix(".js")?;
        (stem == prefix || stem.strip_prefix(prefix).is_some_and(|rest| rest.starts_with('-')))
            .then_some(*name)
    })
}

/// A page of the app. `folder` is the address that has the built files, such as `/built/`, and `about` is what the
/// script finds in the page: names and values.
#[must_use]
pub fn built_page(title: &str, folder: &str, about: &[(&str, &str)]) -> Answer {
    // The titles are ours, and still nobody should have to know that here.
    let safe = |text: &str| text.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;");
    let title = safe(title);
    let about: String = about
        .iter()
        .map(|(name, value)| format!("<meta name=\"{}\" content=\"{}\">\n", safe(name), safe(value)))
        .collect();
    let styles: String =
        STYLES.iter().map(|name| format!("<link rel=\"stylesheet\" href=\"{folder}{name}\">\n")).collect();
    Answer::page(format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <meta name=\"color-scheme\" content=\"light dark\">\n{about}<title>{title}</title>\n\
         <link rel=\"icon\" href=\"/icon.svg\" type=\"image/svg+xml\">\n{styles}\
         <script type=\"module\" src=\"{folder}{SCRIPT}\"></script>\n</head>\n\
         <body>\n<div id=\"app\"></div>\n\
         <noscript>This page needs its own script to show anything.</noscript>\n</body>\n</html>\n"
    ))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "this only runs in tests")]
mod tests {
    use super::*;

    /// Scenario: web-build: Only Rust is there
    #[test]
    fn a_page_asks_only_for_files_that_are_in_the_program() {
        let page = String::from_utf8(built_page("Tea & <milk>", "/built/", &[("answers", "\"<b>")]).body);
        let page = page.unwrap();
        assert!(page.contains("<title>Tea &amp; &lt;milk></title>"), "{page}");
        assert!(page.contains("<meta name=\"answers\" content=\"&quot;&lt;b>\">"), "{page}");
        let asked: Vec<_> = page.split('"').filter_map(|part| part.strip_prefix("/built/")).collect();
        assert_eq!(asked.len(), 1 + STYLES.len(), "{page}");
        for name in asked {
            assert!(!built(name, false).unwrap().body.is_empty(), "{name}");
        }
        assert!(!page.contains("http"), "{page}");
    }

    #[test]
    fn a_file_has_its_kind_and_no_other_name_gives_one() {
        for (name, bytes, packed) in FILES {
            let answer = built(name, false).unwrap();
            let kind = header(&answer, "Content-Type").unwrap();
            let wanted = match name.rsplit_once('.').unwrap().1 {
                "js" => "text/javascript",
                "css" => "text/css",
                "txt" => "text/plain",
                "bcmap" | "pfb" | "wasm" => "application/octet-stream",
                "webp" => "image/webp",
                _ => "image/svg+xml",
            };
            assert!(kind.starts_with(wanted), "{name}: {kind}");
            assert_eq!(answer.body.as_slice(), *bytes, "{name}");
            assert_eq!(header(&answer, "Content-Encoding"), None, "{name}");
            let answer = built(name, true).unwrap();
            assert_eq!(header(&answer, "Content-Type").as_deref(), Some(kind.as_str()), "{name}");
            assert!(packed.starts_with(&[0x1f, 0x8b]), "{name}");
            // Whoever takes packed files never gets the larger of the two.
            let (sent, is_packed) =
                if packed.len() < bytes.len() { (*packed, Some("gzip")) } else { (*bytes, None) };
            assert_eq!(answer.body.as_slice(), sent, "{name}");
            assert_eq!(header(&answer, "Content-Encoding").as_deref(), is_packed, "{name}");
            // A file that is worth a request of its own is worth packing. The maps of letters are packed in their own way.
            // A picture is already packed, and packing it again would only make it larger.
            let is_dense = name.ends_with(".bcmap") || name.ends_with(".webp");
            assert!(is_packed.is_some() || is_dense || bytes.len() < 200, "{name}");
        }
        for name in ["", "list.rs", "../built/list.rs", "main.js", "app/main.tsx"] {
            assert!(built(name, true).is_none(), "{name}");
        }
    }

    /// A picture of the app is a WebP under the app's own rules, and is asked for again after a new capture.
    #[test]
    fn a_picture_is_a_webp_of_its_own() {
        let answer = Answer::picture(vec![0x52, 0x49, 0x46, 0x46]);
        assert_eq!(header(&answer, "Content-Type").as_deref(), Some("image/webp"));
        assert_eq!(header(&answer, "Cache-Control").as_deref(), Some("no-store"));
        assert!(header(&answer, "Content-Security-Policy").unwrap().contains("img-src 'self' blob:"));
        assert_eq!(header(&answer, "X-Content-Type-Options").as_deref(), Some("nosniff"));
    }

    /// A name with a mark never gets another content. Everything else is asked for each time.
    #[test]
    fn only_a_file_with_a_mark_in_its_name_is_kept() {
        for (name, ..) in FILES {
            let kept = header(&built(name, true).unwrap(), "Cache-Control").unwrap();
            // The licences and the tour's pictures keep their names when their content is made again, so they are asked for each time.
            let is_fixed = *name == "licences.txt" || name.ends_with(".webp");
            assert_eq!(kept.contains("immutable"), !is_fixed, "{name}: {kept}");
            assert_eq!(kept == "no-store", !has_mark(name), "{name}: {kept}");
        }
        assert_eq!(header(&built_page("Tea", "/built/", &[]), "Cache-Control").as_deref(), Some("no-store"));
        assert!(has_mark("main-CMcGutQ5.css") && has_mark("main-Dr-GSSN9.js"));
        assert!(!has_mark("licences.txt") && !has_mark("main-Dr.js") && !has_mark("main.js"));
    }

    /// A dash and eight signs, of which any can be a dash too.
    fn has_mark(name: &str) -> bool {
        // A picture keeps its fixed name when it is taken again, so it never has the mark of a hashed file.
        if name.ends_with(".webp") {
            return false;
        }
        let own = name.rsplit_once('.').unwrap().0;
        own.len() > 9 && own.as_bytes()[own.len() - 9] == b'-'
    }

    fn header(answer: &Answer, wanted: &str) -> Option<String> {
        answer.headers().into_iter().find(|(name, _)| *name == wanted).map(|(_, value)| value)
    }

    /// Scenario: web-build: A person looks for the licences
    #[test]
    fn the_licences_of_the_packages_are_there() {
        let text = String::from_utf8(built("licences.txt", false).unwrap().body).unwrap();
        for name in ["react 19", "react-dom 19", "@base-ui/react 1", "prosemirror-view 1", "scheduler 0"] {
            assert!(text.contains(&format!("==== {name}")), "{name}");
        }
        assert!(text.matches("Permission is hereby granted").count() >= 30);
    }

    /// Everyone can read these files, and two computers have to build the same ones.
    #[test]
    fn no_file_says_on_which_computer_or_when_it_was_built() {
        let own = env!("CARGO_MANIFEST_DIR");
        for (name, bytes, _) in FILES {
            // A picture is binary, and a screenshot may show a date of what it shows. It still must not carry a path of
            // the computer that built it. Text files keep the whole check below, the date included.
            if name.ends_with(".webp") {
                assert!(
                    bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP"),
                    "{name} is not a WebP picture"
                );
                for folder in ["Users", "home", "private"] {
                    let told = format!("/{folder}/");
                    assert!(
                        !bytes.windows(told.len()).any(|at| at == told.as_bytes()),
                        "{name} holds {told}"
                    );
                }
                for told in ["C:\\", "file://", "node_modules", "sourceMappingURL", own] {
                    assert!(
                        !bytes.windows(told.len()).any(|at| at == told.as_bytes()),
                        "{name} holds {told}"
                    );
                }
                continue;
            }
            let text = String::from_utf8_lossy(bytes);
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
