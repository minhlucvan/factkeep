//! Gives the program on Windows the same room on its main thread that Unix gives it.
//!
//! Windows starts the main thread with a stack of 1 MiB, where Unix gives 8 MiB. A debug build of
//! the command, with the parser and every branch of `run`, needs more than 1 MiB, and a release
//! build should not depend on that margin either. Without this room every command of a debug
//! `factkeep.exe` ends with "thread 'main' has overflowed its stack".

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    // 8 MiB, as Unix gives the main thread.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bin=factkeep=/STACK:8388608");
    } else {
        println!("cargo:rustc-link-arg-bin=factkeep=-Wl,--stack,8388608");
    }
}
