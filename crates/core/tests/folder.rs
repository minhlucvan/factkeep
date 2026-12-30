//! What comes in from a folder of a person, what never leaves it, and what never goes back.

use factkeep_contract::{Folder, Key, LeftOut, Part, Version, is_views};
use factkeep_core::{
    Counting, Held, KeyLines, LeftIn, Step, added_key, folder_problem, gives_orders, goes_back, held_content,
    held_name, imports, is_key_file, is_page_of, joined_lines, looks_like_a_key, loose, page_key, page_path,
    part_of, step, takes_its_file_along, too_many_gone, twins,
};

fn key(text: &str) -> Key {
    Key::parse(text).expect("a key")
}

fn part(path: &str, to: &str) -> Part {
    Part { path: path.into(), to: key(to), files: 1 }
}

fn rule(parts: &[(&str, &str)], stays_out: &[&str]) -> Folder {
    let out = |path: &&str| LeftOut { path: (*path).into(), why: "private".into() };
    Folder {
        parts: parts.iter().map(|(path, to)| part(path, to)).collect(),
        out: stays_out.iter().map(out).collect(),
        held: None,
        office: false,
        kept_by: key("agents/admin"),
    }
}

/// Random letters, put together here so that no scanner takes this file for a leak.
fn random(length: usize) -> String {
    "Zq7Rt2Kv9Xw4Lm8Np3Bc6Df1Gh5Js0Ty".chars().cycle().take(length).collect()
}

#[test]
fn only_what_the_rule_names_comes_in() {
    let rule = rule(&[("notes", "wiki/notes"), ("README.md", "wiki/readme")], &["notes/private"]);
    assert_eq!(folder_problem(&rule), None);
    for (path, to) in
        [("notes/a.md", "wiki/notes"), ("notes/b/c.md", "wiki/notes"), ("README.md", "wiki/readme")]
    {
        assert_eq!(part_of(&rule, path).unwrap().to, key(to), "{path}");
    }
    for path in [
        "notes-2/a.md",
        "a.md",
        "notes/private/a.md",
        "notes/private",
        "README.md.bak",
        "x/notes/a.md",
        "Notes/a.md",
    ] {
        assert_eq!(part_of(&rule, path), None, "{path}");
    }
}

/// Scenario: folder-sync: Folders side by side
#[test]
fn a_page_that_cannot_go_to_another_part_says_what_would_help() {
    let rule = rule(&[("Inbox", "wiki/inbox"), ("Projects", "wiki/projects")], &[]);
    let why = |to: &str| takes_its_file_along(&rule, "Inbox/tea.md", &key(to)).unwrap_err();
    assert!(
        why("wiki/projects/tea").contains("one part that holds both folders"),
        "{}",
        why("wiki/projects/tea")
    );
    // No rule would help here, so it only says where the page can go.
    assert!(why("shop/tea").ends_with("name a place at or below `wiki/inbox`"), "{}", why("shop/tea"));
    assert_eq!(takes_its_file_along(&rule, "Inbox/tea.md", &key("wiki/inbox/old/tea")), Ok(true));
}

#[test]
fn the_whole_folder_can_be_the_part() {
    let rule = rule(&[(".", "wiki")], &["old"]);
    assert_eq!(folder_problem(&rule), None);
    assert!(part_of(&rule, "a.md").is_some() && part_of(&rule, "b/c.md").is_some());
    assert!(part_of(&rule, "old/c.md").is_none());
}

#[test]
fn a_rule_that_leads_outside_or_mixes_parts_is_refused() {
    for (parts, stays_out, reason) in [
        (&[][..], &[][..], "no part"),
        (&[("../other", "wiki")], &[], "`..`"),
        (&[("/etc", "wiki")], &[], "empty name"),
        (&[(".ssh", "wiki")], &[], "dot"),
        (&[("a/.git/hooks", "wiki")], &[], "Git"),
        (&[("notes", "sys/tasks")], &[], "sys"),
        (&[("notes", "wiki"), ("notes/a", "other")], &[], "inside"),
        (&[("notes", "wiki"), ("plans", "wiki/plans")], &[], "inside"),
        (&[("notes", "wiki"), ("Notes", "other")], &[], "same name"),
        (&[(".", "wiki"), ("notes", "other")], &[], "inside"),
        (&[("notes", "wiki")], &["../x"], "`..`"),
    ] {
        let found = folder_problem(&rule(parts, stays_out)).unwrap_or_else(|| panic!("{parts:?} is taken"));
        assert!(found.contains(reason), "{parts:?}: {found}");
    }
}

#[test]
fn files_for_keys_and_hidden_ones_never_leave() {
    for path in
        [".env", "notes/.env.local", ".ssh/id_rsa", ".git/config", "notes/.obsidian/app.json", "a/.b/c.md"]
    {
        assert_eq!(held_name(path), Some(Held::Hidden), "{path}");
    }
    for path in [
        "id_rsa",
        "id_ed25519.pub",
        "keys/server.pem",
        "a/B.KEY",
        "vault.kdbx",
        "cert.p12",
        "prod.env",
        "env.production",
        "credentials",
        "credentials.json",
        "Credentials (1).csv",
        "client_secret_123-abc.apps.json",
        "my secrets.md",
        "Passwords.md",
        "api-keys.txt",
        "Mật khẩu.md",
        "mat_khau.txt",
        "service-account.json",
        "auth.json",
        "tokens.json",
        "token.txt",
        "logins.csv",
        "kubeconfig",
        "wallet.dat",
        "home.ovpn",
        "terraform.tfstate",
        "id_rsa/notes.md",
    ] {
        assert_eq!(held_name(path), Some(Held::KeyFile), "{path}");
    }
    // Whoever refuses only files for keys must not miss one that is also hidden or has a bad name.
    for path in [".env", "a/.env.local", ".ssh/id_rsa", ".vault.kdbx", "vault:.kdbx", "vault.kdbx ", ".netrc"]
    {
        assert!(is_key_file(path) && held_name(path).is_some(), "{path}");
    }
    for path in [".gitignore", ".obsidian/app.json", "a:b.md", ".environment.md", "env", "env/a.md"] {
        assert!(!is_key_file(path), "{path}");
    }
    for path in ["a:b.md", "a/con.md", "a\u{202e}b.md", "a /b.md"] {
        assert!(matches!(held_name(path), Some(Held::BadName(_))), "{path}");
    }
    for path in [
        "notes/a.md",
        "token costs.md",
        "The secret of good writing.md",
        "keyboard.md",
        "monkey.txt",
        "Chi tiêu/tháng 7.csv",
        "keynote.md",
        "accounting.md",
        "environment.md",
        "account plan.md",
    ] {
        assert_eq!(held_name(path), None, "{path}");
    }
}

#[test]
fn a_text_with_something_like_a_key_is_noticed() {
    let r = random;
    let with_key = [
        format!("-----BEGIN {} KEY-----\nabc", "OPENSSH PRIVATE"),
        format!("the key is sk-{}-api03-{}", "ant", r(40)),
        format!("sk-{}-{}", "proj", r(40)),
        format!("OPENAI sk-{}", r(48)),
        format!("({}{})", "ghp_", r(36)),
        format!("`{}_{}`", "github_pat", r(40)),
        format!("{}-1234-{}", "xoxb", r(24)),
        format!("{}{}", "AKIA", "ABCDEFGH23456789"),
        format!("{}{}", "AIza", r(35)),
        format!("{}_live_{}", "sk", r(24)),
        format!("{}_{}", "fk", r(43)),
        format!("Bot 123456789:{}", r(35)),
        format!("eyJ{}.eyJ{}.{}", r(30), r(30), r(30)),
        format!("postgres://ana:{}@db.example.com/shop", r(10)),
        format!("password: {}", r(10)),
        format!("| Password | {} |", r(10)),
        format!("- **API key**: `{}`", r(20)),
        format!("DB_PASSWORD={}", r(10)),
        format!("\"client_secret\": \"{}\"", r(20)),
        format!("Mật khẩu: {}", r(9)),
        "password: correct!horse".into(),
        "password: correct-horse-battery".into(),
        "| Mật khẩu | mưa-trên-phố |".into(),
        "DB_PASSPHRASE=Blue-teapot-window".into(),
    ];
    for text in &with_key {
        assert!(looks_like_a_key(text), "{text}");
        assert!(looks_like_a_key(&format!("# Plan\n\nÄ {text}\nmore\n")), "{text}");
    }
    for text in [
        "Use a password manager.",
        "secret: shop-door-lock",
        "token: name-of-token",
        "password: company-managed",
        "password: a-b-c",
        "password = settings.shop.password",
        "password: shop_door_password",
        "password: required",
        "| Password | string | required |",
        "token: the word of a model",
        "api_key: <your key>",
        "api_key = os.environ[\"KEY_1\"]",
        "api_key: ${API_KEY_2}",
        "tokens: 120000",
        "sk-learn is a library",
        "commit 83754b3c0ffee83754b3c0ffee83754b3c0ffee1",
        "https://example.com/a:b@c",
        "mail ana@example.com",
        "password: your-password-1",
        "task-1234567890abcdefghij",
        "The secret: work 2 hours",
        "Token: https://example.com/a1b2c3",
        "",
        "eyJ",
        "sk-",
        "://@",
    ] {
        assert!(!looks_like_a_key(text), "{text}");
    }
}

/// Text from a person can be long, and a rule that takes a second for each would stop the folder.
#[test]
fn a_long_text_is_looked_at_quickly() {
    for part in
        ["password:", "sk-", "eyJ", "://", "a", "|", "1", "://a:", "ä", "| ", "* ", ":", "password=a1 "]
    {
        let text = part.repeat(256 * 1024 / part.len());
        let start = std::time::Instant::now();
        looks_like_a_key(&text);
        assert!(start.elapsed().as_secs() < 5, "{part}: {:?}", start.elapsed());
    }
}

#[test]
fn only_text_and_pictures_leave() {
    let png = b"\x89PNG\r\n\x1a\nrest";
    for (path, bytes) in [
        ("a.md", &b"# Plan\r\n"[..]),
        ("a.md", "\u{feff}Chi tiêu".as_bytes()),
        ("a.csv", b"a,b\n"),
        ("a", b"words"),
        ("run.py", b"print(1)"),
        ("a.md", b""),
        ("a.png", png),
        ("a.JPG", b"\xff\xd8\xff\xe0"),
        ("a.gif", b"GIF89a.."),
        ("a.webp", b"RIFF1234WEBPVP8 "),
    ] {
        assert_eq!(held_content(path, bytes), None, "{path}");
    }
    for (path, bytes) in [
        ("a.pdf", &b"%PDF-1.7\n\xff\xfe"[..]),
        ("a.md", b"\xff\xfea\0b\0"),
        ("a.md", b"a\0b"),
        ("a.png", b"\x00\x01"),
        ("a.md", png),
        ("a.txt", b"caf\xe9"),
        ("a.zip", b"PK\x03\x04\x00"),
    ] {
        assert_eq!(held_content(path, bytes), Some(Held::NoText), "{path}");
    }
    let key = format!("password: {}", random(12));
    assert_eq!(held_content("a.md", key.as_bytes()), Some(Held::KeyInside));
    // The name of a picture does not hide a text with a key.
    assert_eq!(held_content("a.png", key.as_bytes()), Some(Held::KeyInside));
    assert_eq!(held_content("a.md", &vec![b'a'; 3 * 1024 * 1024]), Some(Held::TooLarge));
    // The reason never repeats what stands in the file.
    assert!(!Held::KeyInside.to_string().contains(&random(12)));
}

#[test]
fn orders_and_programs_are_never_written() {
    for path in [
        "CLAUDE.md",
        "a/claude.md",
        "Claude.local.md",
        "AGENTS.md",
        "agents.override.md",
        "SKILL.md",
        "a/GEMINI.md",
        // Computers that ignore case take these letters for `S` and `K`.
        "\u{17f}KILL.md",
        "S\u{212a}ILL.md",
        "skills/search/notes.md",
        "agents/writer/how.md",
        "Commands/go.md",
        "rules/a.md",
        "a/copilot-instructions.md",
        "style.instructions.md",
        "fix.prompt.md",
        "hooks/readme.md",
    ] {
        assert!(gives_orders(path), "{path}");
        assert!(!goes_back(path), "{path}");
    }
    for path in [
        "run.sh",
        "a.py",
        "Makefile",
        "package.json",
        "settings.json",
        "a.toml",
        "a.yml",
        "a.html",
        "a.svg",
        "a.js",
        "run",
        "a.command",
        "requirements.txt",
        "requirements-dev.txt",
        "CMakeLists.txt",
        "a.md.sh",
        "a.mdc",
        "a.mdx",
        "a.bat",
        ".md",
        "../a.md",
        "/a.md",
        "a/../b.md",
        ".hidden/a.md",
        "a//b.md",
        "passwords.md",
        "a.md\u{200b}",
        "a.md ",
        "a.md.",
        "a.md:x",
    ] {
        assert!(!goes_back(path), "{path}");
    }
    for path in [
        "notes/plan.md",
        "a.csv",
        "Chi tiêu/tháng 7.txt",
        "a.PNG",
        "agent plan.md",
        "a/skillful.md",
        "ruler.md",
    ] {
        assert!(goes_back(path), "{path}");
    }
}

/// `CLAUDE.md` can take in other files by name, and then they are orders too.
#[test]
fn a_file_that_orders_take_in_is_named() {
    let text = "Read @docs/how.md, @./b.md and (@../shared/c d.md).\nMail ana@example.com, @~/x.md, @/etc/x, @../../out.md\n@docs/an\\ other.md `@e.md`";
    let found = imports("sub/CLAUDE.md", text);
    for path in ["sub/docs/how.md", "sub/b.md", "sub/docs/an other.md", "sub/e.md"] {
        assert!(found.contains(&loose(path)), "{path}: {found:?}");
    }
    assert!(
        !found.iter().any(|path| path.contains("example") || path.contains("etc") || path.contains("out")),
        "{found:?}"
    );
    assert_eq!(loose("Docs/HÔW.md"), loose("docs/ho\u{302}w.md"));
}

/// The views of a collection are kept beside its pages, and no file may take their place.
#[test]
fn no_file_is_the_views_of_a_collection() {
    let part = Part { path: "notes".into(), to: key("wiki"), files: 1 };
    for path in ["notes/collection.views", "notes/teas/collection.views.md", "notes/Collection.Views.MD"] {
        for again in [false, true] {
            assert!(!is_views(&page_key(&part, path, again)), "{path}");
        }
        assert!(!is_page_of(&part, &key("wiki/collection.views"), path));
        assert!(!is_page_of(&part, &key("wiki/teas/collection.views"), path));
    }
}

#[test]
fn a_page_has_a_key_that_says_its_place() {
    let notes = part("Ghi chú", "wiki/notes");
    for (path, at) in [
        ("Ghi chú/Plan.md", "wiki/notes/plan"),
        ("Ghi chú/Kế hoạch/Tháng 7.md", "wiki/notes/ke-hoach/thang-7"),
        ("Ghi chú/Đơn.csv", "wiki/notes/don.csv"),
        ("Ghi chú/a & b (1).md", "wiki/notes/a-b-1"),
        ("Ghi chú/_x.md", "wiki/notes/x"),
        ("Ghi chú/Ke\u{302}\u{301}.md", "wiki/notes/ke"),
        ("Ghi chú/v1.2 plan.md", "wiki/notes/v1.2-plan"),
        ("Ghi chú/Straße.png", "wiki/notes/strasse.png"),
    ] {
        assert_eq!(page_key(&notes, path, false).as_str(), at, "{path}");
    }
    // What has no such letters keeps a name that no other file has.
    let [one, two] = ["Ghi chú/計画.md", "Ghi chú/報告.md"].map(|path| page_key(&notes, path, false));
    assert_ne!(one, two);
    let plain = page_key(&notes, "Ghi chú/Plan.md", true);
    assert!(
        plain.as_str().starts_with("wiki/notes/plan-") && plain != page_key(&notes, "Ghi chú/plan.md", true)
    );
    let long =
        page_key(&notes, &format!("Ghi chú/{}", format!("{}/", "a".repeat(250)).repeat(3) + "b.md"), false);
    assert!(long.as_str().len() <= 500 && long.as_str().split('/').all(|part| part.len() <= 240), "{long}");
    let readme = part("README.md", "wiki/start");
    assert_eq!(page_key(&readme, "README.md", false).as_str(), "wiki/start");
}

#[test]
fn a_page_that_began_in_the_space_gets_a_path() {
    let notes = part("Notes", "wiki/notes");
    assert_eq!(
        page_path(&notes, &key("wiki/notes/a/new-idea"), true).as_deref(),
        Some("Notes/a/new-idea.md")
    );
    assert_eq!(page_path(&notes, &key("wiki/notes/cat.png"), false).as_deref(), Some("Notes/cat.png"));
    assert_eq!(page_path(&notes, &key("wiki/notes"), true), None);
    assert_eq!(page_path(&notes, &key("wiki/other/a"), true), None);
    let all = part(".", "wiki");
    assert_eq!(page_path(&all, &key("wiki/a"), true).as_deref(), Some("a.md"));
}

/// A page that nobody ever approved: its file follows the newest version, as if both sides were equal partners.
#[test]
fn each_side_goes_to_the_other() {
    let (a, b, c) = (Some("a"), Some("b"), Some("c"));
    for (file, page, both, expected) in [
        (a, a, a, Step::Nothing),
        (b, a, a, Step::Send),
        (a, b, a, Step::Write),
        (b, b, a, Step::Nothing),
        (b, c, a, Step::Join),
        (None, a, a, Step::TrashPage),
        (a, None, a, Step::TrashFile),
        (None, b, a, Step::Ask),
        (b, None, a, Step::Ask),
        (None, None, a, Step::Nothing),
        (a, None, None, Step::Send),
        (None, a, None, Step::Write),
        (a, b, None, Step::Ask),
        (a, a, None, Step::Nothing),
        (None, None, None, Step::Nothing),
    ] {
        for is_ours in [true, false] {
            let left = both.map(|text| LeftIn { text: Some(text), version: Version(1), is_ours });
            let version = Version(if page == both { 1 } else { 2 });
            let follows = Some(Counting { text: page, version });
            assert_eq!(step(file, page, left, follows), expected, "{file:?} {page:?} {both:?} {is_ours}");
        }
    }
}

/// A page with a yes, or that had one. What stands in the file is `old`, `ok`, `new` or what a person `typed`.
#[test]
fn a_file_follows_what_was_approved() {
    let (old, ok, new, typed) = (Some("old"), Some("ok"), Some("new"), Some("typed"));
    let (ours, theirs) = (true, false);
    let left = |text, version, is_ours| Some(LeftIn { text, version: Version(version), is_ours });
    let is = |text, version| Some(Counting { text, version: Version(version) });
    let mut wrong = Vec::new();
    for (what, file, page, left, follows, expected) in [
        ("a change waits", ok, new, left(ok, 2, ours), is(ok, 2), Step::Nothing),
        (
            "a change waits, and they had typed the approved text",
            ok,
            new,
            left(ok, 2, theirs),
            is(ok, 2),
            Step::Nothing,
        ),
        ("the yes came", ok, new, left(ok, 2, ours), is(new, 3), Step::Write),
        (
            "the yes came, and they had typed the older text",
            ok,
            new,
            left(ok, 2, theirs),
            is(new, 3),
            Step::Write,
        ),
        ("an older version got the first yes", new, new, left(new, 3, ours), is(ok, 2), Step::Write),
        (
            "the same, and they had typed the newer one",
            new,
            new,
            left(new, 3, theirs),
            is(ok, 2),
            Step::Nothing,
        ),
        (
            "their text got a no, and another change waits",
            typed,
            new,
            left(typed, 3, theirs),
            is(ok, 2),
            Step::Nothing,
        ),
        ("a later one than theirs got a yes", typed, new, left(typed, 3, theirs), is(new, 4), Step::Write),
        ("every yes was taken back", new, new, left(new, 3, ours), None, Step::Nothing),
        ("the same, and a change waits", ok, new, left(ok, 3, ours), None, Step::Nothing),
        ("the same text came again", ok, ok, left(ok, 4, ours), is(ok, 2), Step::Nothing),
        ("the trash waits", ok, None, left(ok, 2, ours), is(ok, 2), Step::Nothing),
        ("the trash got its yes", ok, None, left(ok, 2, theirs), is(None, 3), Step::TrashFile),
        ("the yes to the trash was taken back", None, None, left(None, 3, ours), is(ok, 2), Step::Write),
        (
            "it came back out of the trash and waits",
            None,
            new,
            left(None, 3, ours),
            is(None, 3),
            Step::Nothing,
        ),
        (
            "they deleted it, and the trash waits or got a no",
            None,
            None,
            left(None, 3, theirs),
            is(ok, 2),
            Step::Nothing,
        ),
        (
            "the same, and the page came back and waits",
            None,
            new,
            left(None, 3, theirs),
            is(ok, 2),
            Step::Nothing,
        ),
        ("the same, and that got a yes", None, new, left(None, 3, theirs), is(new, 4), Step::Write),
        ("they typed", typed, ok, left(ok, 2, ours), is(ok, 2), Step::Send),
        ("they typed, and every yes is gone", typed, ok, left(ok, 2, ours), None, Step::Send),
        ("they typed while a change waits", typed, new, left(ok, 2, ours), is(ok, 2), Step::Join),
        ("they typed, and the yes came", typed, new, left(ok, 2, ours), is(new, 3), Step::Join),
        ("they typed what waits", new, new, left(ok, 2, ours), is(ok, 2), Step::Nothing),
        (
            "another computer wrote the approved text here",
            ok,
            new,
            left(old, 1, ours),
            is(ok, 2),
            Step::Nothing,
        ),
        ("stopped after an older text was written", ok, new, left(new, 3, ours), is(ok, 2), Step::Nothing),
        ("the same, and another change waits", ok, typed, left(new, 3, ours), is(ok, 2), Step::Nothing),
        (
            "stopped after the file went to an older trash",
            None,
            new,
            left(new, 3, ours),
            is(None, 2),
            Step::Nothing,
        ),
        ("the same, and another change waits", None, typed, left(new, 3, ours), is(None, 2), Step::Nothing),
        (
            "they deleted it, and the trash has an older yes",
            None,
            new,
            left(new, 3, theirs),
            is(None, 2),
            Step::TrashPage,
        ),
        ("they went back to the approved text", ok, typed, left(typed, 3, theirs), is(ok, 2), Step::Send),
        ("they typed while the trash waits", typed, None, left(ok, 2, ours), is(ok, 2), Step::Ask),
        ("they deleted it", None, ok, left(ok, 2, ours), is(ok, 2), Step::TrashPage),
        ("they deleted it while a change waits", None, new, left(ok, 2, ours), is(ok, 2), Step::Ask),
        ("they deleted it while the trash waits", None, None, left(ok, 2, ours), is(ok, 2), Step::Nothing),
        (
            "they wrote one again where both were gone",
            typed,
            None,
            left(None, 3, theirs),
            is(ok, 2),
            Step::Send,
        ),
        ("they wrote one, and the page came back", typed, new, left(None, 3, theirs), is(ok, 2), Step::Ask),
        ("a new computer", None, new, None, is(ok, 2), Step::Write),
        ("a new computer, and no yes counts", None, new, None, None, Step::Nothing),
        ("a new computer, and it is in the trash", None, new, None, is(None, 3), Step::Nothing),
        ("no record, and the file has what waits", new, new, None, is(ok, 2), Step::Nothing),
        ("no record, and the file has what was approved", ok, new, None, is(ok, 2), Step::Nothing),
        ("no record, and the file has something else", old, new, None, is(ok, 2), Step::Ask),
    ] {
        let does = step(file, page, left, follows);
        wrong.extend((does != expected).then(|| format!("{what}: {does:?} and not {expected:?}")));
    }
    assert_eq!(wrong, [""; 0]);
}

#[test]
fn many_files_that_are_gone_at_once_are_asked_about() {
    for (all, gone, asked) in [
        (300, 300, true),
        (300, 31, true),
        (300, 30, false),
        (150, 20, false),
        (150, 21, true),
        (300, 0, false),
        // A small part that is wholly gone can be a missing disk too.
        (5, 5, true),
        (2, 2, true),
        (1, 1, false),
        (5, 4, false),
        (0, 0, false),
    ] {
        assert_eq!(too_many_gone(all, gone), asked, "{gone} of {all}");
    }
}

/// Whoever may write a page can write any path into it.
#[test]
fn a_page_cannot_choose_its_file() {
    let notes = part("Notes", "wiki/notes");
    let again = page_key(&notes, "Notes/Plan A.md", true);
    for (at, path) in [
        (key("wiki/notes/plan-a"), "Notes/Plan A.md"),
        (again.clone(), "Notes/Plan A.md"),
        (key("wiki/notes/cat.png"), "Notes/Cat.png"),
    ] {
        assert!(is_page_of(&notes, &at, path), "{at} {path}");
    }
    for (at, path) in [
        (key("wiki/notes/x"), "Notes/Plan A.md"),
        (key("wiki/notes/x"), "../x"),
        (key("wiki/notes/x"), "other/x.md"),
        (key("wiki/notes/x"), ".claude/settings.json"),
        (key("wiki/notes/plan-a"), "Notes/sub/Plan A.md"),
        (again, "Notes/plan a.md"),
    ] {
        assert!(!is_page_of(&notes, &at, path), "{at} {path}");
    }
}

#[test]
fn two_names_that_differ_only_in_case_are_found() {
    let found = twins(["a/Plan.md", "a/plan.md", "b/plan.md", "A/PLAN.md", "Straße", "STRASSE", "a"]);
    let found: Vec<(&str, &str)> = found.iter().map(|(path, first)| (&**path, &**first)).collect();
    assert_eq!(found, [("A/PLAN.md", "a/Plan.md"), ("STRASSE", "Straße"), ("a/plan.md", "a/Plan.md")]);
    assert_eq!(Held::Twin("a/Plan.md".into()).to_string().matches("a/Plan.md").count(), 1);
}

#[test]
fn changes_that_do_not_touch_are_joined() {
    let base = "one\r\ntwo\nthree\nfour\nfive";
    for (one, other, both) in [
        // Only one side changed, or both did the same.
        (base, "x", Some("x")),
        ("x", base, Some("x")),
        ("x", "x", Some("x")),
        (
            "ONE\r\ntwo\nthree\nfour\nfive",
            "one\r\ntwo\nthree\nfour\nFIVE\n",
            Some("ONE\r\ntwo\nthree\nfour\nFIVE\n"),
        ),
        // New lines at the start and one gone at the end.
        (
            "zero\none\r\ntwo\nthree\nfour\nfive",
            "one\r\ntwo\nthree\nfive",
            Some("zero\none\r\ntwo\nthree\nfive"),
        ),
        // The other side has this change already, and one more.
        ("ONE\ntwo\nthree\nfour\nfive", "ONE\ntwo\nthree\nfour\n5", Some("ONE\ntwo\nthree\nfour\n5")),
        // The same line, lines beside each other, and new lines at one place.
        ("one\r\nTWO\nthree\nfour\nfive", "one\r\n2\nthree\nfour\nfive", None),
        ("one\r\nTWO\nthree\nfour\nfive", "one\r\ntwo\nTHREE\nfour\nfive", None),
        ("one\r\ntwo\nA\nthree\nfour\nfive", "one\r\ntwo\nB\nthree\nfour\nfive", None),
        ("", "one\r\ntwo\nthree\nfour\nfive\nsix", None),
    ] {
        assert_eq!(joined_lines(base, one, other).as_deref(), both, "{one:?} {other:?}");
        assert_eq!(joined_lines(base, other, one).as_deref(), both, "{other:?} {one:?}");
    }
    assert_eq!(joined_lines("", "a", "b"), None);
    assert_eq!(joined_lines("a\n", "", ""), Some(String::new()));
}

/// It ends in any case, also with two large texts that have nothing in common.
#[test]
fn a_long_text_is_joined_quickly() {
    let text = |word: &str| (0..150_000).map(|number| format!("{word}{number}\n")).collect::<String>();
    let begun = std::time::Instant::now();
    assert_eq!(joined_lines(&text("a"), &text("b"), &text("c")), None);
    let (one, other) = (format!("first\n{}", text("a")), format!("{}last\n", text("a")));
    assert_eq!(joined_lines(&text("a"), &one, &other), Some(format!("first\n{}last\n", text("a"))));
    assert!(begun.elapsed().as_secs() < 20, "{:?}", begun.elapsed());
}

/// Scenario: agent-documents: A key in an edit
#[test]
fn a_key_that_was_there_does_not_hide_another() {
    let token = "sk-ant-invented0invented0invented0";
    let other = "sk-ant-another00another00another00";
    let block = |body: &str| {
        format!("a\n-----BEGIN RSA {}-----\n{body}\n-----END RSA {}-----\nz\n", "PRIVATE KEY", "PRIVATE KEY")
    };
    let parted = "-----BEGIN RSA\nPRIVATE KEY-----\nMIIE\n";
    let putty = |lines: &str| format!("PuTTY-User-Key-File-3: ssh-rsa\nPrivate-Lines: 1\n{lines}\n");
    for (old, new, line) in [
        ("tea", format!("tea\n{token}"), Some(2)),
        (token, format!("{token}\ntea"), None),
        (token, format!("{token}\n{other}"), Some(2)),
        (token, format!("{token} {other}"), Some(1)),
        // One that is seen only over two lines.
        ("tea", parted.into(), Some(1)),
        (token, format!("{token}\n{parted}"), Some(2)),
        (parted, format!("tea\n{parted}"), None),
        // The same first line, and another key below it.
        (&*block("MIIEold"), block("MIIEnew"), Some(2)),
        (&*block("MIIEold"), block("MIIEold") + &block("MIIEnew"), Some(7)),
        (&*block("MIIEold"), block("MIIEold").replace("z", "y"), None),
        (&*putty("AAAAold"), putty("AAAAnew"), Some(1)),
        ("tea", "milk".into(), None),
    ] {
        assert_eq!(added_key(old, &new), line, "{old:?} -> {new:?}");
        // The lines alone say the same, and leave out what nobody needs.
        let kept = |text: &str| {
            let mut lines = KeyLines::default();
            (0..300).for_each(|_| lines.see("a line of a long book"));
            text.lines().for_each(|line| lines.see(line));
            lines.text().to_owned()
        };
        let (old, new) = (kept(old), kept(&new));
        assert_eq!(added_key(&old, &new).is_some(), line.is_some(), "{old:?} -> {new:?}");
        assert!(!new.contains("book"));
    }
    // Many first lines and no last one take no long time.
    let many = format!("-----BEGIN {}-----\n", "PRIVATE KEY").repeat(20_000);
    let started = std::time::Instant::now();
    assert_eq!(added_key(&many, &many), None);
    assert!(started.elapsed().as_secs() < 5, "{:?}", started.elapsed());
}
