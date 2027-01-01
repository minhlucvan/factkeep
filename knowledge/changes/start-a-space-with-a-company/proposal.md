# Start a space with a Company and starter pages

## Why

A new personal space opens on a Home that says “Welcome to Factkeep” and offers a way to write, and a side list whose only pages are none. The owner looked at it on 1 January 2027 and said it still felt empty: “màn mở đầu khi user mới mở app vẫn hơi trống, có lẽ nên có phần company và 1 hoặc vài page starter cho dễ trống”. There is nothing to open or fill in, and the handbook that every space already gets (`handbook/how-we-work`) is hidden in a personal space by the calm frame. A first day that shows what a company keeps here, and gives a few honest pages to fill in, makes the space easier to start without inventing anything for the person.

When the first version was done, the owner read that the starter pages were only written when a space is made, and answered: “the blank space should have a starter page.” A space that was already there (or was made with `factkeep server workspace add`), with no page of its own, still opened on an empty Home. And a new space had pages of the Company only: nothing in **Your pages**, of the person's own, to write in first. The owner chose both: a blank space also gets the three Company pages, once; and a new space also gets one starter page of the person's own.

## What Changes

- **A new space comes with a Company handbook of three starter pages.** Beside `How we work here` (`handbook/how-we-work`), which every new space already gets, the seed writes **About the company** (`handbook/about`) and **Products and services** (`handbook/offer`), approved in the person's name. They hold prompts to fill in, no invented facts, prices or names; they are ordinary pages that can be changed or removed.
- **A new space also comes with a page of your own.** The seed writes **Start here** (`start-here`), approved in the person's name: a page to write in on the first day, with questions and no invented facts. It stands in **Your pages**, not in the handbook, and is an ordinary page that can be changed or removed.
- **A blank space gets the starter pages once.** A space with no page of its own that was made before this version, or made outside the app, gets the missing three Company pages and Start here the first time a person opens it in the app, in the name of the first person who may manage it (or else the first person with a key). A key or an agent alone does not fill it. A mark in the space's folder (`starters`, copied in a backup) says it was done, so removing a starter page never brings it back. A space that already has a page of its own gets none and is marked when it is first looked at in the app; no admin agent is added to a space that exists.
- **A personal space keeps the Company group at the side.** The calm frame hides the Team group still; Company stands with the Handbook (its pages), Policies and Mandates.
- **A new space's Home shows the Company pages.** Below the welcome and **Write a page**, and before **Get started**, Home lists the pages of the handbook under a **Company** heading with a quiet line that every person and helper here reads them. It lists Start here under **Your pages** when it is there. The welcome, **Write a page**, the tour, **Bring in notes** and **Create a space** stay while the person has no page of their own beyond Start here. Once the person has a page of their own, Home lists their pages and keeps the Company at the side only.
- **Docs and screenshots follow:** `docs/desktop.md` (first start), `docs/start.md`, `CHANGELOG.md`, the README's 0.5 film of the first day, and the built web app; `verification.md` records the red and green runs.

## Capabilities

### New Capabilities

- `company-starters`: the Company section, the starter pages a new space opens with, the page of the person's own, what a blank space gets once, and how Home shows them.

### Modified Capabilities

None. The still-open `open-without-setup` change owns `first-day` and the still-open `add-a-three-minute-tour` change owns `tour`; their `Home is where a person writes and continues`, `A personal space has a calm frame` and `Home offers a three-minute tour without crowding the everyday page` wording is updated there for the Company section and the starter pages, while every other promise stands.

## Impact

- **Where:** `crates/server/src/seed.rs` and `crates/server/src/seed/{about,offer,start-here}.md`; `crates/server/src/folder.rs` (marker and backup) and `crates/server/src/lib.rs` (`Server::workspace` fills a blank space once); server tests in `crates/cli/tests/server/company.rs`; `web/app/welcome/index.tsx` (Home), `web/app/welcome/index.test.tsx`, `web/app/frame/side.tsx` (Company in a personal space), `web/app/welcome/home.css`; `docs/`, `README.md`, `CHANGELOG.md`, `docs/film/`, `docs/pictures/`, `crates/review/built` from `cargo xtask app`.
- **No contract shape, route, API, store format, permission, kind or setting changes.** No new direct dependency. No import rule change. The starter mark is a small file in the workspace folder, not a fact or a page.
- **A blank space is filled once; a space with pages is not touched.** The mark is written when the server first looks at a space and never removed, so a page the person removes stays removed.
- **Not in this change:** removing or hiding the starter pages from Home on demand (they are ordinary pages and can be changed or removed); a Company page of its own at Home beyond the handbook; templates chosen by the person; a seeded demo space or invented example content; any change to the tour's five steps or to the Team group; adding the built-in admin or its handbook to a workspace that already exists.
