//! Who may use the app, and what stored text can do in it.

mod support;

use std::io::Write as _;
use std::net::{Ipv4Addr, TcpListener, TcpStream, UdpSocket};

use factkeep_contract::{Body, Bytes, File, Review, Store};
use factkeep_review::{Options, SealError, StartError, start};
use factkeep_store_memory::MemoryStore;
use serde_json::{Value, json};
use support::{Desk, artifact, clock, desk, key, latest, number, open, put, report};

fn host(desk: &Desk) -> String {
    format!("127.0.0.1:{}", desk.port)
}

/// Scenario: review-app: The app is started
#[test]
fn each_start_has_its_own_secret_on_this_computer_only() {
    let (one, two) = (desk(), desk());
    assert!(one.app.link().starts_with(&format!("http://127.0.0.1:{}/#open=", one.port)));
    assert_eq!(one.secret.len(), 64);
    assert_ne!(one.secret, two.secret);
    // The address this computer has on a network, if it has one. Nothing is sent.
    let probe = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).unwrap();
    if probe.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).is_ok() {
        let outside = probe.local_addr().unwrap().ip();
        assert!(outside.is_loopback() || TcpStream::connect((outside, one.port)).is_err());
    }
}

#[test]
fn stopping_the_app_frees_its_port_and_a_taken_port_is_explained() {
    // A test that runs beside this one can take the free port first, so try a few.
    let free = || {
        let stopped = desk();
        let port = stopped.port;
        drop(stopped);
        TcpListener::bind(("127.0.0.1", port)).ok()
    };
    let taken = (0..10).find_map(|_| free()).expect("the port is still taken");
    let port = taken.local_addr().unwrap().port();
    let folder = tempfile::tempdir().unwrap();
    let options = Options {
        port,
        by: "Mai".into(),
        store: "test".into(),
        utc_offset: 0,
        seal_key: folder.path().join("seal"),
        files: None,
        mandate: |_, _| Err(String::new()),
    };
    let problem = start(MemoryStore::new(clock()).into(), options).err().unwrap();
    assert!(matches!(problem, StartError::Listen(..)) && problem.to_string().contains("another port"));
    drop(taken);
}

/// Scenario: review-app: A request has no secret
#[test]
fn data_needs_the_secret() {
    let desk = desk();
    let host = host(&desk);
    let wrong = format!("Bearer {}", "0".repeat(64));
    let in_address = format!("GET /api/artifact?key=reports/july&secret={}", desk.secret);
    for path in [
        "GET /api/home",
        "GET /api/artifact?key=reports/july",
        "GET /api/content?key=reports/july",
        &in_address,
    ] {
        for headers in
            [vec![("Host", host.as_str())], vec![("Host", host.as_str()), ("Authorization", &wrong)]]
        {
            let answer = desk.raw(path, &headers, "");
            assert_eq!(answer.status, 401, "{path}");
            assert!(
                answer.text().contains("factkeep review") && !answer.text().contains("41"),
                "{}",
                answer.text()
            );
        }
    }
    assert_eq!(desk.get("/api/home").status, 200);
    // The page itself holds nothing from the store, and no secret.
    let page = desk.raw("GET /w/reports/july", &[("Host", &host)], "");
    assert_eq!(page.status, 200);
    assert!(!page.text().contains(&desk.secret) && !page.text().contains("Spend"));
}

/// Scenario: review-app: A request names another host
#[test]
fn another_host_name_is_refused() {
    let desk = desk();
    let secret = format!("Bearer {}", desk.secret);
    let port = desk.port;
    for host in ["attacker.example".into(), format!("attacker.example:{port}"), format!("localhost:{port}")] {
        for path in ["GET /api/home", "GET /", "GET /app.js"] {
            let answer = desk.raw(path, &[("Host", &host), ("Authorization", &secret)], "");
            assert_eq!(answer.status, 403, "{host} {path}");
            assert!(!answer.text().contains("july"));
        }
    }
    assert_eq!(desk.raw("GET /api/home", &[("Authorization", &secret)], "").status, 403);
    let real = format!("127.0.0.1:{port}");
    let twice = [("Host", real.as_str()), ("Host", "attacker.example"), ("Authorization", &secret)];
    assert_eq!(desk.raw("GET /api/home", &twice, "").status, 403);
}

/// Scenario: review-app: Another website posts to the app
#[test]
fn another_website_cannot_decide() {
    let desk = desk();
    let (host, secret, own) = (host(&desk), format!("Bearer {}", desk.secret), desk.origin());
    let body = json!({"key": "reports/july", "version": 1, "act": "approve", "words": ""}).to_string();
    let json_type = ("Content-Type", "application/json");
    for headers in [
        vec![("Origin", "https://attacker.example"), ("Authorization", secret.as_str()), json_type],
        vec![("Origin", "https://attacker.example"), ("Content-Type", "text/plain")],
        vec![("Origin", "null"), ("Authorization", &secret), json_type],
        vec![("Origin", "http://127.0.0.1:1"), ("Authorization", &secret), json_type],
        vec![("Authorization", &secret), json_type],
        vec![("Origin", &own), ("Sec-Fetch-Site", "same-site"), ("Authorization", &secret), json_type],
        vec![("Origin", &own), ("Authorization", &secret), ("Content-Type", "text/plain")],
        vec![("Origin", &own), json_type],
    ] {
        let mut all = vec![("Host", host.as_str())];
        all.extend(&headers);
        let answer = desk.raw("POST /api/decide", &all, &body);
        assert!([401, 403, 415].contains(&answer.status), "{headers:?} gave {}", answer.status);
        assert_eq!(answer.header("Access-Control-Allow-Origin"), "");
        assert!(latest(&*desk.store, "sys/reviews/reports/july/decision").is_none(), "{headers:?}");
    }
    assert_eq!(desk.raw("OPTIONS /api/decide", &[("Host", &host), ("Origin", &own)], "").status, 405);
    assert_eq!(desk.decide("reports/july", 1, "approve", "").status, 200);
}

const SCRIPT: &str = "<script>alert(1)</script>\"'><img src=x onerror=alert(1)>";

/// Scenario: review-app: Titles, values and documents hold scripts
#[test]
fn stored_scripts_stay_data() {
    let store = MemoryStore::new(clock());
    put(&store, "bad/value", number(SCRIPT, SCRIPT));
    let body = Body::Markdown(format!(
        "{SCRIPT}\n\n[x](javascript:alert(1))\n\n| {SCRIPT} |\n| - |\n| {SCRIPT} |\n"
    ));
    put(&store, "bad/report", artifact(SCRIPT, body, vec![], &[("bad/value", 1)]));
    let desk = open(store);
    let comment = json!({"key": "bad/report", "version": 1, "words": SCRIPT});
    assert_eq!(desk.post("/api/comment", comment).status, 200);
    let mut answers: Vec<_> = ["/api/home", "/api/artifact?key=bad/report", "/api/artifact?key=bad/value"]
        .map(|path| desk.get(path))
        .into();
    answers.push(desk.get(&format!("/api/artifact?key={}", SCRIPT.replace(' ', "%20").replace('"', "%22"))));
    for answer in &answers {
        assert_eq!(answer.header("Content-Type"), "application/json");
        assert_eq!(answer.header("X-Content-Type-Options"), "nosniff");
    }
    let seen = answers[1].json();
    assert_eq!(seen["title"], SCRIPT);
    assert!(!seen.to_string().contains("\"link\""));

    let policy = desk.get("/").header("Content-Security-Policy").to_owned();
    for rule in [
        "default-src 'none'",
        "script-src 'self'",
        "frame-ancestors 'none'",
        "require-trusted-types-for 'script'",
    ] {
        assert!(policy.contains(rule), "{policy}");
    }
    assert!(!policy.contains("unsafe") && !policy.contains("http"), "{policy}");
    // The page's own script never makes markup from text.
    let script = desk.get("/app.js").text();
    for unsafe_call in
        ["innerHTML", "outerHTML", "insertAdjacentHTML", "document.write", "eval(", "new Function"]
    {
        assert!(!script.contains(unsafe_call), "{unsafe_call}");
    }
}

/// Scenario: file-views: A web page that somebody put in
#[test]
fn a_web_page_in_a_file_is_closed_in_too() {
    let html = |media: &str| File {
        name: "notes.html".into(),
        media: media.into(),
        bytes: Bytes::Base64("PHNjcmlwdD54PC9zY3JpcHQ+PHA+SGk=".into()),
    };
    let store = MemoryStore::new(clock());
    put(&store, "pages/a", artifact("A", Body::File(html("text/html")), vec![], &[]));
    // Its name alone opens nothing: only what it was stored as counts.
    put(&store, "pages/b", artifact("B", Body::File(html("text/plain")), vec![], &[]));
    let desk = open(store);
    let ticket = desk.post("/api/frame", json!({"key": "pages/a", "version": 1})).json();
    let path = ticket["frame"].as_str().unwrap().to_owned();
    let page = desk.raw(&format!("GET {path}"), &[("Host", &host(&desk))], "");
    assert!(page.text().starts_with("<script>x</script><p>Hi"), "{}", page.text());
    let policy = page.header("Content-Security-Policy");
    assert!(policy.starts_with("sandbox; default-src 'none'"), "{policy}");
    assert!(!policy.contains("allow-") && !policy.contains("http"), "{policy}");
    // As a file it is still only saved, and never opens at the address of the app.
    let saved = desk.get("/api/content?key=pages/a&version=1");
    assert_eq!(saved.header("Content-Type"), "application/octet-stream");
    assert_eq!(desk.post("/api/frame", json!({"key": "pages/b", "version": 1})).status, 400);
}

/// Scenario: review-app: A page holds a script
#[test]
fn a_page_is_sent_without_any_rights() {
    let html = "<p id=\"total\">41,200</p><script>fetch('https://attacker.example')</script>";
    let store = MemoryStore::new(clock());
    put(&store, "pages/a", artifact("A", Body::Html(html.into()), vec![], &[]));
    put(&store, "pages/a", artifact("A", Body::Html("two".into()), vec![], &[]));
    let desk = open(store);
    let ticket = desk.post("/api/frame", json!({"key": "pages/a", "version": 1})).json();
    let path = ticket["frame"].as_str().unwrap().to_owned();
    // A frame cannot send the secret, so its address is the only key, and it opens one version.
    let page =
        desk.raw(&format!("GET {path}"), &[("Host", &host(&desk)), ("Sec-Fetch-Site", "same-origin")], "");
    assert_eq!(page.status, 200);
    assert!(page.text().starts_with(html));
    let policy = page.header("Content-Security-Policy");
    assert!(policy.split("; ").any(|rule| rule == "sandbox"), "{policy}");
    for rule in ["default-src 'none'", "form-action 'none'", "frame-ancestors 'self'"] {
        assert!(policy.contains(rule), "{policy}");
    }
    assert!(!policy.contains("script") && !policy.contains("allow-") && !policy.contains("http"), "{policy}");

    let elsewhere = [("Host", &*host(&desk)), ("Sec-Fetch-Site", "cross-site")];
    assert_eq!(desk.raw(&format!("GET {path}"), &elsewhere, "").status, 403);
    assert_eq!(desk.get("/frame/0000000000000000").status, 404);
    // The page's words reach the app only as data, never as something it could run.
    assert_eq!(desk.get("/api/artifact?key=pages/a").header("Content-Type"), "application/json");
}

#[test]
fn an_svg_is_a_page_and_only_known_images_are_images() {
    let store = MemoryStore::new(clock());
    let file = |media: &str| {
        let bytes = Bytes::Base64("PHN2Zy8+".into());
        artifact("F", Body::File(File { name: "a".into(), media: media.into(), bytes }), vec![], &[])
    };
    put(&store, "files/svg", file("image/svg+xml"));
    put(&store, "files/png", file("image/png"));
    put(&store, "files/html", file("text/html"));
    put(&store, "files/lines", file("image/png\r\nX-Bad: 1"));
    let desk = open(store);
    for (name, show, sent) in [
        ("svg", "frame", "application/octet-stream"),
        ("png", "image", "image/png"),
        ("html", "none", "application/octet-stream"),
        ("lines", "none", "application/octet-stream"),
    ] {
        assert_eq!(desk.see(&format!("files/{name}"))["file"]["show"], show);
        let answer = desk.get(&format!("/api/content?key=files/{name}&version=1"));
        assert_eq!((answer.header("Content-Type"), answer.header("X-Bad")), (sent, ""));
        assert_eq!(answer.header("Content-Disposition"), "attachment");
        assert_eq!(answer.text(), "<svg/>");
    }
}

/// Scenario: artifacts: A file has a type that nobody knows
#[test]
fn a_download_has_only_a_type_from_our_list() {
    let store = MemoryStore::new(clock());
    let sheet = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
    let plain = "application/octet-stream";
    let all = [
        // One from before has no type, so its name says it.
        ("may.xlsx", plain, sheet),
        ("may.xlsx", "text/plain", sheet),
        ("may.xlsx", sheet, sheet),
        ("may", "application/pdf", "application/pdf"),
        ("may.pdf", "text/html", plain),
        ("may.html", "text/html", plain),
        ("may.xlsm", "application/vnd.ms-excel.sheet.macroEnabled.12", plain),
        ("may.html", plain, plain),
    ];
    for (number, (name, media, _)) in all.iter().enumerate() {
        let file =
            File { name: (*name).into(), media: (*media).into(), bytes: Bytes::Base64("PHN2Zy8+".into()) };
        put(&store, &format!("files/{number}"), artifact("F", Body::File(file), vec![], &[]));
    }
    let desk = open(store);
    for (number, (name, media, sent)) in all.iter().enumerate() {
        assert_eq!(desk.see(&format!("files/{number}"))["file"]["show"], "none");
        let answer = desk.get(&format!("/api/content?key=files/{number}&version=1"));
        assert_eq!(answer.header("Content-Type"), *sent, "{name} {media}");
        assert_eq!(answer.header("Content-Disposition"), "attachment");
    }
}

/// Scenario: review-app: A file name tries to leave its folder
#[test]
fn no_path_leaves_the_app() {
    let desk = desk();
    let host = host(&desk);
    std::fs::write(desk.folder.path().join("private"), "private words").unwrap();
    for path in [
        "/../seal",
        "/%2e%2e/seal",
        "/app.js/../../seal",
        "/..%2f..%2fetc%2fpasswd",
        "//etc/passwd",
        "/frame/..%2fseal",
        "/api/content?key=../private&version=1",
        "/api/content?key=%2e%2e%2fprivate&version=1",
        "/api/content?key=reports/july&version=../1",
    ] {
        let secret = format!("Bearer {}", desk.secret);
        let answer = desk.raw(&format!("GET {path}"), &[("Host", &host), ("Authorization", &secret)], "");
        assert!([400, 404].contains(&answer.status), "{path} gave {}", answer.status);
        assert!(!answer.text().contains("private words"), "{path}");
    }
    let hash = json!({"_artifact": {"title": "A", "body": {"file": {"name": "a", "media": "image/png",
        "bytes": {"outside": {"sha256": "../private", "size": 13}}}}}});
    put(&*desk.store, "files/bad", number(hash, "x"));
    let answer = desk.get("/api/content?key=files/bad&version=1");
    assert_eq!(answer.status, 400);
    assert!(answer.text().contains("64 lower case hex"), "{}", answer.text());
}

/// Scenario: review-app: The bytes of a large file were changed
#[test]
fn a_large_file_must_match_its_hash() {
    let desk = desk();
    let sha256 = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"; // of "hello"
    let bytes = Bytes::Outside { sha256: sha256.into(), size: 5 };
    let file = File { name: "a.png".into(), media: "image/png".into(), bytes };
    put(&*desk.store, "files/large", artifact("Large", Body::File(file), vec![], &[]));
    let path = "/api/content?key=files/large&version=1";
    let missing = desk.get(path);
    assert_eq!(missing.status, 404);
    assert!(missing.text().contains(sha256), "{}", missing.text());

    let folder = desk.folder.path().join("files");
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join(sha256), "hello").unwrap();
    assert_eq!(desk.get(path).text(), "hello");
    for changed in ["jello", "hello, and more"] {
        std::fs::write(folder.join(sha256), changed).unwrap();
        let answer = desk.get(path);
        assert_eq!(answer.status, 409);
        assert!(
            answer.text().contains("not the file") && !answer.text().contains(changed),
            "{}",
            answer.text()
        );
    }
}

/// Scenario: review-app: The seal key can be read by others
#[cfg(unix)]
#[test]
fn a_shared_seal_key_is_refused() {
    use std::os::unix::fs::PermissionsExt as _;

    let desk = desk();
    let path = desk.folder.path().join("seal");
    assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
    let open = |seal_key: std::path::PathBuf| {
        let options = Options {
            port: 0,
            by: "Mai".into(),
            store: "test".into(),
            utc_offset: 0,
            seal_key,
            files: None,
            mandate: |_, _| Err(String::new()),
        };
        start(MemoryStore::new(clock()).into(), options).err()
    };
    let try_again = || open(path.clone());
    assert!(try_again().is_none());
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    let problem = try_again().unwrap();
    assert!(
        matches!(problem, StartError::Seal(SealError::Shared(_)))
            && problem.to_string().contains("chmod 600")
    );
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
    if std::os::unix::fs::MetadataExt::uid(&std::fs::metadata(&path).unwrap()) != 0 {
        // Every system has this file, and it belongs to the administrator.
        assert!(matches!(open("/etc/passwd".into()), Some(StartError::Seal(SealError::NotYours(_)))));
    }
    std::fs::write(&path, "short").unwrap();
    assert!(matches!(try_again(), Some(StartError::Seal(SealError::NotAKey(_)))));
}

#[test]
fn odd_requests_get_a_clear_answer_and_the_app_goes_on() {
    let desk = desk();
    let long = "a".repeat(20_000);
    for (path, body, expected) in [
        ("/api/comment", json!({"key": "reports/july", "version": 1, "words": "  "}), 400),
        ("/api/comment", json!({"key": "reports/july", "version": 1, "words": long}), 400),
        ("/api/comment", json!({"key": "reports/july", "version": 9, "words": "a"}), 404),
        ("/api/comment", json!({"key": "sys/reviews/x", "version": 1, "words": "a"}), 400),
        ("/api/comment", json!({"key": "Bad Key", "version": 1, "words": "a"}), 400),
        (
            "/api/comment",
            json!({"key": "reports/july", "version": 1, "words": "a",
            "at": {"cell": {"row": "Radio", "column": "Spend"}}}),
            400,
        ),
        ("/api/comment", json!([]), 400),
        ("/api/decide", json!({"key": "reports/july", "version": 1, "act": "comment", "words": ""}), 400),
        ("/api/settle", json!({"key": "reports/july"}), 400),
        ("/api/settle", json!({"key": "sys/reviews/reports/july/c9"}), 404),
        ("/api/frame", json!({"key": "reports/july", "version": 1}), 400),
        ("/api/none", json!({}), 404),
    ] {
        let answer = desk.post(path, body.clone());
        assert_eq!(answer.status, expected, "{path} {body}: {}", answer.text());
        assert!(answer.json()["problem"].is_string());
    }
    let huge = desk.post("/api/comment", json!({"words": "a".repeat(200_000)}));
    assert_eq!(huge.status, 413);
    for path in
        ["/api/artifact", "/api/artifact?key=none", "/api/artifact?key=reports/july&version=x", "/w/%ff"]
    {
        assert!([400, 404].contains(&desk.get(path).status), "{path}");
    }
    let mut broken = TcpStream::connect(("127.0.0.1", desk.port)).unwrap();
    broken.write_all(b"\0\0 nonsense\r\n\r\n").unwrap();
    put(&*desk.store, "artifact/odd", number(json!({"_artifact": {}}), "x"));
    assert_eq!(desk.get("/api/home").status, 200);
    assert!(desk.see("artifact/odd")["unreadable"].as_str().unwrap().contains("title"));
    assert!(
        support::block(desk.store.history(&[Review::scope(&key("reports/july"))], Default::default()))
            .is_ok()
    );
}

/// Scenario: review-app: A table has 20,000 rows
#[test]
fn a_long_table_is_whole() {
    let rows: Vec<Vec<Value>> = (0..20_000).map(|n| vec![json!(format!("row {n}")), json!(n)]).collect();
    let table =
        json!({"_artifact": {"title": "Long", "body": {"table": {"columns": ["Name", "N"], "rows": rows}}}});
    let store = MemoryStore::new(clock());
    put(&store, "long", number(table.clone(), "x"));
    let mut changed = table;
    changed["_artifact"]["body"]["table"]["rows"][19_999][1] = json!(-1);
    put(&store, "long", number(changed, "x"));
    let desk = open(store);
    let seen = desk.see("long");
    assert_eq!(seen["blocks"][0]["rows"].as_array().unwrap().len(), 20_000);
    assert_eq!(seen["blocks"][0]["cells"], json!([[19_999, 1, "19999"]]));
    let at = json!({"cell": {"row": "row 19999", "column": "N"}});
    let answer = desk.post("/api/comment", json!({"key": "long", "version": 2, "words": "a", "at": at}));
    assert_eq!(answer.status, 200);
}

/// Scenario: review-app: An artifact is too large to show
#[test]
fn a_huge_artifact_is_offered_as_a_download() {
    let text = "word ".repeat(1_800_000);
    let store = MemoryStore::new(clock());
    put(&store, "huge", artifact("Huge", Body::Markdown(text.clone()), vec![], &[]));
    put(&store, "report", report("1", "Small.", 1));
    let desk = open(store);
    let seen = desk.get("/api/artifact?key=huge");
    assert!(seen.body.len() < 10_000);
    assert!(seen.json()["too_large"].as_u64().unwrap() > 9_000_000);
    assert_eq!(desk.get("/api/content?key=huge&version=1").body.len(), text.len());
}
