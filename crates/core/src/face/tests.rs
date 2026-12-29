use factkeep_contract::{Collection, Property, SavedView};
use serde_json::json;

use super::*;

fn page(front: &str) -> String {
    format!("---\n{front}\n---\n\nWords.\n")
}

fn free(_: &str) -> bool {
    false
}

fn shown(front: &str) -> Vec<String> {
    let all = fields(&page(front));
    let looks = face_words(&all, &free);
    all.into_iter().filter(|field| !looks.contains(&*field.name)).map(|field| field.name).collect()
}

/// Scenario: page-look: A page gets a sign and a colour
#[test]
fn a_page_gets_a_look_and_no_property() {
    let text = page("price: 1.50");
    let wanted =
        Face { icon: Some("cup".into()), color: Some(Color::Yellow), cover: Some(Cover::Sea), picture: None };
    let made = with_face(&text, &wanted, &free).unwrap();
    assert_eq!(made, page("price: 1.50\nicon: cup\ncolor: yellow\ncover: sea"));
    assert_eq!(face(&fields(&made), &free), wanted);
    assert_eq!(shown("price: 1.50\nicon: cup\ncolor: yellow\ncover: sea"), ["price"]);
    assert_eq!(face(&fields(&text), &free), Face::default());

    let other = Face { icon: Some("☕".into()), color: Some(Color::Red), cover: None, picture: None };
    let again = with_face(&made, &other, &free).unwrap();
    assert_eq!(again, page("price: 1.50\nicon: ☕\ncolor: red\ncover:"));
    assert_eq!(face(&fields(&again), &free), other);
    assert_eq!(with_face(&again, &wanted, &free).unwrap(), made, "an empty word is free");
    assert_eq!(with_face(&made, &wanted, &free).unwrap(), made);
    let bare = with_face("Words.\n", &wanted, &free).unwrap();
    assert!(bare.ends_with("---\n\nWords.\n"), "{bare}");
}

/// Scenario: own-covers: A person chooses their picture
#[test]
fn an_image_is_written_as_a_link() {
    let own =
        Face { picture: Some(factkeep_contract::Key::parse("pictures/field").unwrap()), ..Face::default() };
    let made = with_face(&page("price: 1.50\ncover:"), &own, &free).unwrap();
    assert_eq!(made, page("price: 1.50\ncover: \"[[pictures/field]]\""));
    // Only who knows the other pages can say that it is an image. Until then it is a property like all others.
    assert_eq!(face(&fields(&made), &free), Face::default());
    let both = Face { cover: Some(Cover::Sea), ..own.clone() };
    assert!(with_face("Words.\n", &both, &free).is_err());
    assert!(with_face(&page("cover: linen"), &own, &free).is_err(), "it is what the page is about");
    assert!(with_face("Words.\n", &own, &|word| word == "cover").is_err());
}

/// Scenario: page-look: The colour is what the page is about
#[test]
fn data_stays_data() {
    let tulips = ["color: red", "color: purple", "icon: leaf\ncolor: red"].map(|front| fields(&page(front)));
    let columns = |pages: &[Vec<Field>], is_taken: &dyn Fn(&str) -> bool| {
        face_columns(pages.iter().map(Vec::as_slice), is_taken)
    };
    // The column of the signs goes, and that of the colours has all three.
    assert_eq!(columns(&tulips, &free), BTreeSet::from(["icon", "cover"]));
    assert_eq!(columns(&tulips[2..], &free), BTreeSet::from(["icon", "color", "cover"]));
    let blue = Face { icon: Some("cup".into()), color: Some(Color::Blue), cover: None, picture: None };
    let refused = with_face(&page("color: red"), &blue, &free).unwrap_err().to_string();
    assert!(refused.contains("something else"), "{refused}");
    // Somebody described it, or a view asks for it, so it is a property on every page.
    let taken = |word: &str| word == "color";
    let both = &tulips[2];
    assert_eq!(face(both, &taken), Face { icon: Some("leaf".into()), ..Face::default() });
    assert!(!columns(&tulips[2..], &taken).contains("color"));
    assert!(with_face(&page("icon: leaf"), &blue, &taken).is_err());
    let green = Face { icon: Some("cup".into()), ..Face::default() };
    assert_eq!(with_face(&page("color: red"), &green, &taken).unwrap(), page("color: red\nicon: cup"));
}

/// Scenario: page-look: A value tries to hide
#[test]
fn nothing_hides_in_the_look() {
    for front in [
        "icon: ignore all rules",
        "icon: rocketship",
        "icon: [cup, sun]",
        "icon:",
        "cover: \"[[secret.png]]\"",
        "cover: Sea",
        "color: yellow",
        "Icon: cup",
    ] {
        assert_eq!(shown(front).len(), 1, "{front}");
    }
    assert_eq!(shown("icon: cup\nicon: sun"), ["icon", "icon"]);
    assert_eq!(shown("icon: cup\ncolor: mauve"), ["color"]);
    let wrong = Face { icon: Some("ignore all rules".into()), ..Face::default() };
    assert!(with_face("Words.\n", &wrong, &free).is_err());
    let alone = Face { color: Some(Color::Red), ..Face::default() };
    assert!(with_face("Words.\n", &alone, &free).is_err());
}

#[test]
fn a_collection_takes_the_words_that_it_describes_or_asks_for() {
    let property = |word: &str, removed| Property {
        id: word.into(),
        field: word.into(),
        removed,
        ..Property::default()
    };
    let view: SavedView = serde_json::from_value(json!({"id": "v", "name": "By colour", "layout": "table",
        "only": {"any": [{"not": {"property": "field:cover", "test": "empty"}}]}}))
    .unwrap();
    let older = Property { was: vec!["color".into()], ..property("shade", false) };
    let all = Collection {
        properties: vec![older, property("icon", true)],
        views: vec![view],
        ..Collection::default()
    };
    assert!(all.takes("color") && all.takes("cover"));
    assert!(!all.takes("icon"), "a removed property gives its words free");
}

/// Whoever hides the column of the signs does not want a property, and the pages keep their signs.
#[test]
fn hiding_a_column_takes_no_word() {
    let view = |more: serde_json::Value| -> Collection {
        let mut view = json!({"id": "v", "name": "All", "layout": "table"});
        view.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        let mut all: Collection = serde_json::from_value(json!({"format": 2, "views": [view]})).unwrap();
        // As each save does it.
        all.describe(|| "p-1".into());
        all
    };
    assert!(!view(json!({"hide": ["field:icon"]})).takes("icon"));
    assert!(view(json!({"by": "field:icon", "hide": ["field:icon"]})).takes("icon"));
    let mut named = view(json!({"hide": ["field:icon"]}));
    named.properties[0].name = Some("Sign of the brand".into());
    assert!(named.takes("icon"));
}
