//! The project file and its dates.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::fs;

use factkeep_app::{Address, PROJECT_FILE, Project, first_moment, moment};

#[test]
fn the_nearest_project_file_is_used() {
    let folder = tempfile::tempdir().unwrap();
    let below = folder.path().join("a/b");
    fs::create_dir_all(&below).unwrap();
    fs::write(folder.path().join(PROJECT_FILE), "store = \"vault://./notes\"\nutc_offset = \"-03:30\"\n")
        .unwrap();
    let project = Project::find(&below).unwrap().unwrap();
    assert_eq!((project.folder.as_path(), project.utc_offset), (folder.path(), -210));
    let address = Address::parse(&project.store, &project.folder).unwrap();
    assert_eq!(address, Address::Vault(folder.path().join("./notes")));

    fs::write(folder.path().join("a").join(PROJECT_FILE), "store = \"memory://\"\n").unwrap();
    assert_eq!(Project::find(&below).unwrap().unwrap().store, "memory://");
}

#[test]
fn an_offset_is_exact() {
    let folder = tempfile::tempdir().unwrap();
    for (text, minutes) in [
        ("+07:00", Some(420)),
        ("Z", Some(0)),
        ("-00:30", Some(-30)),
        ("+0700", None),
        ("07:00", None),
        ("+7:00", None),
        ("+24:00", None),
        ("+01:60", None),
        ("+é1:00", None),
    ] {
        fs::write(
            folder.path().join(PROJECT_FILE),
            format!("store = \"memory://\"\nutc_offset = \"{text}\"\n"),
        )
        .unwrap();
        let read = Project::find(folder.path()).ok().map(|project| project.unwrap().utc_offset);
        assert_eq!(read, minutes, "{text}");
    }
}

#[test]
fn days_end_and_begin_in_their_offset() {
    assert_eq!(moment("2026-12-25", 420).unwrap().to_string(), "2026-12-25T16:59:59.999Z");
    assert_eq!(first_moment("2026-12-25", 420).unwrap().to_string(), "2026-12-24T17:00:00Z");
    for read in [moment, first_moment] {
        assert_eq!(read("2026-12-25T09:30:00Z", 420).unwrap().to_string(), "2026-12-25T09:30:00Z");
        for wrong in ["", "tomorrow", "2026-02-30", "2026-12-25T09:30:00", "0000-01-01x"] {
            assert!(read(wrong, 0).is_err(), "{wrong:?} was accepted");
        }
    }
}
