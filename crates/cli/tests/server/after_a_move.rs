//! What the lists say after a page moved, while the server runs.

use serde_json::{Value, json};

use crate::client::{Folder, Server, commit};

fn page(title: &str) -> Value {
    json!({"_artifact": {"title": title, "body": {"markdown": "Leaf"}}})
}

/// The addresses that a list names, in order.
fn keys(server: &Server, key: &str, path: &str, list: &str) -> Vec<String> {
    let told = server.ask("GET", path, &[("Authorization", &format!("Bearer {key}"))], b"").is(200).json();
    let keys = told[list].as_array().unwrap().iter().map(|one| one["key"].as_str().unwrap().to_owned());
    keys.collect()
}

fn rename(server: &Server, key: &str, (from, version): (&str, u64), to: &str, value: &Value) {
    let mut write = commit(to, value, "proposed");
    write["writes"][0]["from"] = from.into();
    write["expected"] = json!([{"key": from, "version": version}, {"key": to, "version": null}]);
    server.post(key, "/v1/store/commit", &write).is(200);
}

/// Scenario: identity: A page moves
#[test]
fn a_page_that_moved_stands_in_each_list_once() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    let mut thrown = page("Elm");
    thrown["_artifact"]["trashed"] = true.into();
    server.post(&ana, "/v1/store/commit", &commit("teas/ash", &page("Ash"), "proposed")).is(200);
    server.post(&ana, "/v1/store/commit", &commit("teas/elm", &thrown, "proposed")).is(200);
    let all = || {
        [
            keys(&server, &ana, "/v1/find?words=leaf", "found"),
            keys(&server, &ana, "/v1/pages?in=teas", "places"),
            keys(&server, &ana, "/v1/pages?in=trees", "places"),
            keys(&server, &ana, "/v1/trash", "pages"),
        ]
    };
    assert_eq!(all(), [vec!["teas/ash"], vec!["teas/ash"], vec![], vec!["teas/elm"]]);
    rename(&server, &ana, ("teas/ash", 1), "trees/ash", &page("Ash"));
    rename(&server, &ana, ("teas/elm", 1), "trees/elm", &thrown);
    assert_eq!(all(), [vec!["trees/ash"], vec![], vec!["trees/ash"], vec!["trees/elm"]]);
    // Twice between two looks.
    rename(&server, &ana, ("trees/ash", 1), "far/ash", &page("Ash"));
    rename(&server, &ana, ("far/ash", 1), "far/away/ash", &page("Ash"));
    // And another page takes the first address before anyone looks.
    let mut anew = commit("teas/ash", &page("Another ash"), "proposed");
    anew["writes"][0]["anew"] = true.into();
    server.post(&ana, "/v1/store/commit", &anew).is(200);
    let now = all();
    assert_eq!(now[0], ["teas/ash", "far/away/ash"].map(String::from), "each once, by title");
    assert_eq!(now[1..], [vec!["teas/ash"], vec![], vec!["trees/elm"]]);
    // Its next version still says where it stood before. The page that is there now stays.
    let mut next = commit("far/away/ash", &page("Ash at last"), "proposed");
    next["expected"][0]["version"] = 1.into();
    server.post(&ana, "/v1/store/commit", &next).is(200);
    assert_eq!(all()[0], ["teas/ash", "far/away/ash"].map(String::from));
}

/// Scenario: identity: A page moves
#[test]
fn a_page_that_moved_can_be_approved_and_the_list_says_so() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    server.post(&ana, "/v1/store/commit", &commit("teas/ash", &page("Ash"), "proposed")).is(200);
    rename(&server, &ana, ("teas/ash", 1), "trees/ash", &page("Ash"));
    let approve = json!({"key": "trees/ash", "saw": 1, "act": "approve"});
    server.post(&ana, "/v1/team/review", &approve).is(200);
    let header = format!("Bearer {ana}");
    let told = server.ask("GET", "/v1/find?words=leaf", &[("Authorization", &header)], b"").is(200).json();
    let checked = &told["found"][0]["checked"];
    assert_eq!((&checked["by"], &checked["look"]), (&json!("people/ana"), &json!(false)), "{told}");
}
