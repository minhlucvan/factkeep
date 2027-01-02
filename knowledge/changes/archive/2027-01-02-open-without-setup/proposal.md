# Open without setup

## Why

The released first run is a setup wizard before it is a notes app: a folder chooser, a name and team form, a terminal agent with a pasted prompt and an 8-letter code, a folder rule, agent handbooks, and an empty Today with a four-step checklist — all before a person can write a page. The owner's verdict on 1 January 2027: “this flow is poor as hell… people can use the app right the way and no need to do anything… the space, agent can be set up any time.”

A Factkeep space does not need a folder to exist: its pages live in SQLite in the app's data folder. The folder chooser on first start only gives the space its name. The rest of the app already holds the pieces for a Notion-like first day (spaces, pages, Today, search, editor), but the first screen is an approval inbox, the side list teaches nine governance concepts, and setup is the gate.

## What Changes

- **The desktop app is free and opens on Home of a local space.** On a clean data folder the app makes its own space (`My space`) and signs the window in. No account, sign-in, folder chooser, name/team form, terminal, code, key, agent, assistant or setup checklist stands in the way. The system account's name is the person's name when it is usable; otherwise it is `You`.
- **Home is the landing page.** It greets a new space and offers **Write a page**; lists the person's pages; shows what waits for them only when something waits, with a link to Today. Today stays the review desk for approvals. The default of `/` and `/sign-in` becomes `/home`.
- **A space made in a browser opens Home without a form, an agent step or a key.** Opening the one-time link that `factkeep server new` prints signs that browser in as “You” in “My space” and lands on Home. There is no Make your space form and no “… is ready” page; the link only sends its code on, and no key is shown, saved or asked for. A browser that is not signed in gets a fallback page with no fields: there are no accounts yet, so it tells the person to open or ask for the sign-in link the owner sent (`sign-in-links-for-people`). The command line keeps `factkeep server key add` for machines and the technical owner.
- **A personal space has a calm side list and gentle pages.** A space with one person, no assistant other than the built-in `agents/admin`, and no connected folder hides the Team and Company groups, the four-step checklist, the Today “Set up this space” link, the space overview's PeopleHere, and the “Draft, only you wrote here / Approve” line on a page of one's own. Home, Search, New page, Today, Graph, pages, favourites and Settings remain, and the page tree is called **Pages**. A space with another member, an added assistant or a connected folder keeps the full frame, checklist and approvals as before.
- **No account, sign-in, key or assistant setup stands in the first day.** Home shows only the greeting, **Write a page**, the person's pages and a real waiting item. The **Add an assistant** entry is removed from Home: it led to a terminal, sign-in code and model-key flow. Assistants stay under Settings until their setup can use a normal account sign-in or a one-press local setup (`D-desktop-is-free-and-no-key-stands-first`, `docs/plans/accounts-and-cloud.md`). Tour and notes import come in later changes of 0.5.
- **Docs and tests follow.** `docs/desktop.md` first start and the relevant `docs/start.md` lines describe the zero-setup start; the first-start desktop test and sign-in tests assert Home and no setup.

## Capabilities

### New Capabilities

- `first-day`: what a person gets on first open and every day in a personal space: a space that exists, Home, a way to write, and a calm frame.

### Modified Capabilities

None. The `desktop-app` promise lives in the still-open change `open-in-a-window`; its “The first start” scenario is updated there to Home, because this change replaces the page that made the first space.

## Impact

- **Where:** `desktop/` (own Cargo workspace; it talks to the bundled `factkeep` binary over local HTTP and adds no import rule), `crates/server` (the `/begin` and ready pages, the sign-in default and the app's route list), `web/app` (Home, side list, first steps, Today, page header, route list), `docs/start.md`, `docs/desktop.md`, `docs/plans/accounts-and-cloud.md`, `knowledge/decisions`.
- **No new crate, no new import rule.** No store, contract or protocol change.
- **Not in this change:** the three-minute tour (its own change, `add-a-three-minute-tour`), a seeded demo space, templates, direct folder import without an agent (its own change, `bring-notes-in-without-an-agent`), the one-sheet assistant flow, a new visual design, iPhone pairing, and the version/CHANGELOG bump. Each is a separate change before 0.5 is released. Existing team spaces, agents and folder sync keep working.
