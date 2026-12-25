//! Keeps the key to a server.

use std::io::{BufRead, IsTerminal};

use factkeep_app::{Error, visible};
use factkeep_contract::Author;
use factkeep_store_remote::Client;
use serde_json::{Value, json};

use crate::problem::Problem;
use crate::settings::Logins;
use crate::{Said, locate};

const WHERE: &str = "give the key on standard input, or in FACTKEEP_KEY";

/// Asks the server who this key is, and keeps the key if it is good.
pub fn login(address: &str, on_the_line: bool, author: &Author) -> Result<Said, Problem> {
    if on_the_line || address.starts_with("fk_") {
        return Err(Problem::new(
            "usage",
            format!(
                "a key on the command line can be read by every program here and stays in the history of the shell: \
                 {WHERE}. If it was a real key, ask for a new one. Example: factkeep login https://facts.example.com"
            ),
        ));
    }
    let key = match std::env::var("FACTKEEP_KEY") {
        Ok(key) if !key.trim().is_empty() => key,
        _ => {
            if std::io::stdin().is_terminal() {
                eprintln!("Paste your key and press Enter. It is shown as you type:");
            }
            let mut line = String::new();
            std::io::stdin()
                .lock()
                .read_line(&mut line)
                .map_err(|error| Error::Invalid(format!("standard input cannot be read: {error}")))?;
            line
        }
    };
    let key = key.trim();
    if key.is_empty() {
        return Err(Error::Invalid(format!("there is no key: {WHERE}")).into());
    }
    let client = Client::new(address, key, &locate::instance(author)?, author.model.as_deref())
        .map_err(Error::Address)?;
    let me: Value = client.get("/v1/me")?;
    let mut logins = Logins::read()?;
    logins.keys.insert(client.address().to_owned(), key.to_owned());
    logins.last = Some(client.address().to_owned());
    let file = logins.save()?;
    let word = |name: &str| visible(me[name].as_str().unwrap_or("?"));
    let text = format!(
        "Logged in to {} as {}, who may {}, in the workspace {}\nYour key is in {}\nNext:\n  factkeep inbox\n",
        client.address(),
        word("name"),
        word("role"),
        word("workspace"),
        file.display()
    );
    let mut json = json!({"address": client.address(), "file": file});
    for name in ["name", "role", "workspace", "ends_at"] {
        json[name] = me[name].clone();
    }
    Ok(Said::new(text, json))
}
