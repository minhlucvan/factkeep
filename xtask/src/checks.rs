use std::io;
use std::path::Path;

use crate::{Finding, boundaries, desktop, links, notes, routes, scenarios, update, web};

/// A rule the repository enforces on itself.
pub struct Check {
    pub name: &'static str,
    /// Why the rule exists.
    pub why: &'static str,
    /// What a pass does not show.
    pub blind_spot: &'static str,
    pub run: fn(&Path) -> io::Result<Vec<Finding>>,
}

pub const ALL: &[Check] = &[
    Check {
        name: "desktop",
        why: "one setting is enough to let a page of a server act on the computer",
        blind_spot: "what the shell does by itself. The walks of the packed app try a call from a page",
        run: desktop::run,
    },
    Check {
        name: "update key",
        why: "an update signed by another key could replace the app, and a private key in the repository would let anyone sign one",
        blind_spot: "that the private key is kept outside the repository in a form this check does not read, or that an update signed with the right key is safe",
        run: update::key_check,
    },
    Check {
        name: "boundaries",
        why: "one easy import at a time turns clear crates into one tangle",
        blind_spot: "that code sits in the right crate",
        run: boundaries::imports,
    },
    Check {
        name: "purity",
        why: "the contract and the core must behave the same over every store, so they do no input or output",
        blind_spot: "that an outside crate they use is pure",
        run: boundaries::purity,
    },
    Check {
        name: "routes",
        why: "an address that nobody described gets rules of its own, and other programs cannot find it",
        blind_spot: "that a route answers what its description says: the tests of the server compare that",
        run: routes::described,
    },
    Check {
        name: "page links",
        why: "a page moves and another takes its key, so a yes or a warning found by the key goes to the wrong page",
        blind_spot: "that no link is compared under another name than `link`, `source` or `about`",
        run: links::by_the_page,
    },
    Check {
        name: "web",
        why: "what asks the server must not draw, or every new look touches what the app does",
        blind_spot: "that code sits in the right folder",
        run: web::direction,
    },
    Check {
        name: "web words",
        why: "text from anyone must stay text, and nothing of a page may stay in the browser",
        blind_spot: "that nobody puts such a word together from two parts",
        run: web::words,
    },
    Check {
        name: "web keys",
        why: "a second listener for the whole page takes letters from whoever writes, and no list of keys has it",
        blind_spot: "that the reason of a file on the list still holds, or that a key does what its name says",
        run: web::keys,
    },
    Check {
        name: "web hands",
        why: "what only the hand can press is lost to whoever uses the keyboard or a screen reader",
        blind_spot: "a click that a part of ours passes on, and whether the way with keys is a good one",
        run: web::hands,
    },
    Check {
        name: "packages",
        why: "each package of the app is code from strangers, and brings more of them",
        blind_spot: "that a package on the list is harmless, or that its licence is the one written there",
        run: web::packages,
    },
    Check {
        name: "scenarios",
        why: "a scenario without a test is a promise nobody keeps",
        blind_spot: "that the named test really checks what the scenario says",
        run: scenarios::covered,
    },
    Check {
        name: "notes",
        why: "a note with no type, status or changed step cannot be found or acted on",
        blind_spot: "that a note is true",
        run: notes::well_formed,
    },
    Check {
        name: "evidence",
        why: "a test nobody saw fail may be unable to fail",
        blind_spot: "that the pasted output is real",
        run: notes::evidence,
    },
    Check {
        name: "links",
        why: "an agent follows a broken link to nothing and then guesses",
        blind_spot: "that web links work",
        run: notes::links,
    },
    Check {
        name: "index",
        why: "agents start at the index, so a note missing from it is never read",
        blind_spot: "that the notes are worth reading",
        run: notes::index_is_current,
    },
    Check {
        name: "constitution",
        why: "instructions loaded on every turn grow until they are ignored",
        blind_spot: "that the rules are good ones",
        run: notes::constitution,
    },
    Check {
        name: "private",
        why: "this repository is meant to be public, and a home folder path shows where private work lives",
        blind_spot: "that no private name or number is mentioned: a person must read for that",
        run: notes::private_paths,
    },
];
