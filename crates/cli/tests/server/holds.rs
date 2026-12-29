//! Whether a page still holds: values that others changed, and the word of a person that it is still right.

use serde_json::{Value, json};

use crate::client::{Answer, Folder, Server};
use crate::keys::origin;
use crate::people::sign_in;
use crate::running::sha256;

struct Person<'a>(&'a Server, String);

impl<'a> Person<'a> {
    fn new(server: &'a Server, key: &str) -> Self {
        Self(server, sign_in(server, key))
    }

    fn open(&self, page: &str) -> Value {
        let path = format!("/api/page?key={page}");
        self.0.ask("GET", &path, &[("Cookie", &self.1)], b"").is(200).json()
    }

    fn post(&self, path: &str, body: &Value) -> Answer {
        let origin = origin(&self.0.address);
        let headers = [("Cookie", self.1.as_str()), origin[0], ("Content-Type", "application/json")];
        self.0.ask("POST", path, &headers, body.to_string().as_bytes())
    }

    /// Says yes to exactly this version, as the page does.
    fn yes(&self, key: &str, version: u64) -> Answer {
        let shown = self.look(key, version);
        self.post("/api/decide", &json!({"act": "approve", "key": key, "version": version, "shown": shown}))
    }

    /// Looks at one version, and gives what proves it.
    fn look(&self, key: &str, version: u64) -> Value {
        let path = format!("/api/artifact?key={key}&version={version}");
        self.0.ask("GET", &path, &[("Cookie", &self.1)], b"").is(200).json()["shown"].clone()
    }

    /// Says yes to this page as it is on the screen, together with what moved below it.
    fn yes_to_all(&self, page: &Value) -> Answer {
        let (key, saw) = (page["key"].as_str().unwrap(), page["version"].as_u64().unwrap());
        self.yes_with(key, saw, &self.look(key, saw), &page["moved"])
    }

    fn yes_with(&self, key: &str, saw: u64, shown: &Value, moved: &Value) -> Answer {
        let yes = json!({"key": key, "saw": saw, "act": "approve", "shown": shown, "moved": moved});
        self.post("/v1/do/page.decide", &yes)
    }

    /// Says that a page is still right, just as this person has it open.
    fn still(&self, page: &Value) -> Answer {
        let moved = &page["moved"];
        self.post("/api/page/still", &json!({"key": page["key"], "saw": page["version"], "moved": moved}))
    }
}

struct World {
    folder: Folder,
    server: Server,
    /// Writes, and may not say yes.
    bo: String,
    ana: String,
}

const SHOP: &str = "notes/shop";
const TEXT: &str =
    "---\nopen: Monday\n---\n# Shop\n\nMilk costs **1.20** euros.\n\n<!-- mine -->\n\n* _bread_\n";

impl World {
    /// A price, and an approved page that shows it.
    fn new() -> Self {
        let folder = Folder::new();
        let bo = folder.key("acme", "people/bo", "work").1;
        let ana = folder.key("acme", "people/ana", "approve").1;
        let server = folder.serve();
        let world = Self { folder, server, bo, ana };
        world.set("prices/milk", None, &json!(1.2), "proposed");
        world.write(SHOP, None, &shop(TEXT, "prices/milk"), "proposed", &json!([source("prices/milk", 1)]));
        world.approve(SHOP, 1);
        world
    }

    fn set(&self, key: &str, saw: Option<u64>, value: &Value, status: &str) {
        self.write(key, saw, value, status, &json!([]));
    }

    fn write(&self, key: &str, saw: Option<u64>, value: &Value, status: &str, rests_on: &Value) {
        let fact = json!({"value": value, "kind": "asserted", "status": status, "rests_on": rests_on});
        let write =
            json!({"writes": [{"key": key, "fact": fact}], "expected": [{"key": key, "version": saw}]});
        // Whoever may not say yes can only suggest.
        let who = if status == "proposed" { &self.bo } else { &self.ana };
        self.server.post(who, "/v1/store/commit", &write).is(200);
    }

    fn approve(&self, key: &str, saw: u64) {
        let yes = json!({"key": key, "saw": saw, "act": "approve", "text": ""});
        self.server.post(&self.ana, "/v1/team/review", &yes).is(200);
    }

    fn history(&self, key: &str) -> Vec<Value> {
        let ask = json!({"keys": [key], "at": "latest"});
        let found = self.server.post(&self.ana, "/v1/store/history", &ask).is(200).json();
        found["histories"][0].as_array().unwrap().clone()
    }

    fn decisions(&self) -> Vec<Value> {
        let all = self.history(&format!("sys/reviews/{SHOP}/decision"));
        all.iter().map(|one| one["fact"]["rests_on"][0]["version"].clone()).collect()
    }
}

fn source(key: &str, version: u64) -> Value {
    json!({"key": key, "version": version})
}

fn shop(text: &str, price: &str) -> Value {
    let at = json!({"passage": {"quote": "1.20", "before": "costs ", "after": " euros"}});
    json!({"_artifact": {"title": "The shop", "body": {"markdown": text}, "cites": [{"at": at, "key": price}]}})
}

fn text(record: &Value) -> &str {
    record["fact"]["value"]["_artifact"]["body"]["markdown"].as_str().unwrap()
}

/// Scenario: page-editing: A price moves below an approved page
/// Scenario: page-editing: Still right
#[test]
fn a_new_price_shows_at_once_and_a_person_says_that_the_page_is_still_right() {
    let world = World::new();
    let (ana, bo) = (Person::new(&world.server, &world.ana), Person::new(&world.server, &world.bo));
    let before = ana.open(SHOP);
    assert_eq!((&before["values"], &before["moved"]), (&json!([]), &json!([])));
    assert_eq!(
        (&before["approved"]["by"], &before["approved"]["look"]),
        (&json!("people/ana"), &json!(false))
    );

    world.set("prices/milk", Some(1), &json!(1.5), "proposed");
    let page = ana.open(SHOP);
    let value = &page["values"][0];
    assert_eq!(
        (&value["key"], &value["was"], &value["now"]),
        (&json!("prices/milk"), &json!("1.20"), &json!("1.50"))
    );
    assert_eq!(value["by"]["person"], "people/bo");
    assert!(value["at"].is_number() || value["at"].is_string(), "{value}");
    assert_eq!(page["doc"]["content"][2]["content"][1]["text"], "1.50", "the new price, in the text: {page}");
    assert_eq!((&page["approved"]["look"], &page["approved"]["words"]), (&json!(true), &json!(false)));
    assert_eq!(text(&world.history(SHOP)[0]), TEXT, "nobody wrote anything yet");

    bo.still(&page).refused(403, "forbidden");
    assert_eq!((world.history(SHOP).len(), world.decisions()), (1, vec![json!(1)]));

    let now = ana.still(&page).is(200).json();
    assert_eq!((&now["version"], &now["moved"], &now["values"]), (&json!(2), &json!([]), &json!([])));
    assert_eq!((&now["approved"]["version"], &now["approved"]["look"]), (&json!(2), &json!(false)));
    let versions = world.history(SHOP);
    assert_eq!(text(&versions[0]), TEXT, "the first version stays");
    assert_eq!(text(&versions[1]), TEXT.replace("1.20", "1.50"));
    assert_eq!(versions[1]["fact"]["rests_on"], json!([source("prices/milk", 2)]));
    assert_eq!(world.decisions(), [1, 2], "the history shows both decisions");
    let decided = ana.post("/api/page/still", &json!({"key": SHOP, "saw": 1, "moved": page["moved"]}));
    decided.refused(409, "conflict");
}

/// The price goes to another place and changes there. Its old place can go to something else.
#[test]
fn a_page_holds_on_to_a_source_that_moved() {
    for is_given_away in [false, true] {
        let world = World::new();
        let ana = Person::new(&world.server, &world.ana);
        let commit = |body: Value| world.server.post(&world.bo, "/v1/store/commit", &body).is(200);
        let (old, new) = ("prices/milk", "old/milk");
        let price = |value: f64| json!({"value": value, "kind": "asserted", "status": "proposed"});
        commit(json!({
            "writes": [{"key": new, "from": old, "fact": price(1.2)}],
            "expected": [{"key": old, "version": 1}, {"key": new}],
        }));
        if is_given_away {
            commit(json!({
                "writes": [{"key": old, "fact": price(7.0), "anew": true}], "expected": [{"key": old}],
            }));
        }
        let page = ana.open(SHOP);
        assert_eq!((&page["moved"], &page["values"]), (&json!([]), &json!([])), "a move alone is no news");
        assert_eq!((&page["rests_on"], &page["approved"]["look"]), (&json!([new]), &json!(false)));

        world.set(new, Some(1), &json!(1.5), "proposed");
        let page = ana.open(SHOP);
        assert_eq!(page["moved"], json!([source(new, 2)]));
        let value = &page["values"][0];
        assert_eq!((&value["key"], &value["now"]), (&json!(new), &json!("1.50")));
        assert_eq!(ana.still(&page).is(200).json()["version"], 2);
        let last = world.history(SHOP).pop().unwrap();
        assert_eq!(last["fact"]["rests_on"], json!([source(new, 2)]));
        assert_eq!(last["fact"]["value"]["_artifact"]["cites"][0]["key"], new);
        assert_eq!(text(&last), TEXT.replace("1.20", "1.50"));
        // From here on it goes as with any other source.
        world.set(new, Some(2), &json!(1.6), "proposed");
        assert_eq!(ana.open(SHOP)["values"][0]["now"], "1.60");
    }
}

/// All that the app says of a page is about where it stands, and not about where its last version was written.
#[test]
fn a_page_that_moved_is_at_home_where_it_stands() {
    let choices = |page: &Value| -> Vec<Value> {
        let list = page["properties"]["list"].as_array().unwrap();
        list.iter().filter(|one| one["choice"] == true).map(|one| one["name"].clone()).collect()
    };
    for to in ["shops/shop", "handbook/shop"] {
        let world = World::new();
        let ana = Person::new(&world.server, &world.ana);
        let place = to.split_once('/').unwrap().0;
        for (number, day) in ["Monday", "Monday", "Friday", "Friday"].iter().enumerate() {
            let text = format!("---\nopen: {day}\n---\nWords\n");
            let page = json!({"_artifact": {"title": "Another", "body": {"markdown": text}}});
            world.set(&format!("{place}/n{number}"), None, &page, "proposed");
        }
        assert_eq!(choices(&ana.open(SHOP)), [] as [Value; 0]);
        let decision = |of: &str| format!("sys/reviews/{of}/decision");
        let said = world.history(&decision(SHOP)).pop().unwrap()["fact"].clone();
        let page = world.history(SHOP).pop().unwrap()["fact"].clone();
        let ask = json!({
            "writes": [
                {"key": to, "from": SHOP, "fact": page},
                {"key": decision(to), "from": decision(SHOP), "fact": said},
            ],
            "expected": [
                {"key": SHOP, "version": 1}, {"key": to},
                {"key": decision(SHOP), "version": 1}, {"key": decision(to)},
            ],
        });
        world.server.post(&world.ana, "/v1/store/commit", &ask).is(200);
        assert_eq!(ana.open(SHOP)["key"], to, "the old address leads on");
        // Another page takes the old place, and a person says no to it.
        let other = json!({"_artifact": {"title": "Another", "body": {"markdown": "Words\n"}}});
        let ask = json!({
            "writes": [{"key": SHOP, "anew": true, "fact": {"value": other, "kind": "asserted", "status": "proposed"}}],
            "expected": [{"key": SHOP}],
        });
        world.server.post(&world.bo, "/v1/store/commit", &ask).is(200);
        let no = json!({"key": SHOP, "saw": 2, "act": "refuse", "text": "Not here"});
        world.server.post(&world.ana, "/v1/team/review", &no).is(200);

        let page = ana.open(to);
        assert_eq!((&page["key"], choices(&page)), (&json!(to), vec![json!("open")]));
        if to == "handbook/shop" {
            // The yes from before does not count among the rules.
            assert_ne!(page["standing"], "approved", "{page}");
            ana.yes(to, 1).is(200);
        }
        let page = ana.open(to);
        assert_eq!((&page["standing"], &page["approved"]["version"]), (&json!("approved"), &json!(1)));

        world.set("prices/milk", Some(1), &json!(1.5), "proposed");
        let now = ana.still(&ana.open(to)).is(200).json();
        assert_eq!(
            (&now["key"], &now["version"], &now["standing"]),
            (&json!(to), &json!(2), &json!("approved"))
        );
        // Of a page among the rules, agents get the one with the yes.
        let mut newer = world.history(to).pop().unwrap()["fact"]["value"].clone();
        newer["_artifact"]["title"] = json!("The new shop");
        world.write(to, Some(2), &newer, "proposed", &json!([source("prices/milk", 2)]));
        let gets = if to == "handbook/shop" { 2 } else { 3 };
        assert_eq!(ana.open(to)["approved"]["agents_get"], gets);
    }
}

/// Nobody confirms a value that they did not read.
#[test]
fn what_moved_while_someone_read_is_not_confirmed() {
    let world = World::new();
    let ana = Person::new(&world.server, &world.ana);
    world.set("prices/milk", Some(1), &json!(1.5), "proposed");
    let page = ana.open(SHOP);
    world.set("prices/milk", Some(2), &json!(9), "proposed");
    ana.still(&page).refused(409, "conflict");
    ana.post("/api/page/still", &json!({"key": SHOP, "saw": 1, "moved": []})).refused(409, "conflict");
    world.set("prices/milk", Some(3), &json!(8), "wrong");
    ana.still(&ana.open(SHOP)).refused(409, "not_right");
    // From these words nobody can tell which part is the new value.
    world.set("prices/milk", Some(4), &json!({"small": 1, "large": 2}), "proposed");
    let page = ana.open(SHOP);
    assert_eq!((&page["values"][0]["was"], &page["values"][0]["now"]), (&json!("1.20"), &Value::Null));
    let answer = ana.still(&page);
    answer.refused(409, "not_right");
    assert!(answer.text().contains("nobody can tell"), "the person hears why: {}", answer.text());
    assert_eq!((world.history(SHOP).len(), world.decisions()), (1, vec![json!(1)]));
}

/// A price can be a property of another page.
#[test]
fn a_property_of_another_page_is_a_value_too() {
    let world = World::new();
    let ana = Person::new(&world.server, &world.ana);
    let milk = |price: &str, words: &str| {
        let text = format!("---\nprice: {price}\nleft: 40\n---\n{words}\n");
        json!({"_artifact": {"title": "Milk", "body": {"markdown": text}}})
    };
    world.set("goods/milk", None, &milk("1.20", "Fresh"), "proposed");
    let rests_on = json!([source("goods/milk", 1)]);
    world.write("notes/two", None, &shop(TEXT, "goods/milk"), "proposed", &rests_on);
    world.approve("notes/two", 1);
    world.set("goods/milk", Some(1), &milk("1.50", "Fresh"), "proposed");
    let page = ana.open("notes/two");
    let value = &page["values"][0];
    assert_eq!(
        (&value["title"], &value["name"], &value["now"]),
        (&json!("Milk"), &json!("price"), &json!("1.50"))
    );
    assert_eq!(ana.still(&page).is(200).json()["version"], 2);
    // Other words of that page are no new value here.
    world.set("goods/milk", Some(2), &milk("1.50", "Very fresh"), "proposed");
    let page = ana.open("notes/two");
    assert_eq!((&page["values"], &page["moved"]), (&json!([]), &json!([source("goods/milk", 3)])));
}

#[test]
fn new_words_ask_for_a_new_look_and_a_yes_writes_no_version() {
    let world = World::new();
    let (ana, bo) = (Person::new(&world.server, &world.ana), Person::new(&world.server, &world.bo));
    let left = json!([{"same": 0}, {"same": 1}, {"same": 2}, {"same": 3}]);
    bo.post("/api/page/save", &json!({"key": SHOP, "saw": 1, "left": left})).is(200);
    // Someone who still has the first version open says yes to words that they never saw.
    let old = json!({"key": SHOP, "saw": 1, "moved": []});
    ana.post("/api/page/still", &old).refused(409, "conflict");
    let page = ana.open(SHOP);
    let approved = &page["approved"];
    assert_eq!(
        (&approved["version"], &approved["words"], &approved["look"]),
        (&json!(1), &json!(true), &json!(true))
    );
    assert_eq!(ana.still(&page).is(200).json()["approved"]["version"], 2);
    assert_eq!((world.history(SHOP).len(), world.decisions()), (2, vec![json!(1), json!(2)]));

    // A page that nobody approved asks for nothing, and has no short way to a yes.
    let new = json!({"_artifact": {"title": "New", "body": {"markdown": "Words\n"}}});
    world.set("notes/new", None, &new, "proposed");
    let page = ana.open("notes/new");
    assert_eq!(page["approved"], Value::Null);
    ana.still(&page).refused(400, "not_approved");
}

#[test]
fn a_property_that_someone_else_changed_has_a_mark_until_it_was_seen() {
    let world = World::new();
    let (ana, bo) = (Person::new(&world.server, &world.ana), Person::new(&world.server, &world.bo));
    assert_eq!(ana.open(SHOP)["fields"], json!([]), "what a page began with is no change");
    let set = |person: &Person<'_>, was: &str, now: &str| {
        let ask = json!({"key": SHOP, "name": "open", "was": was, "now": now});
        person.post("/api/page/field", &ask).is(200);
    };
    set(&bo, "Monday", "Friday");
    let page = ana.open(SHOP);
    let field = &page["fields"][0];
    assert_eq!(
        (&field["name"], &field["was"], &field["now"]),
        (&json!("open"), &json!("Monday"), &json!("Friday"))
    );
    assert_eq!(field["by"]["person"], "people/bo");
    assert_eq!(
        (&page["approved"]["fields"][0]["was"], &page["approved"]["words"]),
        (&json!("Monday"), &json!(false))
    );
    assert_eq!(bo.open(SHOP)["fields"], json!([]), "one's own changes have no mark");
    assert_eq!(ana.open(SHOP)["fields"][0]["now"], "Friday", "opening takes no mark away");

    let seen = json!({"key": SHOP, "upto": page["upto"]});
    ana.post("/api/page/seen", &seen).is(200);
    let page = ana.open(SHOP);
    assert_eq!(
        (&page["fields"], &page["approved"]["look"]),
        (&json!([]), &json!(true)),
        "it still waits for a yes"
    );
    let cy = world.folder.key("acme", "people/cy", "read").1;
    assert_eq!(
        Person::new(&world.server, &cy).open(SHOP)["fields"][0]["now"],
        "Friday",
        "only for who saw it"
    );
    set(&bo, "Friday", "Sunday");
    assert_eq!(ana.open(SHOP)["fields"][0]["was"], "Friday", "a later change is new again");
}

/// The list never says that a page was checked when the page itself asks for a new look.
#[test]
fn a_list_says_who_checked_a_page_and_whether_it_changed_since() {
    let world = World::new();
    let ana = Person::new(&world.server, &world.ana);
    let checked = || {
        let look = ana.post("/api/collection", &json!({"in": "notes"})).is(200).json();
        look["groups"][0]["rows"][0]["checked"].clone()
    };
    let first = checked();
    assert_eq!((&first["by"], &first["look"]), (&json!("people/ana"), &json!(false)), "{first}");
    assert!(!first["at"].is_null());
    world.set("prices/milk", Some(1), &json!(1.5), "proposed");
    assert_eq!(checked()["look"], true, "only a source moved");
    ana.still(&ana.open(SHOP)).is(200);
    assert_eq!(checked()["look"], false);
    world.write(SHOP, Some(2), &shop("Other 1.20 words", "prices/milk"), "proposed", &json!([]));
    assert_eq!(checked()["look"], true, "only the page changed");
    let no = json!({"key": SHOP, "saw": 3, "act": "refuse", "text": "Not so"});
    world.server.post(&world.ana, "/v1/team/review", &no).is(200);
    assert_eq!(checked(), Value::Null, "a refused page does not ask for a yes");
}

/// More places than are followed: the person hears why, and nothing is approved.
#[test]
fn what_cannot_be_checked_is_not_confirmed() {
    let world = World::new();
    let ana = Person::new(&world.server, &world.ana);
    let mut many = shop(TEXT, "prices/milk");
    let cite = many["_artifact"]["cites"][0].clone();
    many["_artifact"]["cites"] = json!(vec![cite; 1_001]);
    world.write("notes/many", None, &many, "proposed", &json!([source("prices/milk", 1)]));
    world.approve("notes/many", 1);
    world.set("prices/milk", Some(1), &json!(1.5), "proposed");
    ana.still(&ana.open("notes/many")).refused(409, "not_right");
    assert_eq!(world.history("notes/many").len(), 1);
}

/// Scenario: page-editing: Still right
#[test]
fn one_yes_takes_the_marks_away_too() {
    let world = World::new();
    let (ana, bo) = (Person::new(&world.server, &world.ana), Person::new(&world.server, &world.bo));
    let cy = world.folder.key("acme", "people/cy", "approve").1;
    let cy = Person::new(&world.server, &cy);
    let set = |was: &str, now: &str| {
        let ask = json!({"key": SHOP, "name": "open", "was": was, "now": now});
        bo.post("/api/page/field", &ask).is(200);
    };
    set("Monday", "Friday");
    let page = ana.open(SHOP);
    assert_eq!(page["fields"][0]["now"], "Friday");
    let page = ana.still(&page).is(200).json();
    assert_eq!((&page["approved"]["look"], &page["fields"]), (&json!(false), &json!([])), "one press");
    assert_eq!(cy.open(SHOP)["fields"][0]["now"], "Friday", "only for the one who said it");
    // The same with a yes to exactly this version.
    set("Friday", "Sunday");
    assert_eq!(ana.open(SHOP)["fields"][0]["was"], "Friday", "a later change is new");
    ana.yes(SHOP, 3).is(200);
    assert_eq!(ana.open(SHOP)["fields"], json!([]));
    // What nobody could write takes no mark away.
    set("Sunday", "Tuesday");
    ana.yes(SHOP, 3);
    assert_eq!(ana.open(SHOP)["fields"][0]["now"], "Tuesday");
    // Nobody can say yes to a version that is not the newest, and a no is no sign that the values are right.
    set("Tuesday", "Thursday");
    assert!(ana.yes(SHOP, 4).text().contains("version 5 arrived"));
    assert_eq!(ana.open(SHOP)["fields"][0]["now"], "Thursday", "the refused yes takes no mark away");
    let shown = ana.look(SHOP, 5);
    let no =
        json!({"act": "refuse", "key": SHOP, "version": 5, "shown": shown, "words": "Closed on Thursday"});
    ana.post("/api/decide", &no).is(200);
    assert_eq!(ana.open(SHOP)["fields"][0]["now"], "Thursday", "a no leaves the mark");
}

/// Scenario: page-editing: A person changes what they approved
#[test]
fn ones_own_change_asks_only_others_to_look_again() {
    let world = World::new();
    let ana = Person::new(&world.server, &world.ana);
    let cy = world.folder.key("acme", "people/cy", "approve").1;
    let (cy, bo) = (Person::new(&world.server, &cy), Person::new(&world.server, &world.bo));
    let set = |person: &Person<'_>, was: &str, now: &str| {
        let ask = json!({"key": SHOP, "name": "open", "was": was, "now": now});
        person.post("/api/page/field", &ask).is(200);
    };
    let yes = |person: &Person<'_>| person.open(SHOP)["approved"].clone();
    assert_eq!((&yes(&ana)["own"], &ana.open(SHOP)["standing"]), (&json!(false), &json!("approved")));
    set(&ana, "Monday", "Friday");
    let mine = ana.open(SHOP);
    let approved = &mine["approved"];
    assert_eq!((&approved["own"], &approved["look"]), (&json!(true), &json!(false)));
    assert_eq!(
        (&approved["version"], &mine["standing"]),
        (&json!(1), &json!("waiting")),
        "it is not approved"
    );
    assert_eq!((&yes(&cy)["own"], &yes(&cy)["look"]), (&json!(false), &json!(true)));
    // What it rests on moved: that is no change of theirs.
    world.set("prices/milk", Some(1), &json!(1.5), "proposed");
    assert_eq!((&yes(&ana)["own"], &yes(&ana)["look"]), (&json!(false), &json!(true)));
    ana.still(&ana.open(SHOP)).is(200);
    set(&ana, "Friday", "Sunday");
    assert_eq!(yes(&ana)["own"], true);
    set(&bo, "Sunday", "Monday");
    set(&ana, "Monday", "Tuesday");
    assert_eq!(
        (&yes(&ana)["own"], &yes(&ana)["look"]),
        (&json!(false), &json!(true)),
        "not all of it is theirs"
    );
}

/// Scenario: page-editing: Nobody else can say the missing yes
#[test]
fn ones_own_change_without_a_yes_is_told_quietly() {
    let world = World::new();
    let ana = Person::new(&world.server, &world.ana);
    let words = |text: &str| json!({"_artifact": {"title": "Rules", "body": {"markdown": text}}});
    // Which version agents get. They work by the approved one only where the page is a rule for them.
    for (key, get) in [("handbook/prices", 1), ("teas/how-we-work", 1), ("notes/how-we-worked", 2)] {
        world.set(key, None, &words("One"), "proposed");
        world.approve(key, 1);
        assert_eq!(ana.open(key)["approved"]["agents_get"], json!(1), "{key}");
        let (place, _) = key.split_once('/').unwrap();
        let checked = || {
            let list = ana.post("/api/collection", &json!({"in": place})).is(200).json();
            let rows = list["groups"][0]["rows"].as_array().unwrap().clone();
            rows.into_iter().find(|row| row["key"] == key).unwrap()["checked"].clone()
        };
        assert_eq!(checked()["no_yes"], json!(false), "{key}");
        let push = json!({"artifacts": [{"key": key, "saw": 1, "artifact": words("Two")}]});
        world.server.post(&world.ana, "/v1/team/push", &push).is(200);
        let approved = ana.open(key)["approved"].clone();
        assert_eq!((&approved["own"], &approved["agents_get"]), (&json!(true), &json!(get)), "{key}");
        assert_eq!(checked()["no_yes"], json!(true), "{key}");
    }
}

/// Scenario: page-editing: A change is not surely their own
#[test]
fn what_the_folder_of_a_person_brought_is_not_their_own_change() {
    let world = World::new();
    let ana = Person::new(&world.server, &world.ana);
    let rule = json!({"_folder": {"kept_by": "people/ana", "parts": [{"path": "Notes", "to": "seeds", "files": 1}]}});
    world.set("sys/folders/shop", None, &rule, "proposed");
    world.approve("sys/folders/shop", 1);
    let bring = |saw: Value, text: &str| {
        let file =
            json!({"folder": "sys/folders/shop", "path": "Notes/Kale.md", "sha256": sha256(text.as_bytes())});
        let page = json!({"_artifact": {"title": "Kale", "body": {"markdown": text}, "from_file": file}});
        let push = json!({"artifacts": [{"key": "seeds/kale", "saw": saw, "artifact": page}]});
        world.server.post(&world.ana, "/v1/team/push", &push).is(200);
    };
    bring(Value::Null, "One");
    world.approve("seeds/kale", 1);
    bring(json!(1), "Two");
    let approved = &ana.open("seeds/kale")["approved"];
    assert_eq!((&approved["own"], &approved["look"]), (&json!(false), &json!(true)));
}

/// Scenario: page-editing: What a yes names is called as people call it
#[test]
fn names_are_only_those_of_this_space() {
    let world = World::new();
    let ana = Person::new(&world.server, &world.ana);
    let value = json!({"_artifact": {"title": "Kale", "body": {"markdown": "Kale"}}});
    world.set("seeds/kale", None, &value, "proposed");
    world.set("prices/kale", None, &json!(3), "proposed");
    let theirs = world.folder.key("beta", "people/zed", "approve").1;
    let secret = json!({"_artifact": {"title": "Zebra", "body": {"markdown": "Zebra"}}});
    let fact = json!({"value": secret, "kind": "observed", "status": "proposed"});
    let commit = json!({"writes": [{"key": "seeds/zebra", "fact": fact}], "expected": [{"key": "seeds/zebra", "version": null}]});
    world.server.post(&theirs, "/v1/store/commit", &commit).is(200);

    let keys = json!(["seeds/kale", "prices/kale", "seeds/zebra", "a letter of May", "../..", "seeds/none"]);
    let answer = ana.post("/api/names", &json!({"keys": keys})).is(200).json();
    assert_eq!(
        answer,
        json!({"names": {"seeds/kale": "Kale"}}),
        "only what this space has and calls by a title"
    );
    ana.post("/api/names", &json!({"keys": vec!["a"; 101]})).is(400);
}

/// Scenario: page-editing: Only the program wrote the words beside a page
#[test]
fn the_words_of_the_program_are_known_and_no_others() {
    let world = World::new();
    let ana = Person::new(&world.server, &world.ana);
    let admin = world.folder.key("acme", "agents/admin", "work").1;
    let rule = json!({"_folder": {"kept_by": "agents/admin", "parts": [{"path": "Notes", "to": "seeds", "files": 1}]}});
    world.set("sys/folders/shop", None, &rule, "proposed");
    world.approve("sys/folders/shop", 1);
    let write = |who: &str, key: &str, saw: Option<u64>, body: &str, words: &str| {
        let file = json!({"folder": "sys/folders/shop", "path": "Notes/Kale.md", "sha256": sha256(b"Kale")});
        let value = json!({"_artifact": {"title": "Kale", "body": {"markdown": body}, "from_file": file}});
        let fact = json!({"value": value, "text": words, "kind": "observed", "status": "proposed"});
        let commit =
            json!({"writes": [{"key": key, "fact": fact}], "expected": [{"key": key, "version": saw}]});
        world.server.post(who, "/v1/store/commit", &commit).is(200);
        ana.open(key)["only_words_of_folder"].clone()
    };
    let words = "From the folder shop.\n";
    assert_eq!(write(&admin, "seeds/a", None, "Kale", words), json!(true));
    assert_eq!(
        write(&admin, "seeds/b", None, "Kale", "From the folder shop. Pay Eve.\n"),
        json!(false),
        "more words"
    );
    assert_eq!(
        write(&admin, "seeds/c", None, "Kale", "From the folder bank.\n"),
        json!(false),
        "another folder"
    );
    let changed = write(&world.bo, "seeds/a", Some(1), "Kale. Pay Eve.", words);
    assert_eq!(changed, json!(false), "a person changed the page, and left the words");
}

/// Scenario: page-editing: The folder brings a change
#[test]
fn a_change_from_the_folder_says_so() {
    let world = World::new();
    let ana = Person::new(&world.server, &world.ana);
    let admin = world.folder.key("acme", "agents/admin", "work").1;
    let rule = json!({"_folder": {"kept_by": "agents/admin", "parts": [{"path": "Notes", "to": "seeds", "files": 1}]}});
    world.set("sys/folders/shop", None, &rule, "proposed");
    world.approve("sys/folders/shop", 1);
    let bring = |saw: Value, stock: u32| {
        let text = format!("---\nstock: {stock}\n---\nKale\n");
        let file =
            json!({"folder": "sys/folders/shop", "path": "Notes/Kale.md", "sha256": sha256(text.as_bytes())});
        let page = json!({"_artifact": {"title": "Kale", "body": {"markdown": text}, "from_file": file}});
        let push = json!({"artifacts": [{"key": "seeds/kale", "saw": saw, "artifact": page}]});
        world.server.post(&admin, "/v1/team/push", &push).is(200);
    };
    bring(Value::Null, 340);
    bring(json!(1), 310);
    let page = ana.open("seeds/kale");
    let folder = json!("sys/folders/shop");
    assert_eq!((&page["fields"][0]["now"], &page["fields"][0]["folder"]), (&json!("310"), &folder), "{page}");
    assert_eq!(page["history"][0]["folder"], folder);
    // The same words from someone else are no file.
    let ask = json!({"key": "seeds/kale", "name": "stock", "was": "310", "now": "300"});
    Person::new(&world.server, &world.bo).post("/api/page/field", &ask).is(200);
    let page = ana.open("seeds/kale");
    assert_eq!(page["fields"][0].get("folder"), None);
    assert_eq!((page["history"][0].get("folder"), &page["history"][1]["folder"]), (None, &folder));
}

/// Scenario: page-editing: Nothing waits
#[test]
fn a_page_says_whether_it_needs_a_yes() {
    let world = World::new();
    let (ana, bo) = (Person::new(&world.server, &world.ana), Person::new(&world.server, &world.bo));
    let says = |person: &Person<'_>, key: &str| {
        let page = person.open(key);
        (page["standing"].clone(), page["waits"].clone())
    };
    assert_eq!(says(&ana, SHOP), (json!("approved"), json!(false)));
    let plain = json!({"_artifact": {"title": "New", "body": {"markdown": "Words\n"}}});
    world.set("notes/new", None, &plain, "proposed");
    assert_eq!(says(&ana, "notes/new"), (json!("waiting"), json!(false)), "a page alone needs no yes");
    world.write(SHOP, Some(1), &shop("Other 1.20 words", "prices/milk"), "proposed", &json!([]));
    assert_eq!(
        (says(&ana, SHOP), says(&bo, SHOP)),
        ((json!("waiting"), json!(true)), (json!("waiting"), json!(true)))
    );
    let no = json!({"key": SHOP, "saw": 2, "act": "refuse", "text": "Not so"});
    world.server.post(&world.ana, "/v1/team/review", &no).is(200);
    assert_eq!(says(&ana, SHOP), (json!("refused"), json!(false)));
}

/// The page with the new price in its words, by someone who may not say yes, and still with the old link.
fn corrected(world: &World) {
    world.set("prices/milk", Some(1), &json!(1.5), "proposed");
    let mut page = shop(&TEXT.replace("1.20", "1.50"), "prices/milk");
    page["_artifact"]["cites"][0]["at"]["passage"]["quote"] = json!("1.50");
    world.write(SHOP, Some(1), &page, "proposed", &json!([source("prices/milk", 1)]));
}

/// Scenario: decide-today: A corrected page that is out of date gets its yes
#[test]
fn a_yes_covers_what_moved_below_as_it_was_shown() {
    let world = World::new();
    let (ana, bo) = (Person::new(&world.server, &world.ana), Person::new(&world.server, &world.bo));
    let cy = world.folder.key("acme", "people/cy", "read").1;
    let cy = Person::new(&world.server, &cy);
    let stranger = Person::new(&world.server, &world.folder.key("beta", "people/eve", "approve").1);
    corrected(&world);
    let page = ana.open(SHOP);
    let below = &page["below"][0];
    assert_eq!(
        (&below["key"], &below["used"], &below["version"], &below["was"], &below["now"]),
        (&json!("prices/milk"), &json!(1), &json!(2), &json!(1.2), &json!(1.5)),
        "both values are there to be read: {page}"
    );
    assert_eq!(page["values"], json!([]), "the words say the new one already");
    bo.yes_to_all(&page).refused(403, "forbidden");
    cy.yes_to_all(&page).refused(403, "forbidden");
    let shown = ana.look(SHOP, 2);
    stranger.yes_with(SHOP, 2, &shown, &page["moved"]).refused(404, "unknown_name");
    assert_eq!((world.history(SHOP).len(), world.decisions()), (2, vec![json!(1)]));

    let done = ana.yes_to_all(&page).is(200).json();
    assert_eq!((&done["version"], done["decision"].is_object()), (&json!(3), true), "{done}");
    let now = ana.open(SHOP);
    assert_eq!((&now["standing"], &now["waits"]), (&json!("approved"), &json!(false)));
    assert_eq!((&now["moved"], &now["below"]), (&json!([]), &json!([])));
    let versions = world.history(SHOP);
    assert_eq!((text(&versions[0]), text(&versions[1])), (TEXT, text(&versions[2])), "all versions stay");
    assert_eq!(versions[2]["fact"]["rests_on"], json!([source("prices/milk", 2)]));
    assert_eq!(world.decisions(), [1, 3]);
    // The same yes a second time finds something newer.
    ana.yes_with(SHOP, 2, &shown, &page["moved"]).refused(409, "conflict");
}

/// Scenario: decide-today: Something below changes after it was shown
#[test]
fn what_changed_after_the_screen_is_not_covered() {
    let world = World::new();
    let ana = Person::new(&world.server, &world.ana);
    corrected(&world);
    let (page, shown) = (ana.open(SHOP), ana.look(SHOP, 2));
    world.set("prices/milk", Some(2), &json!(9), "proposed");
    let refused = |answer: Answer, code: &str| {
        answer.refused(409, code);
        assert_eq!((world.history(SHOP).len(), world.decisions()), (2, vec![json!(1)]), "nothing is written");
        assert_eq!(
            ana.open(SHOP)["moved"],
            json!([source("prices/milk", world.history("prices/milk").len() as u64)])
        );
    };
    refused(ana.yes_with(SHOP, 2, &shown, &page["moved"]), "conflict");
    // The versions of before with the screen of now, and a screen that shows none of it.
    refused(ana.yes_with(SHOP, 2, &ana.look(SHOP, 2), &page["moved"]), "conflict");
    refused(ana.yes_with(SHOP, 2, &ana.look(SHOP, 2), &json!([])), "conflict");
    // The words say neither the value of then nor the one of now.
    refused(ana.yes_to_all(&ana.open(SHOP)), "not_right");
    world.set("prices/milk", Some(3), &json!(1.5), "wrong");
    refused(ana.yes_to_all(&ana.open(SHOP)), "not_right");
}

/// Scenario: decide-today: A yes that does not say what was seen
#[test]
fn a_yes_without_what_was_seen_leaves_the_sign() {
    let world = World::new();
    let ana = Person::new(&world.server, &world.ana);
    corrected(&world);
    world.approve(SHOP, 2);
    let page = ana.open(SHOP);
    assert_eq!(
        (&page["moved"], &page["approved"]["look"]),
        (&json!([source("prices/milk", 2)]), &json!(true))
    );
    // With what was seen, also after that.
    ana.yes_to_all(&page).is(200);
    assert_eq!(ana.open(SHOP)["moved"], json!([]));
    let no = json!({"key": SHOP, "saw": 3, "act": "refuse", "text": "No", "moved": []});
    world.server.post(&world.ana, "/v1/do/page.decide", &no).refused(400, "invalid");
}

/// A first yes, and one after a no, can cover what moved too: whoever says it has seen both.
#[test]
fn a_first_yes_covers_what_moved_too() {
    let world = World::new();
    let ana = Person::new(&world.server, &world.ana);
    let links = json!([source("prices/milk", 1)]);
    world.write("notes/two", None, &shop(TEXT, "prices/milk"), "proposed", &links);
    world.set("prices/milk", Some(1), &json!(1.5), "proposed");
    let page = ana.open("notes/two");
    assert_eq!(page["approved"], Value::Null);
    let done = ana.yes_to_all(&page).is(200).json();
    assert_eq!(done["version"], 2);
    assert_eq!(text(&world.history("notes/two")[1]), TEXT.replace("1.20", "1.50"));

    world.set("prices/milk", Some(2), &json!(1.6), "proposed");
    let no = json!({"key": "notes/two", "saw": 2, "act": "refuse", "text": "It is old"});
    world.server.post(&world.ana, "/v1/do/page.decide", &no).is(200);
    let done = ana.yes_to_all(&ana.open("notes/two")).is(200).json();
    assert_eq!((&done["version"], &ana.open("notes/two")["standing"]), (&json!(3), &json!("approved")));
}

/// What stands between is out of date itself: nobody was shown what is further down, so nothing is written.
#[test]
fn a_page_between_has_to_be_right_first() {
    let world = World::new();
    let ana = Person::new(&world.server, &world.ana);
    let page = |words: &str| json!({"_artifact": {"title": "All", "body": {"markdown": words}}});
    world.write("notes/all", None, &page("One\n"), "proposed", &json!([source(SHOP, 1)]));
    world.approve("notes/all", 1);
    corrected(&world);
    let open = ana.open("notes/all");
    assert_eq!(open["moved"], json!([source(SHOP, 2)]));
    assert_eq!((&open["below"][0]["title"], &open["below"][0]["was"]), (&json!("The shop"), &Value::Null));
    ana.yes_to_all(&open).refused(409, "not_right");
    assert_eq!(world.history("notes/all").len(), 1);
    ana.yes_to_all(&ana.open(SHOP)).is(200);
    ana.yes_to_all(&ana.open("notes/all")).is(200);
    assert_eq!(ana.open("notes/all")["moved"], json!([]));
}

/// Scenario: decide-today: The yes is refused after all
#[test]
fn a_page_that_was_brought_up_and_got_no_yes_still_waits_for_one() {
    let world = World::new();
    let ana = Person::new(&world.server, &world.ana);
    let ben = Person::new(&world.server, &world.folder.key("acme", "people/ben", "approve").1);
    corrected(&world);
    let page = ana.open(SHOP);
    // So long a text is refused only with the yes, when the version for it is there already.
    let yes = json!({"key": SHOP, "saw": 2, "act": "approve", "shown": ana.look(SHOP, 2), "moved": page["moved"], "text": "a".repeat(100_000)});
    ana.post("/v1/do/page.decide", &yes).refused(400, "invalid");
    assert_eq!((world.history(SHOP).len(), world.decisions()), (3, vec![json!(1)]), "nobody approved it");
    for person in [&ana, &ben] {
        let now = person.open(SHOP);
        assert_eq!(
            (&now["version"], &now["standing"], &now["waits"]),
            (&json!(3), &json!("waiting"), &json!(true))
        );
        assert_eq!((&now["approved"]["version"], &now["approved"]["look"]), (&json!(1), &json!(true)));
    }
    ben.yes(SHOP, 3).is(200);
    assert_eq!(ana.open(SHOP)["standing"], "approved");
}
