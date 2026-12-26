//! Writes the invented company into a folder: `cargo run -p factkeep-example -- FOLDER`.

use std::process::ExitCode;

fn main() -> ExitCode {
    let Some(folder) = std::env::args_os().nth(1) else {
        eprintln!("name a new folder: cargo run -p factkeep-example -- FOLDER");
        return ExitCode::from(2);
    };
    match factkeep_example::write(folder.as_ref()) {
        Ok(()) => {
            println!("made Larkmoor Seeds, with {} files", factkeep_example::files().len());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}
