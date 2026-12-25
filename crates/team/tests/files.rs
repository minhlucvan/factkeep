//! The folder of files by hash, tried as a careless disk and a hostile sender would.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use factkeep_team::files::{Files, FilesError, Hash};

const LIMIT: u64 = 1_000_000;

fn read(files: &Files, hash: &Hash) -> Option<Vec<u8>> {
    let (mut file, size) = files.get(hash).unwrap()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).unwrap();
    assert_eq!(bytes.len() as u64, size);
    Some(bytes)
}

/// Every file below a folder.
fn all(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path());
    entries.flat_map(|path| if path.is_dir() { all(&path) } else { vec![path] }).collect()
}

/// Gives some bytes and then fails, like a lost connection.
struct Broken<'a>(&'a [u8]);

impl Read for Broken<'_> {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        match self.0.read(into)? {
            0 => Err(io::Error::other("the connection is gone")),
            count => Ok(count),
        }
    }
}

#[test]
fn bytes_come_back_under_their_hash() {
    let folder = tempfile::tempdir().unwrap();
    let files = Files::open(&folder.path().join("files")).unwrap();
    let kept = files.put(&mut &b"abc"[..], None, LIMIT).unwrap();
    // The known answer of FIPS 180-2.
    let known = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    assert_eq!((kept.sha256.to_string().as_str(), kept.size), (known, 3));
    assert!(files.has(&kept.sha256));
    assert_eq!(read(&files, &kept.sha256).unwrap(), b"abc");
    let empty = files.put(&mut io::empty(), None, LIMIT).unwrap();
    assert_eq!(read(&files, &empty.sha256).unwrap(), b"");
    assert!(!files.has(&Hash::of(b"never stored")));
    assert!(read(&files, &Hash::of(b"never stored")).is_none());
}

/// Scenario: agent-workspace: The same file comes twice
#[test]
fn many_writers_of_one_file_all_succeed() {
    let folder = tempfile::tempdir().unwrap();
    let bytes = vec![7; 300_000];
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                let files = Files::open(folder.path()).unwrap();
                files.put(&mut bytes.as_slice(), Some(&Hash::of(&bytes)), LIMIT).unwrap();
                assert_eq!(read(&files, &Hash::of(&bytes)).unwrap(), bytes);
            });
        }
    });
    assert_eq!(all(folder.path()).len(), 1, "{:?}", all(folder.path()));
}

/// Scenario: agent-workspace: Wrong bytes
#[test]
fn bytes_that_do_not_fit_leave_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let files = Files::open(folder.path()).unwrap();
    let good = files.put(&mut &b"good"[..], None, LIMIT).unwrap().sha256;

    let wrong = files.put(&mut &b"bad"[..], Some(&good), LIMIT).unwrap_err();
    assert!(matches!(wrong, FilesError::WrongBytes { .. }), "{wrong}");
    let stopped = files.put(&mut Broken(b"goo"), Some(&good), LIMIT).unwrap_err();
    assert!(matches!(stopped, FilesError::Reading(_)), "{stopped}");
    let large = files.put(&mut &b"12345"[..], None, 4).unwrap_err();
    assert!(matches!(large, FilesError::TooLarge { limit: 4 }), "{large}");
    files.put(&mut &b"1234"[..], None, 4).unwrap();

    assert_eq!(read(&files, &good).unwrap(), b"good");
    assert_eq!(all(folder.path()).len(), 2, "{:?}", all(folder.path()));
}

/// A crash of the computer can leave a file that is too short. The next one who has the bytes repairs it.
#[test]
fn a_short_file_is_not_trusted() {
    let folder = tempfile::tempdir().unwrap();
    let files = Files::open(folder.path()).unwrap();
    let hash = files.put(&mut &b"whole"[..], None, LIMIT).unwrap().sha256;
    let path = all(folder.path()).pop().unwrap();
    fs::remove_file(&path).unwrap();
    fs::write(&path, b"who").unwrap();
    files.put(&mut &b"whole"[..], Some(&hash), LIMIT).unwrap();
    assert_eq!(read(&files, &hash).unwrap(), b"whole");
}

#[test]
fn only_a_hash_names_a_file() {
    let good = Hash::of(b"a").to_string();
    assert_eq!(good.parse::<Hash>().unwrap(), Hash::of(b"a"));
    let dots = format!("../{}", &good[3..]);
    for bad in ["", "../../etc/passwd", &good[1..], &good.to_uppercase(), &format!("{good}0"), &dots] {
        assert!(bad.parse::<Hash>().is_err(), "{bad:?} was accepted");
        assert!(serde_json::from_value::<Hash>(serde_json::json!(bad)).is_err());
    }
}

#[cfg(unix)]
#[test]
fn a_folder_that_cannot_be_written_is_an_error() {
    use std::os::unix::fs::PermissionsExt;
    let folder = tempfile::tempdir().unwrap();
    let files = Files::open(folder.path()).unwrap();
    for entry in fs::read_dir(folder.path()).unwrap() {
        fs::set_permissions(entry.unwrap().path(), fs::Permissions::from_mode(0o500)).unwrap();
    }
    fs::set_permissions(folder.path(), fs::Permissions::from_mode(0o500)).unwrap();
    let failed = files.put(&mut &b"a"[..], None, LIMIT);
    fs::set_permissions(folder.path(), fs::Permissions::from_mode(0o700)).unwrap();
    for entry in fs::read_dir(folder.path()).unwrap() {
        fs::set_permissions(entry.unwrap().path(), fs::Permissions::from_mode(0o700)).unwrap();
    }
    assert!(matches!(failed, Err(FilesError::Writing(_))), "{failed:?}");
}

#[test]
fn only_old_halves_are_cleared_away() {
    let folder = tempfile::tempdir().unwrap();
    Files::open(folder.path()).unwrap();
    let coming = folder.path().join("coming");
    let (old, new) = (coming.join("old"), coming.join("new"));
    fs::write(&new, "ha").unwrap();
    let file = fs::File::create(&old).unwrap();
    file.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(100_000)).unwrap();
    Files::open(folder.path()).unwrap();
    assert!(new.exists() && !old.exists());
}

#[test]
fn an_artifact_names_only_files_that_are_here() {
    let folder = tempfile::tempdir().unwrap();
    let files = Files::open(folder.path()).unwrap();
    let kept = files.put(&mut &b"a"[..], None, LIMIT).unwrap();
    let artifact = |sha256: Hash| serde_json::json!({"_artifact": {"title": "Site", "body": {"folder": {"a.bin": {"sha256": sha256, "size": 1}}}}});
    assert_eq!(files.check(&artifact(kept.sha256)), Ok(()));
    let absent = Hash::of(b"b");
    assert!(files.check(&artifact(absent)).unwrap_err().contains(&absent.to_string()));
    assert_eq!(files.check(&serde_json::json!({"sha256": absent})), Ok(()));
}
