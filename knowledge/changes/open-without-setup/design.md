# Design

## The first space is made by the app

The desktop app talks to its bundled `factkeep` over loopback HTTP (`desktop/src/line.rs`). On a clean data folder `server new` prints the one-time `/begin#code` link. Instead of opening that page, the shell SHALL read the code from the link, POST `code`, `name` and `space=My space` to `/begin` with the page's own origin, and then sign in as usual. The link never reaches the window and the code stays out of logs.

The person's name is the system account's full name when `/usr/bin/id -F` gives one that the server's `person()` accepts; otherwise the account name when it is accepted; otherwise `You`. Spaces still seed the handbook and the dormant `agents/admin`, so nothing in the server model changes; a personal space simply does not show them.

**Rejected:** keep the folder chooser and prefill its name. The chooser is the first wall, and the chosen folder is not storage — the workspace is SQLite in the app's data folder. It also implies a sync that is not made until later.

**Rejected:** a modal welcome wizard. The owner asked for “use right the way”; a wizard asks questions before content and can be dismissed without a result. Home is a page, and the tour comes later as its own page (`add-a-three-minute-tour`); a seeded demo space would be a separate choice.

## Landing on Home

A new `/home` route is added to the app's page list (`crates/server/src/web.rs`, `web/app/app.tsx`). The default target of `/` and of `/sign-in` without a page becomes `/home` (`crates/server/src/page.rs`), and the window sign-in uses the same default. The “Open” button on `/begun` posts `to={place}/home`.

The still-open `open-in-a-window` change owns the `desktop-app` capability; its “The first start” scenario is updated in the same working tree so that its archive does not promise the old page. This change adds `first-day` and modifies no living spec.

Today remains at `/today` and keeps its review queue, its week and its news. It is no longer what a person first sees. This keeps bookmarks, tasks and agent decisions where they are and makes the first screen content-first.

Home reads `placesIn("")`, filters the apart keys (`handbook`, `policies`, `mandates`, `types`, `views`, `skills`, `agents`) exactly as the side list does, and shows the person's pages and folders; in a space with no page of its own it also lists the pages of the Company handbook under a **Company** heading, before **Get started** (see `start-a-space-with-a-company`). It uses `useNewPage` with `isAtOnce` so **Write a page** makes an empty page and opens it for typing in one press. It reads `TODAY` (and `HAND_INS` for those who may approve) and uses `waitsForMe` so its waiting count is the same number as the badge at the side; with zero it shows no waiting section. It carries no account, sign-in, key or assistant entry: the old **Add an assistant** link led to a terminal, sign-in code and model-key flow, so it is removed from Home until its setup can use a normal account sign-in or a one-press local setup. The tour and notes import arrive with their own changes.

**Rejected:** make Today content-first and keep its name. Today is the review desk; its week, news and groups are used by agent work. One surface with two meanings would blur both. **Reversible if:** people keep typing `/today` or the review desk loses its home.

## A personal space

`isPersonalSpace(members, agents, folders)` is a pure function in `web/app/frame/personal.ts`: true when there is at most one member, no agent other than `agents/admin` that is approved or waits, and no folder rule with an approved part and pages (`folders` from `/v1/team/beginning`). The built-in `agents/admin` is seeded in every space and is ignored here; a connected folder or any added assistant makes the space full again.

The side list uses it to hide the whole Team group; `<Company />` stays, with the Handbook and its starter pages, Policies and Mandates (see `start-a-space-with-a-company`); `Kept`, favourites, pages, Today, Graph, Search and New page stay. `SpacePage` hides `PeopleHere`, `FirstSteps` and `HowTheWorkRuns` in a personal space, and Today's `Beginning` link returns null there. `FirstSteps` itself stays for team spaces so that their setup is unchanged. `docs` and tests follow.

**Rejected:** store a “kind” on a space. A space becomes a team space when a person, an assistant or a folder is added; a stored kind would need a migration and would be wrong when the first member arrives. **Rejected:** hide the Team group always. Existing spaces with agents or folders need it; the condition keeps them whole.

**Reversible if:** a single person's side list feels heavy with Company's rows; then hide the rows that have no content in a personal space (the handbook and its pages stay). The owner asked on 1 January 2027 for Company at the side of a new space, and `start-a-space-with-a-company` shows it there.

## The browser first run

A space's first day in a browser has no form. `begin.html` is a small page that says “Opening your space…” and reads the code behind `#` (which no browser sends to a server), then posts it on with `/begin.js`; no input stands on it. The link `factkeep server new` prints works once, for 10 minutes. `space.rs::make` reads the code and signs the browser in: the first space is “My space”, its person is “You”, and the answer is a redirect to `/home` of that space. No key is shown or kept by the person, and there is no ready page; `begun.html`, `begun.js` and the `/begun.js` route are gone. The desktop app still posts the code and the computer's name to `/begin`, gets the same redirect, and signs its window in with its own window code; a name the desktop sends that the server cannot use falls back to “You”, and a title that fails falls back to “My space”, so the first space always opens.

A browser that is not signed in has no account to use yet (C8): `sign-in.html` is a fallback with no field — it says “You are not signed in on this browser”, that Factkeep has no accounts yet, and to open the sign-in link that the person who looks after the space sent, or ask them for one. A sign-in link the owner sends puts the secret behind `#` (`/sign-in#<secret>`); the same page script sends it on in the hidden form. There is no “Your key” field, no placeholder, no key help, no email, passcode or passkey: those wait for the accounts and cloud plan (`docs/plans/accounts-and-cloud.md`, `try-first-and-sign-in-normally`). The POST `/sign-in` handler still takes a person's own key (the sign-in link's secret) and window codes; only the page changed. The error texts speak of a link, not a key. Invitations and the space menu's “Add one with a key” are C7's separate change (`sign-in-links-for-people`).

The one-time `/begin#code` link is a link, not a key; keys that machines and agents use, and `factkeep server key add` for the technical owner, stay under the hood. `seed::fill` is untouched, so `agents/admin` and `handbook/how-we-work` still exist for agents and teams; Home simply does not make the person set them up.

## What does not change

Trust rules, approver rights, the server/CLI, the store, the existing space pages and their routes, the first-step flow for team spaces and the current visual system. Later 0.5 changes add the tour, app-owned notes import and the one-sheet assistant; none are promised by this change.

## Identity and accounts

The desktop is free and account-free. The owner’s direction of 1 January 2027 — normal account login for the cloud, try-first without an account, free desktop, no keys for people — is recorded in `D-desktop-is-free-and-no-key-stands-first` and worked out in `docs/plans/accounts-and-cloud.md`. On 2 January 2027 the owner added C7 and C8: no key for people to sign in; no cloud and no account screen yet, so a browser not signed in gets a link-only fallback; the desktop opens with no login, and later offers an optional login screen with a normal account. Those are recorded in `docs/plans/onboarding-ux-comments.md`; the sign-in links for invitations are `sign-in-links-for-people`. Accounts, a guest-first web version, hosted agents and the phone pairing are not built in this change: no account page or login is shown until it works. The self-hosted sign-in page still takes a key when a browser session has ended; it is no longer part of the first day, and the desktop never shows it.
