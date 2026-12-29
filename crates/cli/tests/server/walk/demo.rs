//! The demo space, made by its script with this program. The script reads the space again and names what is not tidy.

use std::net::TcpListener;
use std::process::Command;

#[test]
#[ignore = "it needs Node"]
fn the_demo_is_one_tidy_company() {
    let temp = tempfile::tempdir().unwrap();
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port().to_string();
    let made = Command::new("node")
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/../example/demo/make.mjs"))
        .arg(env!("CARGO_BIN_EXE_factkeep"))
        .arg(temp.path().join("demo"))
        .arg(port)
        .output()
        .unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
}
