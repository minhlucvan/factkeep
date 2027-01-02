# Add a three-minute tour

## Why

The new first day is calm and key-free, but a person who opens Home sees a blank page and no map of how pages, history and approvals fit together. The owner asked for **Welcome to Factkeep / GET STARTED** back, with a demo space or a short guided walkthrough so people understand the system and stay.

## What Changes

- **Home shows Get started again on the first day.** Below the greeting, a **Get started** section offers **Take the 3-minute tour**, linking to `/tour`. On an everyday space the pages come first and a quiet **Take the 3-minute tour** link sits below them, with no Get started section to clutter the page. The entry asks for no account, sign-in, key, folder or assistant setup.
- **A five-step walkthrough at `/tour`.** It teaches, in order: Welcome to Factkeep, Write anything, Every page keeps its story, Helpers ask first, and Make it yours. Each step has a short explanation and a labelled example; Back, Next and Skip tour stand beside it, with “Step n of 5 · about 3 minutes”.
- **The ending is an action, not a dead end.** The last step offers **Write your first page** when the person may write and **Back to Home** for everyone. Someone who may only read can take the whole tour and sees no write action.
- **The tour is a guide, not seeded data.** It adds no page to the person's space, sends no change, and asks for no setup. A real demo space can come later as its own change.
- **Routes, docs and tests follow.** The server's app-page list includes `/tour`; `docs/desktop.md` mentions the tour; the web, server and route tests cover the entry, the five steps, the ending and the read-only case.

## Capabilities

### New Capabilities

- `tour`: Home's Get started entry and the five-step, read-only walkthrough at `/tour`, including its ending for writers and readers.

### Modified Capabilities

None. The first-day promise in `open-without-setup` stays as it is; the tour is optional and adds nothing to it.

## Impact

- **Where:** `web/app` owns the tour component, its style, the Home card and the `/tour` part; `crates/server` adds `/tour` to the app's page list and the people-only text route; `docs/desktop.md` and `CHANGELOG.md` mention it. No new crate, dependency or import rule.
- **No contract, store or protocol change.** The tour reads nothing and writes nothing; it uses the existing app shell, `useNewPage` and `useGoing`.
- **Not in this change:** a seeded demo space or starter pages, templates, direct folder import, the one-sheet assistant setup, accounts or cloud, phone pairing, tracking whether a tour was seen, arrow-key navigation, and the version bump.
