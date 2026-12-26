//! What comes in from a folder of a person, what never leaves it, and what never goes back.

use factkeep_contract::Key;
use factkeep_core::{
    FolderPart, FolderRule, Held, Step, folder_problem, gives_orders, goes_back, held_content, held_name,
    imports, looks_like_a_key, loose, page_key, page_path, step, too_many_gone,
};

fn key(text: &str) -> Key {
    Key::parse(text).expect("a key")
}

fn rule(parts: &[(&str, &str)], stays_out: &[&str]) -> FolderRule {
    let part = |(path, to): &(&str, &str)| FolderPart { path: (*path).into(), to: key(to) };
    FolderRule {
        parts: parts.iter().map(part).collect(),
        stays_out: stays_out.iter().map(|path| (*path).into()).collect(),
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
        assert_eq!(rule.part_of(path).unwrap().to, key(to), "{path}");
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
        assert_eq!(rule.part_of(path), None, "{path}");
    }
}

#[test]
fn the_whole_folder_can_be_the_part() {
    let rule = rule(&[(".", "wiki")], &["old"]);
    assert_eq!(folder_problem(&rule), None);
    assert!(rule.part_of("a.md").is_some() && rule.part_of("b/c.md").is_some());
    assert!(rule.part_of("old/c.md").is_none());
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
    ];
    for text in &with_key {
        assert!(looks_like_a_key(text), "{text}");
        assert!(looks_like_a_key(&format!("# Plan\n\nÄ {text}\nmore\n")), "{text}");
    }
    for text in [
        "Use a password manager.",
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

#[test]
fn a_page_has_a_key_that_says_its_place() {
    let part = FolderPart { path: "Ghi chú".into(), to: key("wiki/notes") };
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
        assert_eq!(page_key(&part, path, false).as_str(), at, "{path}");
    }
    // What has no such letters keeps a name that no other file has.
    let [one, two] = ["Ghi chú/計画.md", "Ghi chú/報告.md"].map(|path| page_key(&part, path, false));
    assert_ne!(one, two);
    let plain = page_key(&part, "Ghi chú/Plan.md", true);
    assert!(
        plain.as_str().starts_with("wiki/notes/plan-") && plain != page_key(&part, "Ghi chú/plan.md", true)
    );
    let long =
        page_key(&part, &format!("Ghi chú/{}", format!("{}/", "a".repeat(250)).repeat(3) + "b.md"), false);
    assert!(long.as_str().len() <= 500 && long.as_str().split('/').all(|part| part.len() <= 240), "{long}");
    let file = FolderPart { path: "README.md".into(), to: key("wiki/start") };
    assert_eq!(page_key(&file, "README.md", false).as_str(), "wiki/start");
}

#[test]
fn a_page_that_began_in_the_space_gets_a_path() {
    let part = FolderPart { path: "Notes".into(), to: key("wiki/notes") };
    assert_eq!(page_path(&part, &key("wiki/notes/a/new-idea"), true).as_deref(), Some("Notes/a/new-idea.md"));
    assert_eq!(page_path(&part, &key("wiki/notes/cat.png"), false).as_deref(), Some("Notes/cat.png"));
    assert_eq!(page_path(&part, &key("wiki/notes"), true), None);
    assert_eq!(page_path(&part, &key("wiki/other/a"), true), None);
    let all = FolderPart { path: ".".into(), to: key("wiki") };
    assert_eq!(page_path(&all, &key("wiki/a"), true).as_deref(), Some("a.md"));
}

/// The table of the design, with every case that three texts can make.
#[test]
fn every_case_of_the_table() {
    let [a, b, c] = [Some(1), Some(2), Some(3)];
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
        assert_eq!(step(file, page, both), expected, "{file:?} {page:?} {both:?}");
    }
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
