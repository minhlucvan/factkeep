# The frame around every page is easy to use

## Why

The owner found 0.1 "very anti human and hard to use". A folder could not be moved or thrown away in the app, a right click did nothing, half of the menu of the space led to old screens, and two entries at the side had an "and" in their name that said nothing. The owner approved a design for all of it on 29 December 2026.

## What Changes

- **The side list:** its head and its foot stay, and only the list between them moves. Each row has one menu, with the three dots and with a right click, for pages and for folders.
- **You at the foot:** settings, light or dark, the keys to know, and the way out.
- **Settings** are one window with a part for this person and one for the space.
- **Short names:** Policies, Mandates and Members, each with a page of its own.
- **Later in this change:** Find with commands, several open tabs, Invite, plugins, Today, Tasks and the journal in human words.

## Capabilities

### New Capabilities

- `web-frame`: what stands around every page of the web app

### Modified Capabilities

None.

## Impact

- **Where:** `web/design`, `web/app/frame`, `web/app/settings`, `web/app/trust`, `web/app/today`, `web/app/tasks`, `web/app/journal`.
- **Server:** the actions of the change `move-and-trash-a-place`.
- **Size:** the settings load only when someone opens them.
