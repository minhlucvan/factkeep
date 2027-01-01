//! What Factkeep knows about a few model providers and services, and the rules for names, hosts and addresses.

use crate::access::shapes::{RecipeView, RecipesView};

/// One known provider or service, written down once.
pub(crate) struct Recipe {
    pub key: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    pub is_model: bool,
    pub env: Option<&'static str>,
    pub hosts: &'static [&'static str],
    pub protocol: Option<&'static str>,
    pub base_url: Option<&'static str>,
    pub models: &'static [&'static str],
    pub get_at: Option<&'static str>,
}

const PROVIDERS: &[Recipe] = &[
    Recipe {
        key: "deepseek",
        name: "DeepSeek",
        about: "DeepSeek's models, through its Anthropic-compatible address",
        is_model: true,
        env: None,
        hosts: &[],
        protocol: Some("anthropic"),
        base_url: Some("https://api.deepseek.com/anthropic"),
        models: &["deepseek-flash", "deepseek-v4-pro"],
        get_at: Some("https://platform.deepseek.com/api_keys"),
    },
    Recipe {
        key: "anthropic",
        name: "Anthropic",
        about: "Claude models, through the Anthropic Messages door",
        is_model: true,
        env: None,
        hosts: &[],
        protocol: Some("anthropic"),
        base_url: Some("https://api.anthropic.com"),
        models: &["claude-sonnet"],
        get_at: Some("https://console.anthropic.com/settings/keys"),
    },
    Recipe {
        key: "openai",
        name: "OpenAI",
        about: "OpenAI's models, through the OpenAI door",
        is_model: true,
        env: None,
        hosts: &[],
        protocol: Some("openai"),
        base_url: Some("https://api.openai.com/v1"),
        models: &["gpt-5"],
        get_at: Some("https://platform.openai.com/api-keys"),
    },
    Recipe {
        key: "openrouter",
        name: "OpenRouter",
        about: "Many models behind one OpenAI-compatible address",
        is_model: true,
        env: None,
        hosts: &[],
        protocol: Some("openai"),
        base_url: Some("https://openrouter.ai/api/v1"),
        models: &[],
        get_at: Some("https://openrouter.ai/keys"),
    },
];

const SERVICES: &[Recipe] = &[
    Recipe {
        key: "github",
        name: "GitHub",
        about: "A token for the repositories this profile may use",
        is_model: false,
        env: Some("GITHUB_TOKEN"),
        hosts: &["api.github.com"],
        protocol: None,
        base_url: None,
        models: &[],
        get_at: Some("https://github.com/settings/tokens"),
    },
    Recipe {
        key: "stripe",
        name: "Stripe",
        about: "A secret key for the payments this profile may use",
        is_model: false,
        env: Some("STRIPE_SECRET_KEY"),
        hosts: &["api.stripe.com"],
        protocol: None,
        base_url: None,
        models: &[],
        get_at: Some("https://dashboard.stripe.com/apikeys"),
    },
    Recipe {
        key: "slack",
        name: "Slack",
        about: "A bot token for the Slack workspace this profile may use",
        is_model: false,
        env: Some("SLACK_BOT_TOKEN"),
        hosts: &["slack.com"],
        protocol: None,
        base_url: None,
        models: &[],
        get_at: Some("https://api.slack.com/apps"),
    },
    Recipe {
        key: "notion",
        name: "Notion",
        about: "An integration token for the pages this profile may use",
        is_model: false,
        env: Some("NOTION_API_KEY"),
        hosts: &["api.notion.com"],
        protocol: None,
        base_url: None,
        models: &[],
        get_at: Some("https://www.notion.so/my-integrations"),
    },
    Recipe {
        key: "postgres",
        name: "Postgres",
        about: "A connection address for a Postgres database",
        is_model: false,
        env: Some("DATABASE_URL"),
        hosts: &[],
        protocol: None,
        base_url: None,
        models: &[],
        get_at: None,
    },
];

/// A model provider recipe by its key.
pub(crate) fn provider(key: &str) -> Option<&'static Recipe> {
    PROVIDERS.iter().find(|recipe| recipe.key == key)
}

/// A known service recipe by its key.
pub(crate) fn service(key: &str) -> Option<&'static Recipe> {
    SERVICES.iter().find(|recipe| recipe.key == key)
}

fn view(recipe: &Recipe) -> RecipeView {
    let none_if_empty =
        |list: &[&str]| (!list.is_empty()).then(|| list.iter().map(|one| (*one).to_owned()).collect());
    RecipeView {
        key: recipe.key.to_owned(),
        name: recipe.name.to_owned(),
        about: recipe.about.to_owned(),
        kind: if recipe.is_model { "model" } else { "service" }.to_owned(),
        env: recipe.env.map(str::to_owned),
        hosts: none_if_empty(recipe.hosts),
        protocol: recipe.protocol.map(str::to_owned),
        base_url: recipe.base_url.map(str::to_owned),
        models: none_if_empty(recipe.models),
        get_at: recipe.get_at.map(str::to_owned),
    }
}

/// Every recipe that comes with the program, and the custom address.
pub(crate) fn recipes() -> RecipesView {
    let custom = RecipeView {
        key: "custom".to_owned(),
        name: "Another provider".to_owned(),
        about: "An address that speaks the Anthropic or OpenAI protocol".to_owned(),
        kind: "model".to_owned(),
        env: None,
        hosts: None,
        protocol: None,
        base_url: None,
        models: None,
        get_at: None,
    };
    RecipesView {
        providers: PROVIDERS.iter().map(view).chain([custom]).collect(),
        services: SERVICES.iter().map(view).collect(),
    }
}

/// The names that may not be given to a general secret or value.
const RESERVED: &[&str] = &[
    "PATH",
    "HOME",
    "TMPDIR",
    "USER",
    "SHELL",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "ALL_PROXY",
    "NO_PROXY",
    "AI_AGENT",
    "CLAUDECODE",
    "CLAUDE_CODE_SESSION_ID",
];
const RESERVED_PREFIXES: &[&str] = &["FACTKEEP_", "ANTHROPIC_", "OPENAI_", "DEEPSEEK_"];

/// Whether a name is kept for the computer or for Factkeep.
pub(crate) fn reserved_env(name: &str) -> bool {
    RESERVED.contains(&name) || RESERVED_PREFIXES.iter().any(|prefix| name.starts_with(prefix))
}

/// Refuses an environment variable name that the computer or Factkeep owns.
pub(crate) fn env_problem(name: &str) -> Option<String> {
    let mut letters = name.chars();
    let starts = letters.next().is_some_and(|letter| letter.is_ascii_uppercase() || letter == '_');
    let rest = letters.all(|letter| letter.is_ascii_uppercase() || letter.is_ascii_digit() || letter == '_');
    if !(starts && rest) || name.is_empty() || name.len() > 60 {
        return Some(format!(
            "`{name}` is not an environment variable name: use 1 to 60 of A-Z, 0-9 and _, such as SHOP_DB"
        ));
    }
    if reserved_env(name) {
        return Some(format!("`{name}` is a name that the computer or Factkeep keeps: choose another name"));
    }
    None
}

/// Refuses a display name that is empty, too long or holds control letters.
pub(crate) fn name_problem(name: &str) -> Option<String> {
    let clean = name.trim() == name && !name.is_empty() && name.chars().count() <= 60;
    let plain = !name.chars().any(char::is_control);
    if clean && plain {
        return None;
    }
    Some("a name is 1 to 60 letters on one line, with no space around it".to_owned())
}

/// Refuses an environment variable name on a grant.
pub(crate) fn grant_env_problem(name: &str) -> Option<String> {
    env_problem(name)
}

/// A key made from a name: lowercase letters, digits and `-`.
pub(crate) fn slug(name: &str, fallback: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for letter in name.chars() {
        if letter.is_ascii_alphanumeric() {
            out.push(letter.to_ascii_lowercase());
            dash = false;
        } else if !out.is_empty() && !dash {
            out.push('-');
            dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() { fallback.to_owned() } else { out }
}

/// A key that is not there yet: `base`, then `base-2`, `base-3` and so on.
pub(crate) fn free_key(base: &str, is_taken: impl Fn(&str) -> bool) -> String {
    if !is_taken(base) {
        return base.to_owned();
    }
    (2..)
        .map(|number| format!("{base}-{number}"))
        .find(|one| !is_taken(one))
        .unwrap_or_else(|| base.to_owned())
}

/// Refuses a host that is not a plain lowercase name, and gives its list.
pub(crate) fn hosts_problem(hosts: &[String]) -> Option<String> {
    if hosts.len() > 20 {
        return Some("a profile reaches at most 20 hosts".to_owned());
    }
    let mut seen = std::collections::BTreeSet::new();
    for host in hosts {
        if host.len() > 60 {
            return Some(format!("`{host}` is too long for a host: at most 60 letters"));
        }
        if host.chars().any(char::is_uppercase) {
            return Some(format!("`{host}` is no host: write it in small letters, such as api.example.com"));
        }
        if let Some(problem) = factkeep_team::host_problem(host) {
            return Some(problem);
        }
        if !seen.insert(host) {
            return Some(format!("`{host}` is named twice"));
        }
    }
    None
}

/// Refuses a model name that is not 1 to 100 printable letters.
pub(crate) fn model_problem(model: &str) -> Option<String> {
    let fits = !model.trim().is_empty()
        && model.chars().count() <= 100
        && model.chars().all(|letter| !letter.is_control());
    if fits { None } else { Some("a model name is 1 to 100 printable letters".to_owned()) }
}

/// The host of an address, without its port.
pub(crate) fn url_host(address: &str) -> Option<String> {
    let (_, rest) = address.split_once("://")?;
    let authority = rest.split('/').next()?;
    if let Some(bracket) = authority.find('[') {
        let end = authority[bracket..].find(']')? + bracket;
        return Some(authority[bracket..=end].to_ascii_lowercase());
    }
    Some(authority.split(':').next()?.to_ascii_lowercase())
}

/// Refuses an address for a provider that is not https, unless it is this computer.
pub(crate) fn base_url_problem(address: &str) -> Option<String> {
    let bad = |why: &str| Some(format!("`{address}` is no address for a provider: {why}"));
    if address.chars().any(|letter| letter.is_whitespace() || letter.is_control()) {
        return bad("it holds a space or a control letter");
    }
    if address.contains(['@', '?', '#']) {
        return bad("write only the address of the provider and a path");
    }
    let Some((scheme, rest)) = address.split_once("://") else {
        return bad("it begins with https://, or http:// for this computer");
    };
    if scheme != "https" && scheme != "http" {
        return bad("it begins with https://, or http:// for this computer");
    }
    let (authority, path) = match rest.split_once('/') {
        Some((authority, path)) => (authority, format!("/{path}")),
        None => (rest, String::new()),
    };
    if authority.is_empty() {
        return bad("it names no host");
    }
    let (host, port) = if let Some(after) = authority.strip_prefix('[') {
        let Some((host, rest)) = after.split_once(']') else { return bad("its host is not closed") };
        let port = match rest.strip_prefix(':') {
            Some(port) => Some(port),
            None if rest.is_empty() => None,
            None => return bad("its host has something after it"),
        };
        (format!("[{host}]"), port)
    } else {
        match authority.split_once(':') {
            Some((host, port)) => (host.to_owned(), Some(port)),
            None => (authority.to_owned(), None),
        }
    };
    if let Some(port) = port
        && (port.is_empty() || !port.bytes().all(|b| b.is_ascii_digit()))
    {
        return bad("its port is not a number");
    }
    let local = matches!(host.as_str(), "127.0.0.1" | "localhost" | "[::1]");
    if scheme == "http" && !local {
        return bad("only this computer is called over http: use https for another host");
    }
    if !local && factkeep_team::host_problem(&host).is_some() {
        return bad("its host is not a name of a host, such as api.example.com");
    }
    if path.contains(|letter: char| !letter.is_ascii_graphic() && letter != '/') || path.contains("//") {
        return bad("its path is not plain");
    }
    None
}

/// The address in its one written form: without a slash at its end.
pub(crate) fn clean_base_url(address: &str) -> String {
    address.trim_end_matches('/').to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slug_is_small_and_unique() {
        assert_eq!(slug("Coder", "profile"), "coder");
        assert_eq!(slug("Shop & orders", "profile"), "shop-orders");
        assert_eq!(slug("  ", "profile"), "profile");
        assert_eq!(free_key("coder", |one| one == "coder"), "coder-2");
        assert_eq!(free_key("coder", |one| one == "coder" || one == "coder-2"), "coder-3");
    }

    #[test]
    fn a_secret_name_that_the_computer_keeps_is_refused() {
        for bad in ["PATH", "HOME", "FACTKEEP_KEY", "ANTHROPIC_AUTH_TOKEN", "openai_key", "A-B", "1ABC"] {
            assert!(env_problem(bad).is_some(), "{bad}");
        }
        for good in ["SHOP_DB", "SHOP_BASE_URL", "_PRIVATE"] {
            assert!(env_problem(good).is_none(), "{good}");
        }
    }

    #[test]
    fn a_provider_address_is_https_unless_it_is_this_computer() {
        assert_eq!(base_url_problem("https://api.example.com"), None);
        assert_eq!(base_url_problem("https://api.example.com/v1"), None);
        assert_eq!(base_url_problem("http://127.0.0.1:9876/v1"), None);
        assert_eq!(base_url_problem("http://localhost:9876"), None);
        assert_eq!(base_url_problem("http://[::1]:9876"), None);
        for bad in [
            "http://api.example.com",
            "ftp://api.example.com",
            "api.example.com",
            "https://user@api.example.com",
            "https://api.example.com/v1?x=1",
            "https://api.example.com/v1#x",
            "https://127.0.0.1:abc",
            "https://",
            "https://api.example.com/a b",
        ] {
            assert!(base_url_problem(bad).is_some(), "{bad}");
        }
        assert_eq!(url_host("https://api.deepseek.com/anthropic").as_deref(), Some("api.deepseek.com"));
        assert_eq!(url_host("http://127.0.0.1:9876/v1").as_deref(), Some("127.0.0.1"));
    }

    #[test]
    fn hosts_are_small_names_only() {
        assert_eq!(hosts_problem(&["api.github.com".into(), "github.com".into()]), None);
        for bad in [
            vec!["API.github.com".to_owned()],
            vec!["https://api.github.com".to_owned()],
            vec!["api.github.com".to_owned(), "api.github.com".to_owned()],
            vec!["localhost".to_owned()],
            vec!["a.example:443".to_owned()],
        ] {
            assert!(hosts_problem(&bad).is_some(), "{bad:?}");
        }
    }
}
