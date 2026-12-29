---
id: D-a-space-is-code-underneath
type: decision
date: 2026-12-29
status: proposed
title: A space is a set of files that agents can program, and people see an app
---

# A space is a set of files that agents can program, and people see an app

## Decision

Proposed on 29 December 2026, after the owner asked for it the same day: "the space are code first … but in user respective it is notion, under the hood it is obsidian + code engine + agents". Nothing of it is built.

**A space stands on two things, and everything else is made of them.**

1. **Data:** kinds of pages, their properties, how they lead to each other, what is worked out, and what is not allowed.
2. **Views:** what is read from the data, how it looks, and what can be done with it.

| People see | Underneath |
| --- | --- |
| A page | A Markdown file with properties |
| A kind, under Company | A folder in `types` with `kind.toml` |
| A block, a board, a chart, an app | A folder in `views` with `view.toml` |
| What a kind does, and a mandate | Rules in files |
| "Sort these by what runs out first" | Ten lines of JavaScript, run in a box that reaches nothing |

- **All of it is versioned together.** One change can hold a kind, its views, its rules and its logic. It is tried first, read by a person as one thing, and taken back as one thing.
- **The ledger stays the truth, and the files are a door to it.** A folder or a Git repository holds a copy that can be edited. What comes back is a suggestion like any other. This follows [[D-files-are-a-surface]] and [[D-the-core-is-a-ledger]].
- **People never need the files.** All that can be said in a file can be seen in the app, and what people do most can be changed there.
- **What can be said as data is not written as code.** The order is: a setting, a condition, a sum, a formula, a script. The first that is enough is used.
- **HTML and JavaScript run if a person trusts them,** at their own risk, for one version, and always apart from the login and the app. The owner asked for this on 29 December 2026.
- **New logic does nothing before a yes,** or a mandate that a person gave. A mandate never covers a script that decides ([[D-scripts-in-a-box]]).

## Why

- Agents are good at files, versions and tests. People are good at saying what they want and looking at what they got. Each gets their own side of the same thing.
- A company differs from the next in its data and its screens. If both are data, no company waits for us to add a feature, and we do not grow a feature for each.
- Notion runs code of its customers [on its own servers](https://www.notion.com/blog/introducing-developer-platform), beside the pages. [Frappe](https://docs.frappe.io/framework-git) shows that a whole business program can stand on described data in files. [Obsidian Bases](https://obsidian.md/help/bases/syntax) shows that a view can be a small text file.

## What would reverse it

- Of ten real screens that people ask for, fewer than six can be made without a script. Then the views are too weak, and we look at them again before any app is built.
- People have to open a file to understand or change what they see.
- An agent needs more than three tries, on average, to make a view that passes the checks.
- Somebody sees through a view what they may not read. Then views are switched off until it is mended.
