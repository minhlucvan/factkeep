//! Finds the store and does what was typed.

use std::path::PathBuf;

use factkeep_app::{
    Address, AnyStore, Change, Error, Facts, Fields, Project, Search, Surfaces, View, author_from, moment,
    system_clock,
};
use factkeep_review::App;
use pollster::block_on;
use serde_json::{Value, json};

use crate::args::{Cli, Command, input};
use crate::review::{Review, review};
use crate::{Said, server, show};

/// Does what was typed. The review app comes back running.
pub fn run(cli: Cli) -> Result<(Said, Option<App>), Error> {
    let here = std::env::current_dir()
        .map_err(|error| Error::Invalid(format!("this folder cannot be used: {error}")))?;
    let clock = system_clock()?;
    let author = author_from(|name| std::env::var(name).ok())?;
    let named = named_store(cli.store)?;
    if let Command::Server { command } = cli.command {
        if named.is_some() && std::env::var_os("FACTKEEP_STORE").is_none() {
            let problem = "a server keeps its own stores: leave --store out";
            return Err(Error::Invalid(problem.into()));
        }
        if cli.as_of.is_some() || cli.public_by.is_some() {
            return Err(Error::PastView);
        }
        return Ok((server::run(command, clock)?, None));
    }
    if let Command::Init { dry } = &cli.command {
        if cli.as_of.is_some() || cli.public_by.is_some() {
            return Err(Error::PastView);
        }
        let store = named.ok_or_else(no_store)?;
        return Ok((show::init(&Project::init(&here, &store, clock, dry.run)?, dry.run), None));
    }

    let project = Project::find(&here)?;
    let project_offset = project.as_ref().map_or(0, |project| project.utc_offset);
    let (store, base): (String, PathBuf) = match (named, &project) {
        (Some(store), _) => (store, here),
        (None, Some(project)) => (project.store.clone(), project.folder.clone()),
        (None, None) => return Err(no_store()),
    };
    let (address, named) = (Address::parse(&store, &base)?, store);
    let store = AnyStore::open(&address, clock.clone())?;
    let utc_offset = store.utc_offset()?.unwrap_or(project_offset);
    if let Command::Review { by, files } = cli.command {
        if cli.as_of.is_some() || cli.public_by.is_some() {
            return Err(Error::PastView);
        }
        let by = by.or(author.person);
        let (said, app) = review(store, &address, Review { by, files, named, utc_offset })?;
        return Ok((said, Some(app)));
    }
    let view = match (cli.as_of, cli.public_by) {
        (None, None) => View::Latest,
        (Some(date), None) => View::AsOf(moment(&date, utc_offset)?),
        (None, Some(date)) => View::PublicBy(moment(&date, utc_offset)?),
        // The parser misses this when one stands before the command and one after it.
        (Some(_), Some(_)) => {
            let problem = "--as-of and --public-by ask for two different views: use one of them";
            return Err(Error::Invalid(problem.into()));
        }
    };
    let surfaces = project.and_then(|project| Surfaces::of(&project, &address, utc_offset));
    let facts = Facts::new(store, clock).by(author.clone()).with_surfaces(surfaces);
    if let Command::Serve { .. } = cli.command {
        factkeep_mcp::serve(&facts, view, utc_offset, author)?;
        // Standard output belongs to the protocol, so nothing is left to say.
        return Ok((Said::new(String::new(), Value::Null), None));
    }
    let facts = facts.at(view)?;
    Ok((execute(&facts, cli.command, utc_offset)?, None))
}

/// The store on the command line, or else in the environment.
fn named_store(typed: Option<String>) -> Result<Option<String>, Error> {
    let Some(store) = std::env::var_os("FACTKEEP_STORE").filter(|store| typed.is_none() && !store.is_empty())
    else {
        return Ok(typed);
    };
    let store = store.into_string();
    store.map(Some).map_err(|_| Error::Address("FACTKEEP_STORE is not readable text: set it again".into()))
}

fn no_store() -> Error {
    Error::Project(
        "no store is named: start a project with `factkeep init --store vault://./knowledge`, or pass --store"
            .into(),
    )
}

/// Does one command on an open store. Days are this many minutes ahead of UTC.
pub fn execute(facts: &Facts, command: Command, utc_offset: i32) -> Result<Said, Error> {
    Ok(match command {
        Command::Init { .. } | Command::Review { .. } | Command::Serve { .. } | Command::Server { .. } => {
            return Err(Error::Invalid("this command does not run on open facts".into()));
        }
        Command::Get { keys } => {
            let read = block_on(facts.read_places(&keys))?;
            Said::new(show::facts(&read), json!(read))
        }
        Command::Find { words, scope, status, by, kind, limit, after } => {
            let search = Search { words: words.join(" "), scope, status, kind, by, after };
            let found = block_on(facts.find(&search, limit))?;
            Said::new(show::found(&found), json!(found))
        }
        Command::Explain { key } => {
            let explained = block_on(facts.explain(&key))?;
            Said::new(show::explanation(&explained), json!(explained))
        }
        Command::History { key } => {
            let versions = block_on(facts.history(&key))?;
            Said::new(show::history(&versions), json!({"versions": versions}))
        }
        Command::Add { key, fields, dry } => {
            let written = block_on(facts.add(key, fields.fields(&[], utc_offset)?, dry.run))?;
            Said::new(show::written(&written), json!(written))
        }
        Command::Set { key, saw, fields, clear, dry } => {
            let fields = fields.fields(&clear, utc_offset)?;
            if fields == Fields::default() {
                return Err(Error::Invalid(
                    "nothing to set: give a field, such as --value or --status".into(),
                ));
            }
            let written = block_on(facts.set(key, saw, fields, dry.run))?;
            Said::new(show::written(&written), json!(written))
        }
        Command::Link { key, source, dry } => {
            let written = block_on(facts.link(&key, source, dry.run))?;
            Said::new(show::written(&written), json!(written))
        }
        Command::Mv { from, to, dry } => {
            let moved = block_on(facts.rename(&from, &to, dry.run))?;
            Said::new(show::moved(&moved), json!(moved))
        }
        Command::Apply { file, dry } => {
            let written = block_on(facts.apply(&Change::batch(&input(&file)?, utc_offset)?, dry.run))?;
            Said::new(show::written(&written), json!(written))
        }
        Command::Due { scope, within } => {
            let findings = block_on(facts.due(scope.as_ref(), within))?;
            Said::new(show::due(&findings), json!({"findings": findings}))
        }
        Command::Check { scope } => {
            let check = block_on(facts.check(scope.as_ref()))?;
            Said { found_problems: !check.is_clean(), ..Said::new(show::check(&check), json!(check)) }
        }
        Command::Build { dry } => {
            let built = block_on(facts.build(dry.run))?;
            let mut json = json!(built);
            json["dry_run"] = json!(dry.run);
            Said {
                found_problems: !built.problems.is_empty(),
                ..Said::new(show::built(&built, dry.run), json)
            }
        }
    })
}
