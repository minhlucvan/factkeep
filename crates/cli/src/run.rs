//! Finds the store and does what was typed.

use factkeep_app::{
    Address, Change, Error, Facts, Fields, Project, Search, Seen, Surfaces, View, author_from, moment,
    system_clock,
};
use factkeep_contract::{Artifact, Body};
use factkeep_review::App;
use factkeep_server::app_keys;
use pollster::block_on;
use serde_json::{Value, json};

use crate::args::{Cli, Command, Order, Wanted, input};
use crate::edge::edge;
use crate::folder::folder;
use crate::hook::{hook, lay_out};
use crate::locate::{self, Located, instance_at, locate, named_store, no_store, open};
use crate::login::login;
use crate::page::page;
use crate::problem::Problem;
use crate::review::{Review, review};
use crate::runner::guard::guard;
use crate::runner::{proxy, wall, walls};
use crate::settings::Agents;
use crate::setup::setup;
use crate::space::{SpaceCommand, hand, space};
use crate::start::{learn_tools, start};
use crate::team::{self, Desktop, RunnerCommand, TeamCommand, files_of, page_of, text_page};
use crate::{Said, server, show};

/// Does what was typed. The review app comes back running.
pub fn run(cli: Cli) -> Result<(Said, Option<App>), Problem> {
    // These have no settings and no place of their own, only what the runner tells them.
    if let Command::Team(TeamCommand::Runner { command: Some(inner), .. }) = &cli.command {
        match inner {
            RunnerCommand::Guard => std::process::exit(guard()),
            RunnerCommand::Proxy => std::process::exit(proxy::stand()),
            RunnerCommand::Keeper => std::process::exit(wall::keep()),
            RunnerCommand::Probe => std::process::exit(walls::probe()),
            RunnerCommand::Allow { .. }
            | RunnerCommand::Setup { .. }
            | RunnerCommand::Check
            | RunnerCommand::On { .. } => {}
        }
    }
    let here = std::env::current_dir()
        .map_err(|error| Error::Invalid(format!("this folder cannot be used: {error}")))?;
    let clock = system_clock()?;
    let author = author_from(|name| std::env::var(name).ok())?;
    let typed = cli.store;
    let named = named_store(typed.as_deref())?;
    if let Command::Server { command } = cli.command {
        if typed.is_some() {
            let problem = "a server keeps its own stores: leave --store out";
            return Err(Error::Invalid(problem.into()).into());
        }
        if cli.as_of.is_some() || cli.public_by.is_some() {
            return Err(Error::PastView.into());
        }
        return Ok((server::run(command, clock)?, None));
    }
    // What follows until the review writes, or asks about now.
    let is_past = cli.as_of.is_some() || cli.public_by.is_some();
    let is_about_now = matches!(
        cli.command,
        Command::Init { .. }
            | Command::Login { .. }
            | Command::Start { .. }
            | Command::Launch { .. }
            | Command::Edge(_)
            | Command::Folder { .. }
            | Command::Space { .. }
            | Command::Team(_)
            | Command::Review { .. }
    );
    if is_past && is_about_now {
        return Err(Error::PastView.into());
    }
    if let Command::Hook { event } = cli.command {
        return Ok((hook(event, Desktop { here, typed: None, author, clock }), None));
    }
    if let Command::Init { dry, plugin: true, .. } = &cli.command {
        return Ok((lay_out(dry.run)?, None));
    }
    if let Command::Init { dry, skills: true, allow_commands, .. } = &cli.command {
        return Ok((setup(&here, named, clock, *allow_commands, dry.run)?, None));
    }
    if let Command::Init { dry, .. } = &cli.command {
        let store = named.ok_or_else(no_store)?;
        return Ok((show::init(&Project::init(&here, &store, clock, dry.run)?, dry.run), None));
    }
    if let Command::Login(asked) = &cli.command {
        let mut said = login(asked, typed.as_deref(), &here, &author)?;
        if let (Some(name), Some(server)) = (&asked.name, said.json["address"].as_str()) {
            let name = locate::agent(name)?;
            let desktop = Desktop { here, typed: None, author, clock };
            // The login holds without the list.
            if let Err(problem) = learn_tools(&name, server, &desktop) {
                let is_known = Agents::at(server).is_ok_and(|place| place.tools.contains_key(&name));
                let until = if is_known { "goes by the list from before" } else { "asks about each tool" };
                let note = format!(
                    "What {name} may do with its tools could not be read, so the plugin for Claude Code {until} \
                     until the next `factkeep start`: {}",
                    factkeep_app::visible(&problem.message)
                );
                said.text += &format!("{note}\n");
                said.json["note"] = note.into();
            }
        }
        return Ok((said, None));
    }
    if matches!(cli.command, Command::Keys) {
        let unread = |problem: serde_json::Error| Error::Invalid(problem.to_string());
        let text = app_keys::text().map_err(unread)?;
        let commands = app_keys::all().map_err(unread)?;
        return Ok((Said::new(text, json!({"commands": commands})), None));
    }
    if let Command::Start { order } = &cli.command {
        return Ok((
            start(order.as_ref().unwrap_or(&Order::Begin), &Desktop { here, typed, author, clock })?,
            None,
        ));
    }
    if let Command::Edge(asked) = &cli.command {
        if typed.is_some() {
            let problem = "a copy goes --from a server --to a place: leave --store out";
            return Err(Error::Invalid(problem.into()).into());
        }
        return Ok((edge(asked, &here, &author, &clock, cli.json)?, None));
    }
    if let Command::Folder { command } = &cli.command {
        return Ok((folder(command, &Desktop { here, typed, author, clock }, cli.json)?, None));
    }
    if let Command::Space { command: SpaceCommand::Hand(command) } = cli.command {
        return Ok((hand(command, &Desktop { here, typed, author, clock })?, None));
    }
    if let Command::Team(command) = cli.command {
        return Ok((team::run(command, &Desktop { here, typed, author, clock })?, None));
    }

    if let Command::Get { keys } = &cli.command
        && let Some(link) = keys.iter().find_map(|wanted| match wanted {
            Wanted::Page(link) => Some(link),
            Wanted::Facts(_) => None,
        })
    {
        if is_past {
            return Err(Error::PastView.into());
        }
        if keys.len() > 1 || typed.is_some() {
            let help = "a link names its server and one page: give nothing else with it, also no --store";
            return Err(Error::Invalid(help.into()).into());
        }
        return Ok((page(link, &here, &author)?, None));
    }

    let Located { address, named, utc_offset, project } = locate(typed.as_deref(), &here)?;
    if let Command::Launch { profile, show, program } = &cli.command {
        return Ok((
            crate::launch::launch(profile, *show, program, &address, typed.as_deref(), &author, cli.json)?,
            None,
        ));
    }
    // Only for those who need it, since a new one is kept in a file.
    let is_served = matches!(cli.command, Command::Serve { .. });
    let instance = if matches!(address, Address::Remote(_)) || author.agent.is_some() || is_served {
        Some(instance_at(&here, &address, &author)?)
    } else {
        None
    };
    let store = open(&address, typed.as_deref(), &here, &author, instance.as_deref(), clock.clone())?;
    let utc_offset = store.utc_offset()?.unwrap_or(utc_offset);
    if let Command::Space { command } = &cli.command {
        return Ok((space(command, &store, &address, &here, &clock)?, None));
    }
    if let Command::Review { by, files } = cli.command {
        let by = by.or(author.person);
        let files = files.or_else(|| files_of(&address).filter(|folder| folder.is_dir()));
        let (said, app) = review(store, &address, Review { by, files, named, utc_offset }, clock)?;
        return Ok((said, Some(app)));
    }
    let view = match (cli.as_of, cli.public_by) {
        (None, None) => View::Latest,
        (Some(date), None) => View::AsOf(moment(&date, utc_offset)?),
        (None, Some(date)) => View::PublicBy(moment(&date, utc_offset)?),
        // The parser misses this when one stands before the command and one after it.
        (Some(_), Some(_)) => {
            let problem = "--as-of and --public-by ask for two different views: use one of them";
            return Err(Error::Invalid(problem.into()).into());
        }
    };
    let surfaces = project.and_then(|project| Surfaces::of(&project, &address, utc_offset));
    let facts = Facts::new(store, clock).by(author.clone()).with_surfaces(surfaces);
    // A server sees to that itself.
    let facts = match instance.filter(|_| !matches!(address, Address::Remote(_))) {
        Some(instance) => facts.in_scope_of(instance),
        None => facts,
    };
    if let Command::Serve { .. } = cli.command {
        // Only a server knows who decides. In a file anyone can write a name.
        let proved = matches!(address, Address::Remote(_));
        factkeep_mcp::serve(&facts, view, utc_offset, author, proved)?;
        // Standard output belongs to the protocol, so nothing is left to say.
        return Ok((Said::new(String::new(), Value::Null), None));
    }
    let facts = facts.at(view)?;
    // A page shows what is there now, so a view of the past names none.
    let app = matches!(address, Address::Remote(_)).then(|| format!("{address}/")).filter(|_| !is_past);
    Ok((execute(&facts, cli.command, utc_offset, app.as_deref())?, None))
}

/// Does one command on an open store. Days are this many minutes ahead of UTC. `app` is the address of the web app, if
/// the store has one.
pub fn execute(facts: &Facts, command: Command, utc_offset: i32, app: Option<&str>) -> Result<Said, Error> {
    Ok(match command {
        Command::Init { .. }
        | Command::Hook { .. }
        | Command::Keys
        | Command::Login { .. }
        | Command::Start { .. }
        | Command::Launch { .. }
        | Command::Edge(_)
        | Command::Folder { .. }
        | Command::Space { .. }
        | Command::Team(_)
        | Command::Review { .. }
        | Command::Serve { .. }
        | Command::Server { .. } => {
            return Err(Error::Invalid("this command does not run on open facts".into()));
        }
        Command::Get { keys } => {
            let places = keys.into_iter().map(|wanted| match wanted {
                Wanted::Facts(place) => Ok(place),
                Wanted::Page(_) => {
                    Err(Error::Invalid("read one page at a time, and no facts with it".into()))
                }
            });
            let keys = places.collect::<Result<Vec<_>, _>>()?;
            let read = block_on(facts.read_places(&keys))?;
            // A list of a folder stays short.
            let app = app.filter(|_| read.total.is_none());
            let page = |fact: &Seen| {
                let key = &fact.record.key;
                let is_text = matches!(
                    Artifact::read(&fact.record.fact),
                    Some(Ok(Artifact { body: Body::Markdown(_), .. }))
                );
                app.and_then(|app| if is_text { Some(text_page(app, key)) } else { page_of(app, key) })
            };
            let mut json = json!(read);
            for (shown, fact) in json["facts"].as_array_mut().into_iter().flatten().zip(&read.facts) {
                if let Some(page) = page(fact) {
                    shown["page"] = page.into();
                }
            }
            Said::new(show::facts(&read, page), json)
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
        Command::Add { key, anew, fields, dry } => {
            let change = Change { key, saw: None, anew, set: fields.fields(&[], utc_offset)?, made: None };
            let written = block_on(facts.apply(&[change], dry.run))?;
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
        Command::Mv { from, to, all, dry } => {
            let moved = block_on(facts.rename(&from, &to, all, dry.run))?;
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
