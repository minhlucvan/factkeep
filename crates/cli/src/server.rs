//! The commands of a server.

use factkeep_app::Error;
use factkeep_contract::{Clock, Timestamp};
use factkeep_server::{Folder, KeyLine, Options, run as serve};
use serde_json::{Value, json};

use crate::Said;
use crate::args::{KeyCommand, ServerCommand, WorkspaceCommand};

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
        ServerCommand::Run { folder, listen, behind_tls_proxy, max_file } => {
            let options = Options { listen, behind_tls_proxy, most_file: max_file * 1024 * 1024 };
            serve(Folder::open(&folder, clock)?, options)?;
            Said::new(String::new(), Value::Null)
        }
        ServerCommand::Backup { folder, to } => {
            Folder::open(&folder, clock)?.backup(&to)?;
            Said::new(format!("Copied to {}\n", to.display()), json!({"made": to}))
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
            let (line, secret) = Folder::open(&dir.dir, clock)?.add_key(&workspace, &name, role, days)?;
            // Only the key goes to standard output, so that a script can take it from there.
            eprintln!("Keep this key now: nobody can see it again. Its id is {}", line.id);
            let text = format!("{secret}\n");
            let mut json = json!(line);
            json["secret"] = secret.into();
            Said::new(text, json)
        }
        ServerCommand::Key { command: KeyCommand::List { dir } } => {
            let now = clock();
            let keys = Folder::open(&dir.dir, clock)?.keys().list()?;
            let text = if keys.is_empty() {
                "There are no keys: make one with `factkeep server key add`\n".into()
            } else {
                keys.iter().map(|line| shown(line, now)).collect()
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

fn shown(line: &KeyLine, now: Timestamp) -> String {
    let KeyLine { id, workspace, name, role, ends_at, ended_at, .. } = line;
    let role = json!(role);
    let role = role.as_str().unwrap_or_default();
    let end = match (ended_at, ends_at) {
        (Some(ended), _) => format!("ended {ended}"),
        (None, Some(end)) if *end <= now => format!("ended {end}"),
        (None, Some(end)) => format!("until {end}"),
        (None, None) => "until you end it".into(),
    };
    format!("{id}  {workspace}  {name}  {role}  {end}\n")
}
