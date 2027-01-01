//! The `factkeep` command.

mod allow;
mod args;
mod edge;
mod folder;
mod hook;
mod launch;
mod locate;
mod login;
mod page;
mod problem;
mod review;
mod run;
mod runner;
mod server;
mod settings;
mod setup;
mod show;
mod space;
mod start;
mod team;
#[cfg(test)]
mod tests;
mod window;

use std::ffi::OsString;
use std::io::{ErrorKind, Write};
use std::process::ExitCode;

use clap::Parser;
use factkeep_review::App;
use serde_json::json;

use crate::args::Cli;
use crate::problem::Problem;

/// What a command has to say.
#[derive(Debug)]
struct Said {
    /// For people.
    text: String,
    /// For programs.
    json: serde_json::Value,
    /// `check` found something.
    found_problems: bool,
}

impl Said {
    fn new(text: String, json: serde_json::Value) -> Self {
        Self { text, json, found_problems: false }
    }
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().collect();
    // A wrong argument stops the parser before it can say whether JSON was asked for.
    let mut json = args.iter().any(|arg| arg == "--json");
    let result = match Cli::try_parse_from(args) {
        Ok(cli) => {
            json = cli.json;
            run::run(cli)
        }
        Err(help) if !help.use_stderr() => {
            let text = help.render().to_string();
            let data = match help.kind() {
                clap::error::ErrorKind::DisplayVersion => json!({"version": env!("CARGO_PKG_VERSION")}),
                _ => json!({"help": text}),
            };
            return print(&if json { show::json(&data) } else { text }, ExitCode::SUCCESS);
        }
        Err(wrong) if json => {
            let message = wrong.render().to_string();
            let message = message.trim().trim_start_matches("error: ").to_owned();
            Err(Problem::new("usage", message))
        }
        Err(wrong) => {
            // Nobody is left to tell if standard error is closed.
            let _ = wrong.print();
            return ExitCode::from(2);
        }
    };
    match result {
        Ok((said, app)) => {
            let text = if json && !said.json.is_null() { show::json(&said.json) } else { said.text };
            let code = print(&text, ExitCode::from(u8::from(said.found_problems)));
            // The review app goes on after its link was shown.
            app.into_iter().for_each(App::wait);
            code
        }
        Err(report) => {
            let text = if json { show::json(&json!(report)) } else { show::failure(&report) };
            let _ = std::io::stderr().lock().write_all(text.as_bytes());
            ExitCode::from(2)
        }
    }
}

/// Prints everything at once. A reader that has seen enough and closed the pipe is no failure.
fn print(text: &str, code: ExitCode) -> ExitCode {
    let mut out = std::io::stdout().lock();
    match out.write_all(text.as_bytes()).and_then(|()| out.flush()) {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => {
            let _ = writeln!(std::io::stderr(), "error: the output cannot be written: {error}");
            ExitCode::from(2)
        }
        _ => code,
    }
}
