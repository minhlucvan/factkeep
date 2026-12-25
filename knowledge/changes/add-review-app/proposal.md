# Proposal

## Why

A person cannot check what agents make by reading stored JSON. They need to open a work, point at a number, see where it came from and say yes or no, in under a minute.

## What Changes

- `crates/review` is a small web app over any store. A person starts it on their own computer and opens the link it gives.
- It lists what waits for them, shows a work with what changed since they last decided, and shows the source, version and dates behind each cited number.
- They comment on a passage or a cell, approve or refuse. Agents read the result as facts.
- Their decisions are sealed, so a record that an agent wrote itself does not count as an approval.

## Capabilities

### New Capabilities

- `review-app`: what the person can see and do, who can reach the app, and what stored text can never do in it

### Modified Capabilities

None.

## Impact

- A new crate, `factkeep-review`, with its own import rule. It uses the contract, the core and seven outside crates, listed with their licences in `design.md`.
- The command line starts it. `design.md` says what to call. This change does not edit the command line.

Out of scope:

- Hosting, sign-in, several people, and use from another computer.
- Editing a work or a fact in the browser.
- Running scripts inside agent-made pages.
- Proof that a human pressed the button. `design.md` says what can and cannot be shown.
