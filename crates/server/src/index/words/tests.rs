use rusqlite::Connection;

use super::*;

/// The pages, by their place, that the word search of SQLite finds.
fn found(pages: &[&str], asked: &str) -> Vec<isize> {
    let index = Connection::open_in_memory().unwrap();
    index.execute_batch("CREATE VIRTUAL TABLE words USING fts5(text, tokenize = 'ascii')").unwrap();
    for (at, page) in (0isize..).zip(pages) {
        index.execute("INSERT INTO words (rowid, text) VALUES (?1, ?2)", (at, cut(page))).unwrap();
    }
    let words = Asked::read(asked).words;
    if words.is_empty() {
        return Vec::new();
    }
    let question = words.iter().map(Word::question).collect::<Vec<_>>().join(" AND ");
    let mut query = index.prepare("SELECT rowid FROM words WHERE words MATCH ?1 ORDER BY rowid").unwrap();
    query.query_map([&question], |row| row.get(0)).unwrap().map(Result::unwrap).collect()
}

fn finds(page: &str, asked: &str) -> bool {
    found(&[page], asked) == [0]
}

/// Scenario: page-search: Someone types without accents
#[test]
fn accents_and_capitals_do_not_matter() {
    for (page, asked) in [
        ("đường phố", "duong"),
        ("Đà Nẵng", "da nang"),
        ("Ångström", "angstrom"),
        ("Ångström", "Ångström"),
        ("đường phố", "ĐƯỜNG"),
        // The accent is a sign of its own, on one side or on the other.
        ("cafe\u{301}", "café"),
        ("café", "cafe\u{301}"),
        ("Straße", "STRASSE"),
        ("ΟΔΟΣ", "οδός"),
        ("οδός", "ΟΔΟΣ"),
        ("Ёлка", "елка"),
        ("Ｆｕｌｌ　ｗｉｄｔｈ １２", "full 12"),
        ("soft\u{ad}ware", "software"),
    ] {
        assert!(finds(page, asked), "{asked} in {page}");
    }
}

/// Scenario: page-search: Two signs in a sentence
#[test]
fn signs_of_chinese_and_japanese_stand_in_their_order() {
    let page = "東京都の会議室";
    for asked in ["会議", "東京", "室", "東京都の会議室", "の", "東京 会議"] {
        assert!(finds(page, asked), "{asked}");
    }
    for asked in ["議会", "京東", "東会", "東京 大阪"] {
        assert!(!finds(page, asked), "{asked}");
    }
    for page in ["会。議", "会 議", "会\n議", "会a議"] {
        assert!(!finds(page, "会議"), "{page}");
    }
    // What stands between two rows cannot be looked for.
    assert_eq!(Asked::read("\u{e000}").words, []);
}

/// Scenario: page-search: Latin letters stand beside them
#[test]
fn letters_beside_signs_are_words_of_their_own() {
    for asked in ["iphone", "手机", "iPhone手机", "手机 iPhone"] {
        assert!(finds("新的iPhone手机", asked), "{asked}");
    }
}

/// Scenario: page-search: A Hindi word
#[test]
fn a_word_stays_whole_in_twelve_scripts() {
    let scripts = [
        ("Latin", "Tomaten säen", "saen"),
        ("Greek", "καλημέρα κόσμε", "κόσμε"),
        ("Cyrillic", "зелёный чай", "чай"),
        ("Hebrew", "שלום עולם", "עולם"),
        ("Arabic", "الشاي الأخضر", "الأخضر"),
        ("Hindi", "हिन्दी भाषा", "भाषा"),
        ("Tamil", "தமிழ் மொழி", "மொழி"),
        ("Thai", "ภาษาไทย ง่าย", "ง่าย"),
        ("Korean", "회의실에서 만나요", "회의실"),
        ("Chinese", "绿茶很好喝", "好喝"),
        ("Japanese", "ガラスの急須", "急須"),
        // It is younger than the tables of SQLite.
        ("Adlam", "𞤀𞤣𞤤𞤢𞤥 𞤆𞤵𞤤𞤢𞤪", "𞤆𞤵𞤤𞤢𞤪"),
    ];
    let pages = scripts.map(|(_, page, _)| page);
    for (at, (script, page, asked)) in (0..).zip(scripts) {
        assert_eq!(found(&pages, asked), [at], "{script}");
        assert_eq!(found(&pages, page), [at], "{script}, all of it");
    }
    let count = |text: &str| cut(text).split(' ').count();
    assert_eq!([count("हिन्दी भाषा"), count("ภาษาไทย ง่าย"), count("தமிழ் மொழி")], [2; 3]);
}

/// Two small strokes make another letter in Japanese, however they are stored.
#[test]
fn japanese_strokes_count() {
    for page in ["ガラス", "ｶﾞﾗｽ", "カ\u{3099}ラス"] {
        assert!(finds(page, "ガラス") && finds(page, "ｶﾞﾗｽ"), "{page}");
        assert!(!finds(page, "カラス"), "{page}");
    }
    // No letter of its own exists for this one, so the strokes stay with their sign.
    assert!(finds("か\u{309a}な", "か\u{309a}") && !finds("か\u{309a}な", "かな"));
    // The same sign in another shape.
    assert!(finds("葛\u{e0100}城", "葛城"));
}

/// Scenario: page-search: There is only a sign
#[test]
fn a_sign_alone_asks_for_nothing() {
    for asked in ["+", " ", "", "\u{3000}", "\"", "* OR *", "()", "🍵"] {
        let words = Asked::read(asked).words;
        assert_eq!(
            words,
            if asked.contains("OR") { vec![Word::Start("or".into())] } else { vec![] },
            "{asked}"
        );
    }
    // What SQLite would act on is only a word here.
    for asked in ["\" OR \"", "text:tea", "NEAR(tea leaf)", "tea^", "-tea", "te\0a"] {
        found(&["tea leaf"], asked);
    }
}

/// Scenario: page-search: A name has signs in it
#[test]
fn signs_that_do_not_count_are_named() {
    let asked = |text: &str| Asked::read(text);
    assert_eq!(asked("C++"), Asked { words: vec![Word::Start("c".into())], left_out: ['+'].into() });
    assert_eq!(asked("C# & C++").left_out, ['#', '&', '+'].into());
    assert_eq!(asked("C# C++").words, [Word::Start("c".into())], "each word once");
    assert!(asked("green  tea\u{3000}手机").left_out.is_empty(), "a space is no sign");
    assert_eq!(found(&["about C", "about C++", "about tea"], "C++"), [0, 1]);
}

/// Scenario: page-search: One word is missing
#[test]
fn every_word_must_be_there() {
    assert_eq!(found(&["green tea", "green", "tea and more green"], "green tea"), [0, 2]);
    assert!(found(&["green", "tea"], "green tea").is_empty());
}

#[test]
fn only_three_letters_may_stand_inside_a_word() {
    let part = |text: &str| Asked::read(text).words[0].part().map(str::to_owned);
    assert_eq!(part("kosten").as_deref(), Some("kosten"));
    assert_eq!(part("ไทย").as_deref(), Some("ไทย"));
    assert_eq!((part("ko"), part("会議室"), part("đư")), (None, None, None));
    // A letter counts once, with all signs that belong to it.
    assert_eq!(part("हिन्"), None);
    assert!(finds("Reisekosten", "reise") && !finds("Reisekosten", "kosten"));
}
