# Open Factkeep in a window of its own

## Why

Today a person types a command, leaves a terminal open and uses a tab of the browser. The owner asked on 29 December 2026 for a desktop app that does not feel slow, as Notion's does to many people.

**What we found: the window is not what makes an app slow.** We ran our app in the Mac's own web view and in Chrome, and both opened a page in about 39 ms. With the server 100 ms away, the same page took about 160 ms in both. So the plan is to keep the data near, and to hold a limit for speed. The numbers and sources are in [design.md](design.md).

## What Changes

- **An app for macOS,** made with Tauri 2. It shows the web app that we have, in the web view of the system. No second set of pages, and no browser packed into it.
- **The server is inside.** Opening the app starts `factkeep` on this computer. No terminal, no key to paste, no address.
- **Closing the window stops nothing.** Agents go on, and an icon in the menu bar shows that. Quitting stops the server, and says first which agents work.
- **What a tab cannot do:** a key that brings the window from anywhere, a notice when something waits for a yes, and choosing a folder in the system's own window.
- **Limits for speed that a check holds,** in the web view that people get.
- **A trial comes first.** If it fails, the same pages go into Electron.

This ends the sentence "The desktop app waits" in [[D-paste-first-manager-if-wanted]], if the owner accepts this plan. That note wanted to wait until people who tried the service miss an app.

## Capabilities

### New Capabilities

- `desktop-app`: the window, the server that it starts, signing in, what goes on without a window, and what a page may not do

### Modified Capabilities

None. The pages and the server keep what they promise.

## Impact

- **Owner of the change:** a new folder `desktop/`, with a Cargo workspace of its own. So `cargo build`, `cargo install` and the import rules of `crates/` do not get the packages of Tauri. It uses `factkeep` as a program and over HTTP, and no crate of ours
- **`crates/server` and `crates/cli`:** one way to sign in the window without a key in a page
- **Packages:** Tauri 2 and what it needs. **Nothing is downloaded before the owner says yes**
- **Money:** nothing for a build on one's own computer. To give it to others, an Apple developer account costs 99 USD a year

## Not in this change

- Work without a connection, and a copy of a team's pages on the disk. It is the next step for teams, and needs a decision first: see the design
- Windows and Linux. Nobody has used Factkeep there yet
- Pages drawn by the system in place of the web app
- Publishing, updates over the network, and an app for phones
