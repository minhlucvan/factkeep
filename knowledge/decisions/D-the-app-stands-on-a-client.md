---
id: D-the-app-stands-on-a-client
type: decision
date: 2026-12-27
status: proposed
title: The app stands on a client, and is built with React
---

# The app stands on a client, and is built with React

## Decision

The owner accepted the architecture on 27 December 2026. It becomes active when the trial in `build-the-app-on-a-client` holds.

- The browser part has four folders with one direction. What asks and remembers knows nothing of what draws.
- What draws uses React, Base UI and the core of Tiptap. What asks and what works out a view use no package.
- The built app is in the repository. Nobody needs Node to build or install the program.
- The safety rules for scripts and styles stay as strict as they are. A package that needs an exception is not used in that way.

This ends "no framework and no build step", which the first two versions of the app were made with.

## Why

- Twelve scripts asked and drew in the same functions, so every new look touched what the app does.
- Menus, lists and an editor that work by keyboard and for blind people are the hard part, and the good free ones are made for React.
- One client for the app and for other programs cannot fall behind.

## What would reverse it

The trial fails on safety, or a package that we need asks for a weaker rule. Then the parts that draw are chosen again, and the client and the views stay.
