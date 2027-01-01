//! Builds the browser part of the app from `web/`, and compares it with the files that are in the program.
//!
//! The built files are in the repository, so that nobody needs Node to build the program.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::Value;

use crate::step;

const BUILT: &str = "crates/review/built";
/// Where Vite writes. The names are in `web/vite.config.ts`.
const FRESH: &str = "target/web-app";
const PACKED: &str = "target/web-packed";
const LIST: &str = "list.rs";
const LICENCES: &str = "licences.txt";
const ENTRY: &str = "app/main.tsx";

/// How many bytes may come before a page can be read, packed with gzip. Raising it needs the owner.
const FIRST_LOAD: usize = 200_000;
/// The same for a part that comes later, such as the editor.
const LATER_LOAD: usize = 160_000;
/// The part that shows a PDF. It comes only when somebody opens one.
const PDF_READER: &str = "app/pdf/index.tsx";
/// Its own limit, for nothing else. The owner allowed exactly this on 30 December 2026.
const PDF_LOAD: usize = 530_000;
/// What every PDF loads. All else that comes along with the reader comes only when a file needs it. It stands in `parts` of
/// `web/packages.json`, and each has the limit of any other part.
const FOR_EACH_PDF: &[&str] = &["pdf.js", "inside.js", "pdf.worker.min.js"];

/// The files of a build by their names.
type Files = BTreeMap<String, Vec<u8>>;

/// Builds the app and puts it into the program.
pub fn write(root: &Path) -> Result<(), String> {
    let fresh = build(root)?;
    let folder = root.join(BUILT);
    let said = |error: std::io::Error| format!("{BUILT}: {error}");
    let old = read(&folder)?;
    fs::create_dir_all(&folder).map_err(said)?;
    for name in old.keys().filter(|name| !fresh.contains_key(*name)) {
        fs::remove_file(folder.join(name)).map_err(said)?;
    }
    for (name, bytes) in fresh.iter().filter(|(name, bytes)| old.get(*name) != Some(bytes)) {
        fs::write(folder.join(name), bytes).map_err(said)?;
    }
    println!("{BUILT} has {} files", fresh.len());
    Ok(())
}

/// Builds the app again and fails if the program has something else.
pub fn compare(root: &Path) -> Result<(), String> {
    if !root.join("web/node_modules/.bin/vite").exists() {
        let missing = "== app\nThe packages below `web` are not installed, so the files of the app were not \
                       compared with their source";
        // The owner has not allowed the download there yet: see `.github/workflows/verify.yml`.
        if std::env::var_os("CI").is_some() {
            println!("{missing}. This is known here, and it is NOT a pass.");
            return Ok(());
        }
        return Err(format!("{missing}: run `pnpm install`"));
    }
    let (built, fresh) = (read(&root.join(BUILT))?, build(root)?);
    let mut wrong = differences(&built, &fresh);
    wrong.extend(unlike(root)?);
    if wrong.is_empty() { Ok(()) } else { Err(wrong.join("\n")) }
}

fn differences(built: &Files, fresh: &Files) -> Vec<String> {
    let names: BTreeSet<_> = built.keys().chain(fresh.keys()).collect();
    let judge = |name: &&String| {
        let problem = match (built.get(*name), fresh.get(*name)) {
            (Some(one), Some(other)) if one == other => return None,
            // Another Node may pack the same content in another way. `unlike` looks at what is in it.
            (Some(_), Some(_)) if name.ends_with(".gz") => return None,
            (Some(_), Some(_)) => "is not what its source gives",
            (Some(_), None) => "comes from no source",
            _ => "is missing",
        };
        Some(format!("{BUILT}/{name} {problem}: run `cargo xtask app`, and never change it by hand"))
    };
    names.iter().filter_map(judge).collect()
}

fn build(root: &Path) -> Result<Files, String> {
    step(root, "app types", "web/node_modules/.bin/tsc", &["--noEmit", "--project", "web"])?;
    // Once more, without the words of a browser: a view knows no page and no element.
    step(
        root,
        "app types of the views",
        "web/node_modules/.bin/tsc",
        &["--noEmit", "--project", "web/views"],
    )?;
    step(root, "app tests", "web/node_modules/.bin/vitest", &["run", "--root", "web", "--reporter", "dot"])?;
    step(root, "app", "web/node_modules/.bin/vite", &["build", "web", "--logLevel", "warn"])?;
    let mut files = read(&root.join(FRESH))?;
    let manifest = files.remove("manifest.json").ok_or("Vite wrote no manifest.json")?;
    let manifest: Value = serde_json::from_slice(&manifest).map_err(|error| error.to_string())?;
    let loads = Loads::read(&manifest)?;
    let packages = fs::read_to_string(root.join("web/packages.json")).map_err(|error| error.to_string())?;
    let packages: Value = serde_json::from_str(&packages).map_err(|error| error.to_string())?;
    let wrong = unnamed(&files.keys().map(String::as_str).collect::<Vec<_>>(), &parts(&packages));
    if !wrong.is_empty() {
        return Err(wrong.join("\n"));
    }
    let licences = licences(root, &packages)?;
    fs::write(root.join(FRESH).join(LICENCES), &licences).map_err(|error| error.to_string())?;
    files.insert(LICENCES.into(), licences.into());
    let mut packed = pack(root)?;
    packed.retain(|name, _| files.contains_key(name));
    let heavy = loads.too_heavy(
        &packed.iter().map(|(name, bytes)| (name.clone(), bytes.len())).collect(),
        &parts(&packages),
    );
    if !heavy.is_empty() {
        return Err(heavy.join("\n"));
    }
    let list = list(&loads, &files);
    files.extend(packed.into_iter().map(|(name, bytes)| (format!("{name}.gz"), bytes)));
    files.insert(LIST.into(), list.into());
    Ok(files)
}

fn read(folder: &Path) -> Result<Files, String> {
    if !folder.exists() {
        return Ok(Files::new());
    }
    let files = crate::notes::plain_files(folder).map_err(|error| error.to_string())?;
    let read = |file: std::path::PathBuf| {
        let name = file.file_name().unwrap_or_default().to_string_lossy().into_owned();
        fs::read(&file).map(|bytes| (name, bytes)).map_err(|error| format!("{}: {error}", file.display()))
    };
    files.into_iter().map(read).collect()
}

/// Which files belong together.
struct Loads {
    script: String,
    styles: BTreeSet<String>,
    /// What comes with the page, then each part that comes later, by its source.
    first: BTreeSet<String>,
    later: BTreeMap<String, BTreeSet<String>>,
}

impl Loads {
    fn read(manifest: &Value) -> Result<Self, String> {
        let entry = &manifest[ENTRY];
        let script = entry["file"].as_str().ok_or_else(|| format!("Vite built nothing from {ENTRY}"))?;
        let mut styles = BTreeSet::new();
        let first = together(manifest, ENTRY, &mut styles);
        let is_later = |one: &Value| one["isDynamicEntry"] == true;
        let later = manifest.as_object().into_iter().flatten().filter(|(_, one)| is_later(one));
        let later = later.map(|(source, _)| {
            let all = together(manifest, source, &mut BTreeSet::new());
            (source.clone(), all.difference(&first).cloned().collect())
        });
        let later = later.collect();
        Ok(Self { script: script.to_owned(), styles, first, later })
    }

    fn too_heavy(&self, sizes: &BTreeMap<String, usize>, parts: &[&str]) -> Vec<String> {
        let judge = |what: &str, files: &BTreeSet<String>, most: usize| {
            let size: usize = files.iter().filter_map(|file| sizes.get(file)).sum();
            println!("{what}: {size} bytes packed, of {most}");
            let over = size.checked_sub(most).filter(|over| *over > 0)?;
            let each: Vec<_> = files
                .iter()
                .map(|file| format!("{file} {}", sizes.get(file).copied().unwrap_or(0)))
                .collect();
            Some(format!("{what} is {over} bytes over its budget of {most}: {}", each.join(", ")))
        };
        let first = judge("the first load", &self.first, FIRST_LOAD);
        let mut wrong: Vec<String> = first.into_iter().collect();
        for (source, files) in &self.later {
            if source != PDF_READER {
                wrong.extend(judge(source, files, LATER_LOAD));
                continue;
            }
            let is_for_each = |file: &&String| FOR_EACH_PDF.contains(&&*plain_name(file));
            let (each, others): (BTreeSet<_>, BTreeSet<_>) =
                files.iter().cloned().partition(|file| is_for_each(&file));
            wrong.extend(judge(source, &each, PDF_LOAD));
            for file in others {
                if !parts.iter().any(|part| fits(part, &plain_name(&file))) {
                    wrong.push(format!(
                        "{file} comes along with {source} and has no limit: name it in FOR_EACH_PDF in xtask/src/app.rs if \
                         every PDF loads it, or else in `parts` of web/packages.json"
                    ));
                } else if let Some(over) =
                    sizes.get(&file).and_then(|size| size.checked_sub(LATER_LOAD)).filter(|over| *over > 0)
                {
                    wrong.push(format!("{file} is {over} bytes over its budget of {LATER_LOAD}"));
                }
            }
        }
        wrong
    }
}

/// A file with everything that it needs at once, and with all that came along with it, such as a font or a worker.
fn together(manifest: &Value, source: &str, styles: &mut BTreeSet<String>) -> BTreeSet<String> {
    let (mut found, mut next, mut seen) = (BTreeSet::new(), vec![source], BTreeSet::new());
    while let Some(source) = next.pop() {
        if !seen.insert(source) {
            continue;
        }
        let texts =
            |name: &str| manifest[source][name].as_array().into_iter().flatten().filter_map(Value::as_str);
        found.extend(manifest[source]["file"].as_str().map(str::to_owned));
        styles.extend(texts("css").map(str::to_owned));
        found.extend(texts("css").map(str::to_owned));
        found.extend(texts("assets").map(str::to_owned));
        next.extend(texts("imports"));
    }
    found
}

/// Each file as it is sent. Node packs it, because nothing else here can.
fn pack(root: &Path) -> Result<Files, String> {
    // The tenth byte names the system that packed it, and here it names none.
    const SCRIPT: &str = "const fs = require('fs'), zlib = require('zlib'), [from, to] = process.argv.slice(1); \
                          fs.rmSync(to, { recursive: true, force: true }); fs.mkdirSync(to, { recursive: true }); \
                          for (const name of fs.readdirSync(from)) { \
                          const all = zlib.gzipSync(fs.readFileSync(from + '/' + name), { level: 9 }); \
                          all[9] = 255; fs.writeFileSync(to + '/' + name, all); }";
    node(SCRIPT, &[&root.join(FRESH), &root.join(PACKED)])?;
    read(&root.join(PACKED))
}

/// The packed files in the program that hold something else than the plain ones beside them.
fn unlike(root: &Path) -> Result<Vec<String>, String> {
    const SCRIPT: &str = "const fs = require('fs'), zlib = require('zlib'), at = process.argv[1] + '/'; \
                          const same = (name) => { try { return zlib.gunzipSync(fs.readFileSync(at + name)) \
                          .equals(fs.readFileSync(at + name.slice(0, -3))); } catch { return false; } }; \
                          for (const name of fs.readdirSync(at)) \
                          if (name.endsWith('.gz') && !same(name)) console.log(name);";
    let said = node(SCRIPT, &[&root.join(BUILT)])?;
    let say = |name: &str| {
        format!("{BUILT}/{name} holds something else than the file without `.gz`: run `cargo xtask app`")
    };
    Ok(said.lines().map(say).collect())
}

fn node(script: &str, given: &[&Path]) -> Result<String, String> {
    let said = Command::new("node").args(["-e", script]).args(given).output();
    let said = said.map_err(|error| format!("`node` did not start: {error}"))?;
    if said.status.success() {
        Ok(String::from_utf8_lossy(&said.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&said.stderr).into_owned())
    }
}

/// The name of a built file without the dash and the eight signs that Vite puts into it.
fn plain_name(name: &str) -> String {
    let (own, kind) = name.rsplit_once('.').unwrap_or((name, ""));
    format!("{}.{kind}", own.get(..own.len().saturating_sub(9)).unwrap_or(own))
}

/// Whether a part in `web/packages.json` means the file with this name.
fn fits(part: &str, name: &str) -> bool {
    part.strip_prefix('*').map_or(part == name, |end| name.ends_with(end))
}

/// What is wrong between the built files and the parts that `web/packages.json` names. The licence of a package is that of
/// its code. A file of another kind came along inside of one, and can have another licence.
fn unnamed(built: &[&str], parts: &[&str]) -> Vec<String> {
    // A capture of the tour is ours: the app made it, and no package carries a licence for it.
    let is_ours = |kind: &str| ["js", "css", "svg", "txt", "webp"].contains(&kind);
    let is_theirs = |name: &&&str| !is_ours(name.rsplit_once('.').map_or("", |(_, kind)| kind));
    let files: Vec<String> = built.iter().filter(is_theirs).map(|name| plain_name(name)).collect();
    let lost = files.iter().filter(|name| !parts.iter().any(|part| fits(part, name))).map(|name| {
        format!("{name} comes along with a package; name it with its licence in `parts` of web/packages.json")
    });
    let gone = parts
        .iter()
        .filter(|part| !files.iter().any(|name| fits(part, name)))
        .map(|part| format!("no built file is {part}; take it out of `parts` of web/packages.json"));
    lost.chain(gone).collect()
}

/// The parts that the list names, of all packages in the app.
fn parts(list: &Value) -> Vec<&str> {
    let packages = list.as_array().into_iter().flatten().filter(|one| one["in"] == "app");
    packages
        .filter_map(|one| one["parts"].as_array())
        .flatten()
        .filter_map(|part| part["file"].as_str())
        .collect()
}

/// The licence texts of every package that is in the app.
fn licences(root: &Path, list: &Value) -> Result<String, String> {
    let store = root.join("node_modules/.pnpm");
    let installed: Vec<String> = fs::read_dir(&store)
        .map_err(|error| format!("{}: {error}", store.display()))?
        .filter_map(|one| Some(one.ok()?.file_name().to_string_lossy().into_owned()))
        .collect();
    let mut all = String::from("The app that runs in the browser holds these packages.\n");
    for one in list.as_array().into_iter().flatten().filter(|one| one["in"] == "app") {
        let (name, version) = (one["name"].as_str().unwrap_or(""), one["version"].as_str().unwrap_or(""));
        let folder = format!("{}@{version}", name.replace('/', "+"));
        let is_it = |other: &&String| **other == folder || other.starts_with(&format!("{folder}_"));
        let folder =
            installed.iter().filter(is_it).min().ok_or(format!("{name} {version} is not installed"))?;
        let folder = store.join(folder).join("node_modules").join(name);
        let files = crate::notes::plain_files(&folder).map_err(|error| error.to_string())?;
        let mut texts: Vec<_> = files
            .into_iter()
            .filter(|file| {
                let name = file.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
                name.contains("licen") || name.starts_with("notice")
            })
            .collect();
        texts.sort();
        if texts.is_empty() {
            return Err(format!("{name} {version} has no licence text, and the app has to carry it"));
        }
        all += &format!("\n==== {name} {version} ({}) ====\n", one["licence"].as_str().unwrap_or(""));
        for text in texts {
            let text = fs::read_to_string(&text).map_err(|error| format!("{}: {error}", text.display()))?;
            all += &format!("\n{}\n", text.replace("\r\n", "\n").trim());
        }
        for part in one["parts"].as_array().into_iter().flatten() {
            let of = |name: &str| part[name].as_str().unwrap_or("");
            all += &format!("\n---- {} ({}) ----\n", of("file"), of("licence"));
            for text in part["texts"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                let text = folder.join(text);
                let text =
                    fs::read_to_string(&text).map_err(|error| format!("{}: {error}", text.display()))?;
                all += &format!("\n{}\n", text.replace("\r\n", "\n").trim());
            }
        }
    }
    Ok(all)
}

/// The files as Rust.
fn list(loads: &Loads, files: &Files) -> String {
    let styles: Vec<_> = loads.styles.iter().map(|name| format!("{name:?}")).collect();
    let files: String = files
        .keys()
        .map(|name| {
            format!("    ({name:?}, include_bytes!({name:?}), include_bytes!({:?})),\n", format!("{name}.gz"))
        })
        .collect();
    format!(
        "// Written by `cargo xtask app`. Never change it by hand.\n\n\
         /// The script that a page of the app starts with.\n\
         pub const SCRIPT: &str = {:?};\n\
         /// The styles that a page of the app starts with.\n\
         pub const STYLES: &[&str] = &[{}];\n\
         /// Every built file by its name, plain and packed with gzip.\n\
         pub const FILES: &[(&str, &[u8], &[u8])] = &[\n{files}];\n",
        loads.script,
        styles.join(", "),
    )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn files(all: &[(&str, &str)]) -> Files {
        all.iter().map(|(name, text)| ((*name).to_owned(), text.as_bytes().to_vec())).collect()
    }

    /// Scenario: web-build: Someone forgot to build
    #[test]
    fn a_changed_source_names_every_file_that_is_old() {
        let built = files(&[("list.rs", "1"), ("main-A.js", "one")]);
        let wrong = differences(&built, &files(&[("list.rs", "2"), ("main-B.js", "two")]));
        assert_eq!(wrong.len(), 3, "{wrong:?}");
        for (one, name) in
            wrong.iter().zip(["list.rs is not", "main-A.js comes from no", "main-B.js is missing"])
        {
            assert!(one.contains(name) && one.contains("run `cargo xtask app`"), "{one}");
        }
    }

    /// Scenario: web-build: Someone changed a built file by hand
    #[test]
    fn one_changed_byte_is_named() {
        let fresh = files(&[("list.rs", "1"), ("main-A.js", "one")]);
        assert!(differences(&fresh, &fresh).is_empty());
        let wrong = differences(&files(&[("list.rs", "1"), ("main-A.js", "onE")]), &fresh);
        assert_eq!(wrong.len(), 1);
        assert!(
            wrong[0].starts_with("crates/review/built/main-A.js is not what its source gives"),
            "{wrong:?}"
        );
    }

    #[test]
    fn a_file_that_came_along_is_named_with_its_licence() {
        let built = [
            "main-A1B2C3D4.js",
            "main-A1B2C3D4.css",
            "licences.txt",
            "UTF-16-H-D7xz-vZN.bcmap",
            "a-BUnLb-NU.wasm",
            "tour-1-write-a-page.webp",
        ];
        assert_eq!(unnamed(&built, &["*.bcmap", "a.wasm"]), [""; 0]);
        let wrong = unnamed(&built, &["*.bcmap"]);
        assert!(wrong.len() == 1 && wrong[0].starts_with("a.wasm comes along"), "{wrong:?}");
        let wrong = unnamed(&built, &["*.bcmap", "a.wasm", "b.pfb"]);
        assert!(wrong.len() == 1 && wrong[0].contains("no built file is b.pfb"), "{wrong:?}");
        let list = serde_json::json!([{"in": "app", "parts": [{"file": "a.wasm"}]}, {"in": "app"},
            {"in": "builders", "parts": [{"file": "b.wasm"}]}]);
        assert_eq!(parts(&list), ["a.wasm"]);
    }

    /// The same content can be packed in more than one way, and one that nobody packed is still missing.
    #[test]
    fn a_packed_file_is_judged_by_what_is_in_it() {
        let fresh = files(&[("main-A.js", "one"), ("main-A.js.gz", "packed here")]);
        assert!(
            differences(&files(&[("main-A.js", "one"), ("main-A.js.gz", "packed there")]), &fresh).is_empty()
        );
        assert_eq!(differences(&files(&[("main-A.js", "one")]), &fresh).len(), 1);

        let root = std::env::temp_dir().join(format!("factkeep-packed-{}", std::process::id()));
        let built = root.join(BUILT);
        fs::create_dir_all(&built).unwrap();
        fs::create_dir_all(root.join(FRESH)).unwrap();
        for folder in [&built, &root.join(FRESH)] {
            fs::write(folder.join("main-A.js"), "one").unwrap();
        }
        // Without Node nothing can be packed, and nothing is compared.
        if Command::new("node").arg("--version").output().is_err() {
            return;
        }
        fs::write(built.join("main-A.js.gz"), &pack(&root).unwrap()["main-A.js"]).unwrap();
        assert_eq!(unlike(&root).unwrap(), [""; 0]);
        fs::write(built.join("main-A.js"), "two").unwrap();
        let wrong = unlike(&root).unwrap();
        fs::remove_dir_all(&root).unwrap();
        assert!(wrong.len() == 1 && wrong[0].contains("main-A.js.gz holds something else"), "{wrong:?}");
    }

    fn manifest() -> Value {
        json!({
            "app/main.tsx": {"file": "main-A.js", "css": ["main-A.css"], "isEntry": true, "imports": ["_shared.js"],
                "dynamicImports": ["app/page/editor/index.ts"]},
            "_shared.js": {"file": "shared-B.js", "css": ["shared-B.css"], "imports": ["_shared.js"]},
            "app/page/editor/index.ts": {"file": "editor-C.js", "isDynamicEntry": true, "imports": ["_shared.js"]},
        })
    }

    #[test]
    fn a_page_starts_with_all_that_it_needs_at_once() {
        let loads = Loads::read(&manifest()).unwrap();
        assert_eq!(loads.script, "main-A.js");
        assert_eq!(loads.styles.iter().collect::<Vec<_>>(), ["main-A.css", "shared-B.css"]);
        let written = list(&loads, &files(&[("main-A.js", "")]));
        assert!(
            written
                .contains("(\"main-A.js\", include_bytes!(\"main-A.js\"), include_bytes!(\"main-A.js.gz\"))"),
            "{written}"
        );
        assert!(Loads::read(&json!({})).is_err());
    }

    /// The size of a file that both need counts only for the first load.
    #[test]
    fn a_load_that_is_too_heavy_is_named_with_its_files() {
        let loads = Loads::read(&manifest()).unwrap();
        let sizes = |main: usize, editor: usize| {
            let all = [("main-A.js", main), ("shared-B.js", 100_000), ("editor-C.js", editor)];
            all.into_iter().map(|(name, size)| (name.to_owned(), size)).collect()
        };
        assert!(loads.too_heavy(&sizes(100_000, 160_000), &[]).is_empty());
        let wrong = loads.too_heavy(&sizes(100_007, 160_009), &[]);
        assert_eq!(wrong.len(), 2, "{wrong:?}");
        assert!(
            wrong[0].contains("the first load is 7 bytes over") && wrong[0].contains("shared-B.js 100000")
        );
        assert!(wrong[1].contains("editor/index.ts is 9 bytes over"), "{wrong:?}");
    }

    /// A font or a program that comes along with a part is downloaded too.
    #[test]
    fn what_comes_along_with_a_part_counts() {
        let manifest = json!({
            ENTRY: {"file": "main-A.js", "isEntry": true, "imports": ["_shared.js"]},
            "_shared.js": {"file": "shared-B.js", "assets": ["sign-S.woff2"]},
            "app/files/index.tsx": {"file": "part-C.js", "isDynamicEntry": true, "imports": ["_shared.js", "_own.js"]},
            "_own.js": {"file": "own-D.js", "assets": ["one-E.wasm", "sign-S.woff2"]},
        });
        let part = |along: usize| {
            let sizes = [("sign-S.woff2", 2), ("part-C.js", 1_000), ("one-E.wasm", along)];
            let sizes = sizes.into_iter().map(|(name, size)| (name.to_owned(), size)).collect();
            // A name in the list helps nobody but the PDF reader.
            Loads::read(&manifest).unwrap().too_heavy(&sizes, &["one.wasm", "*.wasm"])
        };
        assert_eq!(part(159_000), [""; 0]);
        let wrong = part(159_001);
        assert!(wrong.len() == 1 && wrong[0].contains("is 1 bytes over its budget of 160000"), "{wrong:?}");
        assert!(wrong[0].contains("one-E.wasm 159001"), "{wrong:?}");
    }

    /// What each PDF needs has one limit, and each file that only some need has another. Nothing falls out of both.
    #[test]
    fn only_the_pdf_reader_may_have_more() {
        let judge = |worker: usize, map: usize, scan: usize, assets: &[&str]| {
            let manifest = json!({
                ENTRY: {"file": "main-A1B2C3D4.js", "isEntry": true},
                PDF_READER: {"file": "pdf-A1B2C3D4.js", "isDynamicEntry": true, "assets": assets},
            });
            let sizes = [
                ("pdf-A1B2C3D4.js", 4_000),
                ("inside-A1B2C3D4.js", 100_000),
                ("pdf.worker.min-A1B2C3D4.js", worker),
                ("V-A1B2C3D4.bcmap", map),
                ("H-A1B2C3D4.bcmap", 160_000),
                ("scan-A1B2C3D4.wasm", scan),
            ];
            let sizes = sizes.into_iter().map(|(name, size)| (name.to_owned(), size)).collect();
            Loads::read(&manifest).unwrap().too_heavy(&sizes, &["*.bcmap", "scan.wasm"])
        };
        let all = [
            "inside-A1B2C3D4.js",
            "pdf.worker.min-A1B2C3D4.js",
            "V-A1B2C3D4.bcmap",
            "H-A1B2C3D4.bcmap",
            "scan-A1B2C3D4.wasm",
        ];
        assert_eq!(judge(426_000, 160_000, 160_000, &all), [""; 0]);
        let wrong = judge(426_001, 160_000, 160_000, &all);
        assert!(wrong.len() == 1 && wrong[0].contains("is 1 bytes over its budget of 530000"), "{wrong:?}");
        assert!(!wrong[0].contains("bcmap"), "{wrong:?}");
        let wrong = judge(1, 160_001, 160_002, &all);
        assert_eq!(wrong.len(), 2, "{wrong:?}");
        assert!(
            wrong.iter().any(|one| one.contains("V-A1B2C3D4.bcmap is 1 bytes over its budget of 160000"))
        );
        assert!(
            wrong.iter().any(|one| one.contains("scan-A1B2C3D4.wasm is 2 bytes over its budget of 160000"))
        );
        // Whatever its size or its kind, a file that nobody thought of is named.
        for other in ["more-A1B2C3D4.js", "other-A1B2C3D4.wasm", "more-A1B2C3D4.css"] {
            let wrong = judge(1, 1, 1, &[&all[..], &[other]].concat());
            assert!(
                wrong.len() == 1 && wrong[0].contains(other) && wrong[0].contains("no limit"),
                "{wrong:?}"
            );
        }
    }
}
