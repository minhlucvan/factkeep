//! What is in the trash, and the way back.

use serde_json::{Value, json};

use crate::client::{Folder, Server};
use crate::keys::origin;
use crate::people::sign_in;

struct Person<'a>(&'a Server, String);

impl Person<'_> {
    fn look(&self, most: usize) -> (Vec<String>, u64) {
        let path = format!("/api/trash?most={most}");
        let told = self.0.ask("GET", &path, &[("Cookie", &self.1)], b"").is(200).json();
        let keys = told["pages"].as_array().expect("pages").iter();
        let keys = keys.map(|page| page["key"].as_str().expect("a key").to_owned());
        (keys.collect(), told["total"].as_u64().expect("a number"))
    }

    fn back(&self, key: &str, saw: u64) -> crate::client::Answer {
        let origin = origin(&self.0.address);
        let headers = [("Cookie", self.1.as_str()), origin[0], ("Content-Type", "application/json")];
        self.0.ask(
            "POST",
            "/api/trash/back",
            &headers,
            json!({"key": key, "saw": saw}).to_string().as_bytes(),
        )
    }
}

/// A page keeps the sign and the colour that somebody chose for it, so that people know it there too.
#[test]
fn a_page_in_the_trash_has_its_own_sign() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let server = folder.serve();
    let looks = json!({"markdown": "---\nicon: leaf\ncolor: green\n---\n\nTea\n"});
    for (name, body) in [("teas/plain", &json!({"markdown": "Tea"})), ("teas/green", &looks)] {
        for (saw, trashed) in [(None, false), (Some(1), true)] {
            let page = json!({"title": "Tea", "body": body, "trashed": trashed});
            let made = json!({"artifacts": [{"key": name, "saw": saw, "artifact": {"_artifact": page}}]});
            server.post(&key, "/v1/team/push", &made).is(200);
        }
    }
    let cookie = sign_in(&server, &key);
    for path in ["/v1/trash", "/api/trash"] {
        let told = server.ask("GET", path, &[("Cookie", &cookie)], b"").is(200).json();
        let looks = |at: usize| ["icon", "color"].map(|word| told["pages"][at][word].clone());
        assert_eq!(looks(0), [json!("leaf"), json!("green")], "{path}");
        assert_eq!(looks(1), [Value::Null, Value::Null], "{path}");
    }
}

/// Scenario: page-editing: Someone looks for what is in the trash
#[test]
fn the_trash_lists_what_is_in_it() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "work").1;
    let reads = folder.key("acme", "people/bo", "read").1;
    let server = folder.serve();
    let push = |server: &Server, name: &str, saw: Option<u64>, body: &Value, trashed: bool| {
        let page = json!({"title": format!("Page {name}"), "body": body, "trashed": trashed});
        let made = json!({"artifacts": [{"key": name, "saw": saw, "artifact": {"_artifact": page}}]});
        server.post(&key, "/v1/team/push", &made).is(200);
    };
    let (text, file) = (json!({"markdown": "Tea"}), json!({"html": "<p>Tea</p>"}));
    for (name, body) in [("teas/a", &text), ("teas/b", &file), ("teas/c", &text)] {
        push(&server, name, None, body, false);
    }
    let ana = Person(&server, sign_in(&server, &key));
    assert_eq!(ana.look(50), (vec![], 0));
    for (name, body) in [("teas/c", &text), ("teas/a", &text), ("teas/b", &file)] {
        push(&server, name, Some(1), body, true);
    }
    let all = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect::<Vec<_>>();
    assert_eq!(ana.look(50), (all(&["teas/b", "teas/a", "teas/c"]), 3), "the newest first");
    assert_eq!(ana.look(2), (all(&["teas/b", "teas/a"]), 3), "a long list comes in parts");

    // Only what someone sees as it is now comes back, and only by someone who may write.
    ana.back("teas/b", 1).refused(409, "conflict");
    ana.back("teas/none", 1).refused(404, "not_found");
    Person(&server, sign_in(&server, &reads)).back("teas/b", 2).refused(403, "forbidden");
    ana.back("teas/b", 2).is(200);
    ana.back("teas/b", 3).refused(400, "invalid");
    assert_eq!(ana.look(50), (all(&["teas/a", "teas/c"]), 2));
    let get = json!({"keys": ["teas/b"]});
    let now = server.post(&key, "/v1/store/get", &get).is(200).json()["records"][0].clone();
    assert_eq!((&now["version"], &now["fact"]["value"]["_artifact"]["body"]), (&json!(3), &file));

    // It is worked out from the store, so nothing is lost with the memory of the server.
    drop(server);
    let server = folder.serve();
    assert_eq!(Person(&server, sign_in(&server, &key)).look(50), (all(&["teas/a", "teas/c"]), 2));
}
