//! The commands of a server.

use factkeep_app::Error;
use factkeep_contract::{Clock, Timestamp};
use factkeep_server::{Folder, KeyLine, Options, run as run_server};
use serde_json::{Value, json};

use crate::Said;
use crate::args::{KeyCommand, Serve, ServerCommand, WorkspaceCommand};

pub fn run(command: ServerCommand, clock: Clock) -> Result<Said, Error> {
    Ok(match command {
        ServerCommand::Init { folder } => {
            Folder::init(&folder, clock)?;
            let place = folder.display();
            let text = format!(
                "Made the folder of a server: {place}\nNext:\n  factkeep server workspace add NAME --dir {place}\n"
            );
            Said::new(text, json!({"made": folder}))
        }
        ServerCommand::New(serve) => {
            let folder = Folder::without_space(&serve.folder, clock)?;
            run_it(folder, &serve, true)?
        }
        ServerCommand::Run(serve) => {
            let folder = Folder::open(&serve.folder, clock)?;
            run_it(folder, &serve, false)?
        }
        ServerCommand::Backup { folder, to } => {
            Folder::open(&folder, clock)?.backup(&to)?;
            Said::new(format!("Copied to {}\n", to.display()), json!({"made": to}))
        }
        ServerCommand::Window { folder } => {
            let code = Folder::open(&folder, clock)?.window()?;
            Said::new(format!("{code}\n"), json!({"code": code}))
        }
        ServerCommand::Workspace { command: WorkspaceCommand::Add { name, dir } } => {
            Folder::open(&dir.dir, clock)?.add_workspace(&name)?;
            let place = dir.dir.display();
            let text = format!(
                "Made the workspace {name}\nNext:\n  factkeep server key add --workspace {name} --name people/YOU \
                 --role manage --dir {place}\n"
            );
            Said::new(text, json!({"workspace": name}))
        }
        ServerCommand::Key { command: KeyCommand::Add { workspace, name, role, days, dir } } => {
            let folder = Folder::open(&dir.dir, clock)?;
            let earlier = folder.had_one(&workspace, &name)?;
            let (line, secret) = folder.add_key(&workspace, &name, role, days)?;
            // Only the key goes to standard output, so that a script can take it from there.
            eprintln!("Keep this key now: nobody can see it again. Its id is {}", line.id);
            let text = format!("{secret}\n");
            if let Some(earlier) = &earlier {
                eprintln!("{earlier}");
            }
            let mut json = json!(line);
            json["secret"] = secret.into();
            if let Some(earlier) = earlier {
                json["earlier"] = earlier.into();
            }
            Said::new(text, json)
        }
        ServerCommand::Key { command: KeyCommand::List { dir } } => {
            let now = clock();
            let folder = Folder::open(&dir.dir, clock)?;
            let keys = folder.keys().list()?;
            let text = if keys.is_empty() {
                "There are no keys: make one with `factkeep server key add`\n".into()
            } else {
                let line = |line: &KeyLine| Ok(shown(line, &folder.keys().title(&line.workspace)?, now));
                keys.iter().map(line).collect::<Result<_, Error>>()?
            };
            Said::new(text, json!({"keys": keys}))
        }
        ServerCommand::Key { command: KeyCommand::End { id, workspace, name, dir } } => {
            let folder = Folder::open(&dir.dir, clock)?;
            let ended = match (id, workspace, name) {
                (Some(id), ..) => vec![folder.keys().end(&id)?],
                (None, Some(workspace), Some(name)) => folder.keys().end_all(&workspace, &name)?,
                _ => return Err(Error::Invalid("give the id of a key, or --workspace and --name".into())),
            };
            let said = |line: &KeyLine| {
                format!("Ended the key {} of {} in {}\n", line.id, line.name, line.workspace)
            };
            Said::new(ended.iter().map(said).collect(), json!({"ended": ended}))
        }
    })
}

fn run_it(folder: Folder, serve: &Serve, begin: bool) -> Result<Said, Error> {
    let Serve { listen, behind_tls_proxy, max_file, no_scripts, no_scripts_in, .. } = serve;
    run_server(
        folder,
        Options {
            listen: *listen,
            behind_tls_proxy: *behind_tls_proxy,
            most_file: *max_file * 1024 * 1024,
            begin,
            no_scripts: *no_scripts,
            no_scripts_in: no_scripts_in.clone(),
        },
    )?;
    Ok(Said::new(String::new(), Value::Null))
}

fn shown(line: &KeyLine, title: &str, now: Timestamp) -> String {
    let KeyLine { id, workspace, name, role, ends_at, ended_at, .. } = line;
    let role = json!(role);
    let role = role.as_str().unwrap_or_default();
    let end = match (ended_at, ends_at) {
        (Some(ended), _) => format!("ended {ended}"),
        (None, Some(end)) if *end <= now => format!("ended {end}"),
        (None, Some(end)) => format!("until {end}"),
        (None, None) => "until you end it".into(),
    };
    // A workspace that was made by hand has only one name.
    let title = if title == workspace { String::new() } else { format!(" ({title})") };
    format!("{id}  {workspace}{title}  {name}  {role}  {end}\n")
}
