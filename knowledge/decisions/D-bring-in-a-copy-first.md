---
id: D-bring-in-a-copy-first
type: decision
date: 2027-01-01
status: proposed
title: Bring notes in as a reviewed copy before the app keeps a folder in step
---

# Bring notes in as a reviewed copy before the app keeps a folder in step

## Decision

The first app-owned folder import is a copy at `/bring-in`: the system folder picker, a review of the Markdown note names, names that may be private left unticked, and one press that saves ordinary pages under a folder named after the source. It asks for no agent, key, folder rule or approval, and never changes the chosen folder. Two-way sync stays on `factkeep folder` for now; the app does not offer a “Keep in step” option yet.

## Why

- The existing sync is owned by a keeper login and a folder rule that a person approves. That is the agent gate the first day is removing. An import should not need a model, a key or a consent page to bring a note in.
- The browser's folder picker reads the chosen files directly. No desktop command is exposed to a page, and no server endpoint is allowed to read an arbitrary local path. Both would weaken the app's security promise more than a copy is worth.
- A reviewed copy is useful on its own and tells the truth: the folder is left as it was, and later edits there do not come across. The page says so before the press and after it.
- The same review screen fits the first day and every day: a second card in a new space's Get started, a quiet link under the pages on an everyday Home, and Settings → Space when Home is busy.

## What would reverse it

- People need changes made in the folder to keep coming in without a terminal. Then build an app-owned sync process, keep the same reviewed names, and offer **Keep this folder in step** beside **Bring in a copy**.
- Folders over 500 notes or attachments become the normal case. Then raise the limit through a background job and import non-Markdown files with their own storage and preview rules.
- The browser's folder picker proves unreliable on a platform people use. Then add a native picker with a narrow, audited bridge that does not let a page read arbitrary paths.
