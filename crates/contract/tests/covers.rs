//! The pictures that a page can name and those that the app can draw are the same.

use factkeep_contract::Cover;

#[test]
fn the_app_offers_each_cover_in_the_order_of_the_server() {
    let app = include_str!("../../../web/design/covers.tsx");
    let words = Cover::ALL.map(|cover| format!("\"{}\"", cover.word())).join(", ");
    assert!(app.contains(&format!("COVERS = [{words}] as const;")), "`web/design/covers.tsx` needs {words}");
}
