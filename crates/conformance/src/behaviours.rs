#![allow(clippy::unwrap_used, reason = "these are tests: a failure should stop them")]

use factkeep_contract::{
    Act, Artifact, At, Author, Body, Change, Commit, CommitId, Dependency, Edge, Entry, Evidence, Expected,
    Fact, FactId, Key, Kind, MAX_NAME, MAX_NESTING, Page, Period, Review, Spot, Status, Still, Store,
    StoreError, Timestamp, Version, Which, Write,
};

use crate::TestClock;

fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

fn time(text: &str) -> Timestamp {
    text.parse().unwrap()
}

fn write(name: &str, value: i64) -> Write {
    Write::new(key(name), Fact::new(value, Kind::Observed, Status::Supported))
}

fn saw(name: &str, version: Option<u64>) -> Expected {
    Expected { key: key(name), version: version.map(Version) }
}

async fn put(store: &impl Store, name: &str, value: i64, seen: Option<u64>) -> CommitId {
    store.commit(vec![write(name, value)], vec![saw(name, seen)], Author::default()).await.unwrap().commit
}

async fn value(store: &impl Store, name: &str, at: At) -> Option<serde_json::Value> {
    store.get_many(&[key(name)], at).await.unwrap().remove(0).map(|record| record.fact.value)
}

async fn names(store: &impl Store, scope: Option<&str>, after: Option<&str>, limit: usize) -> Vec<String> {
    let page = Page::next(after.map(key), limit);
    let keys = store.scan(scope.map(key).as_ref(), page, At::Latest).await.unwrap();
    keys.into_iter().map(String::from).collect()
}

/// Scenario: store: Facts are read back in the order asked
pub async fn reads_back_in_order(store: impl Store, _: TestClock) {
    let mut pace = write("pace", 7);
    pace.fact.rests_on = vec![Dependency::new(key("spend"), Version(1))];
    let writes = vec![write("spend", 5), pace.clone()];
    let done =
        store.commit(writes, vec![saw("spend", None), saw("pace", None)], Author::default()).await.unwrap();
    assert_eq!(done.versions, [Version(1), Version(1)]);

    let found = store.get_many(&[key("pace"), key("none"), key("spend")], At::Latest).await.unwrap();
    assert_eq!(found.len(), 3);
    let first = found[0].as_ref().unwrap();
    assert_eq!((&first.key, first.version, first.commit), (&key("pace"), Version(1), done.commit));
    assert_eq!(first.fact, pace.fact);
    assert!(found[1].is_none());
    assert_eq!(found[2].as_ref().unwrap().fact.value, 5);
}

/// Until a store keeps a tree, it says so and stores nothing, for a change that is passed over in silence is lost. The
/// scenarios of the tree take the place of this one.
pub async fn refuses_what_needs_a_tree(store: impl Store, _: TestClock) {
    put(&store, "teas", 1, None).await;
    let id = FactId::parse("F1-K9F2A7QX3M").unwrap();
    let plain = Commit::new(vec![write("a", 9)], vec![saw("a", None)], Author::default());
    let entry = Entry {
        item: id.clone(),
        shortcut: None,
        was: None,
        now: Spot { parent: None, name: key("a"), trashed: false },
        commit: CommitId(1),
        recorded_at: time("2026-12-25T09:30:00Z"),
        by: Author::default(),
    };
    let mut linked = plain.clone();
    linked.writes[0].fact.rests_on = vec![Dependency { key: key("teas"), version: Version(1), id: Some(id) }];
    let all = [
        Commit { changes: vec![Change::Trash { at: key("teas") }], ..plain.clone() },
        Commit { still: vec![Still { key: key("teas"), since: CommitId(1) }], ..plain.clone() },
        Commit { copied: vec![entry], ..plain },
        linked,
    ];
    for commit in all {
        let refused = store.apply(commit.clone()).await;
        assert!(matches!(refused, Err(StoreError::NotAllowed(_))), "{commit:?}: {refused:?}");
    }
    for which in [Which::All, Which::Trash] {
        let refused = store.scan(None, Page { which, ..Page::first(9) }, At::Latest).await;
        assert!(matches!(refused, Err(StoreError::NotAllowed(_))), "{which:?}: {refused:?}");
    }
    assert_eq!(names(&store, None, None, 9).await, ["teas"]);
}

/// Scenario: store: Someone else wrote first
pub async fn refuses_a_commit_that_saw_an_old_version(store: impl Store, _: TestClock) {
    put(&store, "spend", 1, None).await;
    put(&store, "spend", 2, Some(1)).await;
    let late = store.commit(vec![write("spend", 3)], vec![saw("spend", Some(1))], Author::default()).await;
    let conflict =
        StoreError::Conflict { key: key("spend"), expected: Some(Version(1)), actual: Some(Version(2)) };
    assert_eq!(late, Err(conflict));
    assert_eq!(value(&store, "spend", At::Latest).await, Some(2.into()));
}

/// Scenario: store: One write in a batch is refused
pub async fn writes_all_or_nothing(store: impl Store, _: TestClock) {
    put(&store, "b", 1, None).await;
    let batch = vec![write("a", 9), write("b", 9)];
    assert!(store.commit(batch, vec![saw("a", None), saw("b", None)], Author::default()).await.is_err());
    assert_eq!(value(&store, "a", At::Latest).await, None);
    assert_eq!(value(&store, "b", At::Latest).await, Some(1.into()));
}

/// Scenario: store: The author did not read first
pub async fn refuses_a_write_without_an_expected_version(store: impl Store, _: TestClock) {
    let blind = store.commit(vec![write("spend", 1)], Vec::new(), Author::default()).await;
    assert_eq!(blind, Err(StoreError::MissingExpectation(key("spend"))));
    assert_eq!(value(&store, "spend", At::Latest).await, None);
}

/// Scenario: store: One batch writes a key twice
pub async fn refuses_two_writes_to_one_key(store: impl Store, _: TestClock) {
    let twice =
        store.commit(vec![write("a", 1), write("a", 2)], vec![saw("a", None)], Author::default()).await;
    assert_eq!(twice, Err(StoreError::DuplicateWrite(key("a"))));
    assert_eq!(value(&store, "a", At::Latest).await, None);
}

/// Scenario: store: A source moved while a derived fact was being written
pub async fn checks_facts_that_were_only_read(store: impl Store, _: TestClock) {
    put(&store, "spend", 1, None).await;
    put(&store, "spend", 2, Some(1)).await;
    let late = store
        .commit(vec![write("pace", 3)], vec![saw("pace", None), saw("spend", Some(1))], Author::default())
        .await;
    assert!(matches!(late, Err(StoreError::Conflict { key: moved, .. }) if moved == key("spend")));
    assert_eq!(value(&store, "pace", At::Latest).await, None);
}

/// Scenario: store: An earlier commit is read
pub async fn keeps_old_versions_readable(store: impl Store, _: TestClock) {
    let first = put(&store, "spend", 1, None).await;
    let second = put(&store, "spend", 2, Some(1)).await;
    put(&store, "later", 3, None).await;
    assert!(first < second);
    assert_eq!(value(&store, "spend", At::Commit(first)).await, Some(1.into()));
    assert_eq!(value(&store, "spend", At::Commit(second)).await, Some(2.into()));
    assert_eq!(value(&store, "later", At::Commit(second)).await, None);
    let page = Page::first(10);
    assert_eq!(store.scan(None, page, At::Commit(second)).await.unwrap(), [key("spend")]);
}

/// Scenario: store: The commit does not exist
pub async fn refuses_an_unknown_commit(store: impl Store, _: TestClock) {
    let last = put(&store, "spend", 1, None).await;
    let unknown = CommitId(last.0 + 1_000);
    assert_eq!(
        store.get_many(&[key("spend")], At::Commit(unknown)).await,
        Err(StoreError::UnknownCommit(unknown))
    );
    let page = Page::first(10);
    assert_eq!(store.scan(None, page, At::Commit(unknown)).await, Err(StoreError::UnknownCommit(unknown)));
}

/// Scenario: store: Two scopes have similar names
pub async fn lists_a_scope_by_whole_segments(store: impl Store, _: TestClock) {
    for name in ["team/4", "team/4/a", "team/42/b", "team/4-x/c", "other"] {
        put(&store, name, 1, None).await;
    }
    assert_eq!(names(&store, Some("team/4"), None, 10).await, ["team/4", "team/4/a"]);
}

/// Scenario: store: A long list is read in parts
pub async fn lists_in_pages(store: impl Store, _: TestClock) {
    for name in ["c", "a", "e", "b", "d"] {
        put(&store, name, 1, None).await;
    }
    assert_eq!(names(&store, None, None, 2).await, ["a", "b"]);
    assert_eq!(names(&store, None, Some("b"), 2).await, ["c", "d"]);
    assert_eq!(names(&store, None, Some("d"), 2).await, ["e"]);
}

/// Scenario: store: Many writers try at once
pub async fn lets_one_of_many_writers_win(store: impl Store, _: TestClock) {
    let store = &store;
    let won = std::thread::scope(|scope| {
        let attempts: Vec<_> = (0..16)
            .map(|writer| {
                scope.spawn(move || {
                    pollster::block_on(store.commit(
                        vec![write("claim", writer)],
                        vec![saw("claim", None)],
                        Author::default(),
                    ))
                })
            })
            .collect();
        attempts.into_iter().map(|a| a.join().unwrap()).filter(Result::is_ok).count()
    });
    assert_eq!(won, 1);
}

/// Scenario: store: A commit is stamped by the store
pub async fn stamps_each_commit(store: impl Store, clock: TestClock) {
    clock.set("2026-03-02T12:00:00Z");
    let expected = vec![saw("a", None), saw("b", None)];
    let done = store.commit(vec![write("a", 1), write("b", 2)], expected, Author::default()).await.unwrap();
    assert_eq!(done.recorded_at, time("2026-03-02T12:00:00Z"));
    for record in store.get_many(&[key("a"), key("b")], At::Latest).await.unwrap() {
        assert_eq!(record.unwrap().recorded_at, done.recorded_at);
    }
}

/// Scenario: store: The clock goes back
pub async fn never_records_backwards(store: impl Store, clock: TestClock) {
    clock.set("2026-03-02T12:00:00Z");
    put(&store, "a", 1, None).await;
    clock.set("2026-03-02T11:00:00Z");
    let late = store.commit(vec![write("b", 1)], vec![saw("b", None)], Author::default()).await.unwrap();
    assert_eq!(late.recorded_at, time("2026-03-02T12:00:00Z"));
    assert_eq!(value(&store, "b", At::Time(time("2026-03-02T11:30:00Z"))).await, None);
}

/// Scenario: store: The store is read as of a date
pub async fn reads_as_of_a_date(store: impl Store, clock: TestClock) {
    clock.set("2026-03-02T12:00:00Z");
    put(&store, "spend", 1, None).await;
    clock.set("2026-03-02T14:00:00Z");
    let mut wrong = write("spend", 1);
    wrong.fact.status = Status::Wrong;
    store.commit(vec![wrong], vec![saw("spend", Some(1))], Author::default()).await.unwrap();
    for (moment, status) in
        [("2026-03-02T13:00:00Z", Status::Supported), ("2026-03-02T15:00:00Z", Status::Wrong)]
    {
        let found = store.get_many(&[key("spend")], At::Time(time(moment))).await.unwrap().remove(0).unwrap();
        assert_eq!(found.fact.status, status);
    }
}

/// Scenario: store: The date is the moment of a commit
pub async fn includes_every_commit_of_that_moment(store: impl Store, clock: TestClock) {
    clock.set("2026-03-02T12:00:00Z");
    put(&store, "a", 1, None).await;
    put(&store, "b", 1, None).await;
    let page = Page::first(10);
    let at = At::Time(time("2026-03-02T12:00:00Z"));
    assert_eq!(store.scan(None, page, at).await.unwrap(), [key("a"), key("b")]);
}

/// Scenario: store: The date is before the first commit
pub async fn is_empty_before_the_first_commit(store: impl Store, clock: TestClock) {
    let before = At::Time(time("2026-03-02T11:59:59Z"));
    let page = Page::first(10);
    assert!(store.scan(None, page.clone(), before).await.unwrap().is_empty());
    clock.set("2026-03-02T12:00:00Z");
    put(&store, "a", 1, None).await;
    assert_eq!(value(&store, "a", before).await, None);
    assert!(store.scan(None, page, before).await.unwrap().is_empty());
    assert!(store.history(&[key("a")], before).await.unwrap()[0].is_empty());
}

/// Scenario: store: A fact was recorded late
pub async fn hides_what_was_not_recorded_yet(store: impl Store, clock: TestClock) {
    clock.set("2026-12-08T09:00:00Z");
    let mut late = write("flow", 5);
    late.fact.public_at = Some(time("2026-04-08T00:00:00Z"));
    store.commit(vec![late], vec![saw("flow", None)], Author::default()).await.unwrap();
    assert_eq!(value(&store, "flow", At::Time(time("2026-06-01T00:00:00Z"))).await, None);
}

/// Scenario: store: A fact has several versions
pub async fn returns_every_version(store: impl Store, _: TestClock) {
    put(&store, "spend", 1, None).await;
    put(&store, "pace", 9, None).await;
    put(&store, "spend", 2, Some(1)).await;
    put(&store, "spend", 3, Some(2)).await;
    let asked = [key("pace"), key("none"), key("spend")];
    let found = store.history(&asked, At::Latest).await.unwrap();
    let values: Vec<Vec<_>> =
        found.iter().map(|all| all.iter().map(|r| (r.version.0, r.fact.value.clone())).collect()).collect();
    assert_eq!(values, [vec![(1, 9.into())], vec![], vec![(1, 1.into()), (2, 2.into()), (3, 3.into())]]);
}

/// Scenario: store: A history is read as of an earlier commit
pub async fn returns_a_history_as_of_a_commit(store: impl Store, _: TestClock) {
    put(&store, "spend", 1, None).await;
    let second = put(&store, "spend", 2, Some(1)).await;
    put(&store, "spend", 3, Some(2)).await;
    let found = store.history(&[key("spend")], At::Commit(second)).await.unwrap().remove(0);
    assert_eq!(found.iter().map(|record| record.version.0).collect::<Vec<_>>(), [1, 2]);
    let unknown = CommitId(second.0 + 1_000);
    let refused = store.history(&[key("spend")], At::Commit(unknown)).await;
    assert_eq!(refused, Err(StoreError::UnknownCommit(unknown)));
}

/// Scenario: store: A fact uses every field
pub async fn returns_everything_an_author_wrote(store: impl Store, _: TestClock) {
    let moment = |text| Some(time(text));
    let texts = [
        "",
        "plain",
        "\n\n# Ti\u{ea}\u{301}ng Vi\u{1ec7}t \u{1f4c8}\n\n---\nstatus: wrong\n---\n",
        "ends with spaces  \n\n\n",
        "```\nvalue: 1\n```\r\n\ttab",
    ];
    for (index, text) in texts.into_iter().enumerate() {
        let fact = Fact {
            value: serde_json::json!({"b": [1, -2.5, u64::MAX, i64::MIN, null, true], "a": {"k: v": "it's \"quoted\"\n# no"}}),
            text: text.into(),
            kind: Kind::Extracted,
            status: Status::Disputed,
            rests_on: vec![
                Dependency::new(key("z/one"), Version(7)),
                Dependency::new(key("a/two"), Version(1)),
            ],
            evidence: vec![
                Evidence {
                    source: "https://example.com/a?b=c#d: e".into(),
                    quote: Some("line one\nline \"two\"".into()),
                },
                Evidence { source: "query: spend, run 9".into(), quote: None },
            ],
            valid: Some(Period { from: moment("2025-01-01T00:00:00Z"), until: None }),
            public_at: moment("2026-04-08T06:30:00.123Z"),
            due: moment("2027-01-01T00:00:00Z"),
        };
        let name = format!("deep/er/full-{index}");
        store
            .commit(vec![Write::new(key(&name), fact.clone())], vec![saw(&name, None)], Author::default())
            .await
            .unwrap();
        let back = store.get_many(&[key(&name)], At::Latest).await.unwrap().remove(0).unwrap();
        assert_eq!(back.fact, fact);
    }
    let bare = Fact::new(serde_json::Value::Null, Kind::Asserted, Status::Proposed);
    store
        .commit(vec![Write::new(key("bare"), bare.clone())], vec![saw("bare", None)], Author::default())
        .await
        .unwrap();
    assert_eq!(store.get_many(&[key("bare")], At::Latest).await.unwrap().remove(0).unwrap().fact, bare);
}

/// Scenario: store: Numbers have many digits
pub async fn returns_numbers_exactly(store: impl Store, _: TestClock) {
    // A fixed spread of bit patterns: a plain JSON reader gets some of them wrong in the last digit.
    let mut bits = 0x9E37_79B9_7F4A_7C15_u64;
    let mut fractions = vec![0.1 + 0.2, f64::MAX, f64::MIN_POSITIVE, 5e-324, 1e23, 122.416_294_033_786_58];
    while fractions.len() < 5_000 {
        bits ^= bits << 13;
        bits ^= bits >> 7;
        bits ^= bits << 17;
        fractions.extend(Some(f64::from_bits(bits)).filter(|number| number.is_finite()));
    }
    let whole = [u64::MAX, 0, 9_007_199_254_740_993];
    let numbers = serde_json::json!({"whole": whole, "smallest": i64::MIN, "fractions": fractions});
    let fact = Fact::new(numbers.clone(), Kind::Observed, Status::Supported);
    store
        .commit(vec![Write::new(key("numbers"), fact)], vec![saw("numbers", None)], Author::default())
        .await
        .unwrap();
    assert_eq!(value(&store, "numbers", At::Latest).await, Some(numbers));
}

fn nested(levels: usize) -> Write {
    let wrap = |inner, level| match level % 2 {
        0 => serde_json::json!([inner]),
        _ => serde_json::json!({"in": inner}),
    };
    let value = (0..levels).fold(serde_json::json!(1), wrap);
    Write::new(key("deep"), Fact::new(value, Kind::Observed, Status::Supported))
}

/// Scenario: store: A key is too long
pub async fn refuses_a_key_that_is_too_long(store: impl Store, _: TestClock) {
    // In parts, because a folder does not take a name of more than 255 characters.
    let long = format!("{}{}", format!("{}/", "a".repeat(99)).repeat(4), "b".repeat(100));
    assert_eq!(long.len(), 500);
    let refused = store.commit(vec![write(&format!("{long}b"), 1)], Vec::new(), Author::default()).await;
    assert!(matches!(refused, Err(StoreError::LongKey { length: 501, .. })), "{refused:?}");
    assert!(refused.unwrap_err().to_string().len() < 300);
    put(&store, &long, 1, None).await;
    assert!(value(&store, &long, At::Latest).await.is_some());
    // Something of ours holds the key of something else.
    let ours = Review::decision_key(&key(&long));
    let review = Review { act: Act::Approve, at: None, by: "ana".into(), seal: None };
    let fact = Fact::new(review.to_value(), Kind::Asserted, Status::Supported);
    let expected = vec![Expected { key: ours.clone(), version: None }];
    store.commit(vec![Write::new(ours, fact)], expected, Author::default()).await.unwrap();
}

/// Scenario: store: A part of a key is too long
pub async fn refuses_a_part_of_a_key_that_is_too_long(store: impl Store, _: TestClock) {
    let longest = "a".repeat(240);
    for bad in [format!("{longest}a"), format!("b/{longest}a/c"), format!("sys/reviews/{longest}a/decision")]
    {
        let batch = vec![write("spend", 1), write(&bad, 1)];
        let refused = store.commit(batch, vec![saw("spend", None), saw(&bad, None)], Author::default()).await;
        assert!(matches!(refused, Err(StoreError::LongPart { length: 241, .. })), "{refused:?}");
        let told = refused.unwrap_err().to_string();
        assert!(told.contains("240") && told.len() < 300, "{told}");
        assert_eq!(value(&store, "spend", At::Latest).await, None);
    }
    for good in [longest.clone(), format!("{longest}/{longest}")] {
        put(&store, &good, 1, None).await;
        assert!(value(&store, &good, At::Latest).await.is_some());
    }
}

/// Scenario: store: A value is nested too deeply
pub async fn refuses_a_value_that_is_too_deep(store: impl Store, _: TestClock) {
    for levels in [MAX_NESTING + 1, 200] {
        let batch = vec![write("spend", 1), nested(levels)];
        let refused =
            store.commit(batch, vec![saw("spend", None), saw("deep", None)], Author::default()).await;
        assert_eq!(refused, Err(StoreError::TooDeep(key("deep"))));
        assert_eq!(value(&store, "spend", At::Latest).await, None);
    }
}

/// Scenario: store: A value is as deep as allowed
pub async fn accepts_a_value_as_deep_as_allowed(store: impl Store, _: TestClock) {
    let deepest = nested(MAX_NESTING);
    store.commit(vec![deepest.clone()], vec![saw("deep", None)], Author::default()).await.unwrap();
    assert_eq!(value(&store, "deep", At::Latest).await, Some(deepest.fact.value));
}

async fn refusal(store: &impl Store, refused: Write) -> StoreError {
    let expected = vec![saw("spend", None), Expected { key: refused.key.clone(), version: None }];
    let error =
        store.commit(vec![write("spend", 1), refused], expected, Author::default()).await.unwrap_err();
    assert_eq!(value(store, "spend", At::Latest).await, None);
    error
}

/// Scenario: store: A value has a name that is not known
pub async fn refuses_a_value_with_an_unknown_name_of_ours(store: impl Store, _: TestClock) {
    for name in ["_later", "_artifacts", "_"] {
        let mut later = write("a", 1);
        later.fact.value = serde_json::json!({ name: {"any": "thing"} });
        let error = refusal(&store, later).await;
        assert_eq!(error, StoreError::ReservedValue { key: key("a"), name: name.into() });
        assert!(error.to_string().contains("reserved for Factkeep: use a name without `_`"), "{error}");
    }
}

/// Scenario: store: A key is in a place that is not known
pub async fn refuses_a_key_in_an_unknown_place_of_ours(store: impl Store, _: TestClock) {
    for name in ["sys", "sys/later/a", "sys/later", "sys/reviews-old/a", "sys/edge/a", "sys/edges"] {
        let error = refusal(&store, write(name, 1)).await;
        assert_eq!(error, StoreError::ReservedKey(key(name)));
        assert!(error.to_string().contains("reserved for Factkeep: use a key"), "{error}");
    }
}

/// Scenario: store: A known name is written
pub async fn accepts_the_names_it_knows(store: impl Store, _: TestClock) {
    let artifact = Artifact {
        title: "July".into(),
        body: Body::Markdown("We spent 20.".into()),
        cites: vec![],
        from_file: None,
        trashed: false,
    };
    let review = Review { act: Act::Approve, at: None, by: "Mai".into(), seal: None };
    let decision = Review::decision_key(&key("reports/july"));
    let task = serde_json::json!({"_task": {"title": "Write it"}});
    let lock = serde_json::json!({"_lock": {"until": "2026-03-02T12:00:00Z"}});
    let edge = Edge {
        ledger: "https://facts.example.com".into(),
        workspace: "acme".into(),
        scope: key("reports"),
        commit: CommitId(7),
        recorded_at: time("2026-03-02T12:00:00.250Z"),
        left: 0,
    };
    for (key, value) in [
        (key("reports/july"), artifact.to_value()),
        (decision, review.to_value()),
        (key("sys/tasks/2026-03-02/write"), task),
        (key("sys/locks/reports/july"), lock),
        (Edge::key(), edge.to_value()),
    ] {
        let fact = Fact::new(value, Kind::Derived, Status::Proposed);
        let expected = vec![Expected { key: key.clone(), version: None }];
        let writes = vec![Write::new(key.clone(), fact.clone())];
        store.commit(writes, expected, Author::default()).await.unwrap();
        assert_eq!(store.get_many(&[key], At::Latest).await.unwrap().remove(0).unwrap().fact, fact);
    }
}

/// Scenario: store: Data only looks reserved
pub async fn leaves_data_that_only_looks_reserved(store: impl Store, _: TestClock) {
    let json = |text: &str| serde_json::from_str::<serde_json::Value>(text).unwrap();
    for (name, data) in [
        ("two", json(r#"{"_later": 1, "_other": 2}"#)),
        ("deeper", json(r#"{"in": {"_later": 1}}"#)),
        ("list", json(r#"[{"_later": 1}]"#)),
        ("text", json(r#""_later""#)),
        ("plain", json(r#"{"artifact": 1}"#)),
        ("system/a", json("1")),
        ("team/sys/a", json("1")),
    ] {
        let mut ordinary = write(name, 1);
        ordinary.fact.value = data.clone();
        store.commit(vec![ordinary], vec![saw(name, None)], Author::default()).await.unwrap();
        assert_eq!(value(&store, name, At::Latest).await, Some(data));
    }
}

/// Scenario: store: The same fact is written again
pub async fn adds_no_version_for_the_same_fact(store: impl Store, clock: TestClock) {
    clock.set("2026-03-02T12:00:00Z");
    let first = put(&store, "spend", 1, None).await;
    clock.set("2026-03-02T13:00:00Z");
    let again =
        store.commit(vec![write("spend", 1)], vec![saw("spend", Some(1))], Author::default()).await.unwrap();
    assert_eq!((again.commit, again.versions), (first, vec![Version(1)]));
    assert_eq!(again.recorded_at, time("2026-03-02T12:00:00Z"));
    assert_eq!(store.history(&[key("spend")], At::Latest).await.unwrap()[0].len(), 1);
    let late = store.commit(vec![write("spend", 1)], vec![saw("spend", None)], Author::default()).await;
    assert!(matches!(late, Err(StoreError::Conflict { .. })), "a repeated fact must still name what it saw");
}

/// Scenario: store: Only one fact in a commit has changed
pub async fn adds_versions_only_for_changed_facts(store: impl Store, _: TestClock) {
    let empty = store.commit(Vec::new(), Vec::new(), Author::default()).await.unwrap();
    assert_eq!((empty.commit, empty.versions), (CommitId(0), Vec::new()));
    store
        .commit(
            vec![write("spend", 1), write("pace", 1)],
            vec![saw("spend", None), saw("pace", None)],
            Author::default(),
        )
        .await
        .unwrap();
    let batch = vec![write("spend", 1), write("pace", 2)];
    let done = store
        .commit(batch, vec![saw("spend", Some(1)), saw("pace", Some(1))], Author::default())
        .await
        .unwrap();
    assert_eq!(done.versions, [Version(1), Version(2)]);
}

fn agent(name: &str) -> Author {
    Author { agent: Some(name.into()), ..Author::default() }
}

async fn put_by(
    store: &impl Store,
    value: i64,
    seen: Option<u64>,
    by: &Author,
) -> Result<CommitId, StoreError> {
    let done = store.commit(vec![write("spend", value)], vec![saw("spend", seen)], by.clone()).await?;
    Ok(done.commit)
}

/// Scenario: store: Two agents write one fact
pub async fn every_version_shows_its_author(store: impl Store, _: TestClock) {
    let person = Some("Đặng Thu Hà: \"lead\" #1".to_owned());
    let first =
        Author { model: Some("small-2".into()), session: Some("s/1".into()), person, ..agent("importer") };
    let commit = put_by(&store, 1, None, &first).await.unwrap();
    put_by(&store, 2, Some(1), &agent("checker")).await.unwrap();

    let keys = [key("spend")];
    let versions = store.history(&keys, At::Latest).await.unwrap().remove(0);
    let authors: Vec<_> = versions.into_iter().map(|record| record.by).collect();
    assert_eq!(authors, [first.clone(), agent("checker")]);
    let earlier = store.get_many(&keys, At::Commit(commit)).await.unwrap().remove(0).unwrap();
    assert_eq!(earlier.by, first);
}

/// Scenario: store: Another writer repeats the same fact
pub async fn repeating_a_fact_keeps_its_author(store: impl Store, _: TestClock) {
    let commit = put_by(&store, 1, None, &agent("importer")).await.unwrap();
    assert_eq!(put_by(&store, 1, Some(1), &agent("checker")).await, Ok(commit));
    let now = store.get_many(&[key("spend")], At::Latest).await.unwrap().remove(0).unwrap();
    assert_eq!((now.version, now.by), (Version(1), agent("importer")));
}

/// Scenario: store: A name could be mistaken for something else
pub async fn refuses_a_name_that_misleads(store: impl Store, _: TestClock) {
    let long = "a".repeat(MAX_NAME + 1);
    for name in ["", " ", "a ", "\ta", "a\nFactkeep-Person: b", "a\u{1f}b", "a\u{85}b", &long] {
        assert_eq!(
            put_by(&store, 1, None, &agent(name)).await,
            Err(StoreError::WrongName("agent".into())),
            "{name:?}"
        );
    }
    assert_eq!(value(&store, "spend", At::Latest).await, None);
    put_by(&store, 1, None, &agent(&long[1..])).await.unwrap();
}

/// Scenario: store: Someone asks what changed
pub async fn says_what_changed_after_a_commit(store: impl Store, _: TestClock) {
    let nothing = store.changed(CommitId(0), 10).await.unwrap();
    assert_eq!((nothing.records, nothing.upto), (Vec::new(), CommitId(0)));
    let first = put(&store, "spend", 1, None).await;
    put(&store, "pace", 1, None).await;
    let last = put(&store, "spend", 2, Some(1)).await;

    let changed = store.changed(first, 10).await.unwrap();
    let newest = store.get_many(&[key("pace"), key("spend")], At::Latest).await.unwrap();
    assert_eq!(changed.records, newest.into_iter().flatten().collect::<Vec<_>>());
    assert_eq!((changed.upto, changed.last), (last, last));
    let all = store.changed(CommitId(0), 10).await.unwrap();
    assert_eq!(all, changed, "a fact that changed twice comes once, with its newest version");
    let again = store.changed(changed.upto, 10).await.unwrap();
    assert_eq!((again.records, again.upto), (Vec::new(), last));
}

/// Scenario: store: Someone asks in parts
pub async fn says_what_changed_in_parts(store: impl Store, _: TestClock) {
    for commit in 0..5 {
        let names: Vec<String> = (0..3).map(|fact| format!("team/{commit}/{fact}")).collect();
        let writes = names.iter().map(|name| write(name, commit)).collect();
        let expected = names.iter().map(|name| saw(name, None)).collect();
        store.commit(writes, expected, Author::default()).await.unwrap();
    }
    let mut after = CommitId(0);
    let mut keys = Vec::new();
    let last = store.changed(after, 100).await.unwrap().upto;
    loop {
        let part = store.changed(after, 4).await.unwrap();
        assert_eq!(part.last, last, "each part says how far the store is");
        if part.upto == after {
            break;
        }
        assert!(part.records.len() == 6 || keys.len() == 12, "a commit was cut: {part:?}");
        assert_eq!(part.records.last().map(|record| record.commit), Some(part.upto));
        after = part.upto;
        keys.extend(part.records.into_iter().map(|record| record.key));
    }
    let mut each = keys.clone();
    each.sort();
    each.dedup();
    assert_eq!((keys.len(), each.len()), (15, 15));
}
