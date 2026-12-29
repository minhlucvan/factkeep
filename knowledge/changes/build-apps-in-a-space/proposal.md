# Small apps in a space, with logic and buttons

## Why

A view shows. Work also needs doing: sell 20 g and the stock goes down, send an order only if it is under 500, sort by what runs out first. Today that is another program beside Factkeep, with a copy of the data, its own login and no history.

The owner asked on 29 December 2026 to "even able to build apps on our system (blocks, pages, apps), with mandate, behavior, trigger, validator, schematics". This is the third step, after [make-views](../make-views/proposal.md) and [keep-a-space-as-code](../keep-a-space-as-code/proposal.md).

## What Changes

- **Logic:** a small script that gets rows and gives rows, or checks a value and says yes or no. It runs in the box of [run-scripts-in-a-box](../run-scripts-in-a-box/proposal.md) and reaches nothing.
- **Checks of a kind that look at more than one value,** such as "the end is not before the beginning", as a formula, or as a script if that is not enough.
- **Actions:** a named change that a button does, such as "Sell". It says beforehand what it may change. The person who presses it does it, with their own rights.
- **Rules can do an action,** not only make a task. Only within a mandate.
- **Apps:** pages of views with actions, which open alone. They use the login, the rights, the history and the data of the space.
- **Every script and action has cases** that run before each yes.

## Capabilities

### New Capabilities

- `space-logic`: scripts of a space, where they are used, their cases and limits
- `view-actions`: what a button may do, in whose name, and how it is undone
- `space-apps`: several screens that open as one

### Modified Capabilities

`kind-actions` gets one more thing that a rule can do. This is written as a change of that spec once it is in `knowledge/specs`.

## Impact

- **Needs** the box in the server: `crates/script` and `crates/script-inside`, which that change describes. Its first trial stands on a branch.
- **Who owns it:** the shapes in `crates/contract`, what an action may do in `crates/core`, doing it in `crates/app`, the buttons and screens in `web/`.
- **One promise changes:** a rule of a kind "makes a task or tells someone, and changes no page". With a mandate it may then change what the mandate names. The owner decides this with the go.

## Not in this change

- **Reaching the outside,** such as sending mail or calling a service. That stays with plugins and their runner.
- **Keys.** They wait for the secrets vault.
- **HTML and JavaScript in the browser:** [run-html-you-trust](../run-html-you-trust/proposal.md). A screen of an app can be made of it.
- **An app for people without a login,** and an app store.
