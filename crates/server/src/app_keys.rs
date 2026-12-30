//! What a person can do in the app with keys, from the one list that the app has. An agent in a browser presses the key, and
//! any other one uses the address that does the same. The list gives no right: the server decides as for each request.

use serde::{Deserialize, Serialize};

use crate::api::table::ROUTES;

const COMMANDS: &str = include_str!("../../../web/app/commands.json");

/// A command of the app.
#[derive(Serialize)]
pub struct AppCommand {
    id: String,
    name: String,
    /// Such as `y`, `mod+k` or `g t`, which is one key after the other. `mod` is Command on a Mac and Control elsewhere.
    keys: Vec<String>,
    /// Where it works: `everywhere`, or one of the places in this list.
    places: Vec<String>,
    /// The least role that may do it.
    from: String,
    /// It decides, gives work or rights, or takes something back.
    careful: bool,
    /// The address of this server that does the same without a browser.
    #[serde(skip_serializing_if = "Option::is_none")]
    call: Option<String>,
}

/// A command as the app writes it down. What only the app needs is left out.
#[derive(Deserialize)]
struct Written {
    id: String,
    name: String,
    #[serde(default)]
    keys: Vec<String>,
    r#where: String,
    #[serde(default)]
    from: Option<String>,
    #[serde(default)]
    careful: bool,
    #[serde(default)]
    call: Option<String>,
}

/// All commands of the app, in the order in which the app shows them.
///
/// # Errors
///
/// If the list of the app cannot be read. A test reads it, so no program goes out with such a list.
pub fn all() -> Result<Vec<AppCommand>, serde_json::Error> {
    let written: Vec<Written> = serde_json::from_str(COMMANDS)?;
    let read = |one: Written| {
        let route = one.call.and_then(|call| ROUTES.iter().find(|route| route.name == call));
        AppCommand {
            id: one.id,
            name: one.name,
            keys: one.keys,
            places: one.r#where.split(' ').map(str::to_owned).collect(),
            from: one.from.unwrap_or_else(|| "read".into()),
            careful: one.careful,
            call: route.map(|route| format!("{} {}", route.method, route.path)),
        }
    };
    Ok(written.into_iter().map(read).collect())
}

/// The same as a text.
///
/// # Errors
///
/// As [`all`].
pub fn text() -> Result<String, serde_json::Error> {
    let mut text = String::from(
        "# Keys of the app\n\n\
         `mod` is Command on a Mac and Control elsewhere. `g t` is one key after the other, and `*` any letter. While a cursor is in a text, only \
         `Escape` and the keys with `mod` work. The role is the least one that may do it: this list gives no right. What has \
         an address needs no browser: send it with your key, or use the tool or the command that does the same.\n\n\
         | Command | Keys | Where | Role | The same without a browser |\n| --- | --- | --- | --- | --- |\n",
    );
    for one in all()? {
        let keys: Vec<String> = one
            .keys
            .iter()
            .map(
                |key| {
                    if key == " " { "`Space`".to_owned() } else { format!("`{}`", key.replace('|', "\\|")) }
                },
            )
            .collect();
        text += &format!(
            "| {} | {} | {} | {} | {} |\n",
            one.name,
            keys.join(", "),
            one.places.join(", "),
            one.from,
            one.call.map(|call| format!("`{call}`")).unwrap_or_default(),
        );
    }
    Ok(text)
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a failure should stop the test")]
mod tests {
    use super::*;

    /// Scenario: keyboard: An agent in a browser
    #[test]
    fn the_list_says_the_role_and_the_address_of_each_command() {
        let all = all().unwrap();
        let hand = all.iter().find(|one| one.id == "hand").unwrap();
        assert_eq!((hand.from.as_str(), hand.careful), ("work", true));
        assert_eq!(hand.call.as_deref(), Some("POST /v1/do/task.assign"));
        assert!(all.iter().any(|one| one.from == "read" && one.call.is_none()));
        let text = text().unwrap();
        assert!(
            text.contains("| Hand work to the team | `h` | everywhere | work | `POST /v1/do/task.assign` |"),
            "{text}"
        );
        assert!(text.contains("`Space`") && !text.contains("` `"), "{text}");
        assert_eq!(text.lines().filter(|line| line.starts_with("| ")).count(), all.len() + 2);
    }
}
