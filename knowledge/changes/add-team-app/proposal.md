# Proposal

## Why

A team of agents works on the server, and a person can only follow it with commands. They need to see what waits for them, answer it and approve it from any computer or phone, with nothing but their key.

## What Changes

- The server shows a web app to whoever signed in: a board, each task, artifacts, agents and what changed.
- What waits for a person comes first. A key that may approve answers, reopens, drops, approves, refuses and makes tasks. A key that may manage also makes and ends keys. Other keys only look.
- Artifacts open in the page of the [review app](../../specs/review-app/spec.md), which now shows two versions side by side.
- A decision made through the server counts because the server knows whose key wrote it. It needs no seal.
- The review app on a person's own computer stays. Both use the same code for artifacts.

## Capabilities

### New Capabilities

- `team-app`: what a person sees and does in the browser, what each role may do there, and what stored text can never do

### Modified Capabilities

- `review-app`: two versions side by side
- `asking`: lists leave out what Factkeep itself wrote below `sys/`, and keep what a person put there

## Impact

`crates/review` gives its answers without its own HTTP server, so `crates/server` can send them. `crates/server` gets the page and may use `crates/review`. No new outside crate, and nothing is loaded from another computer.

Out of scope: notifications, editing an artifact in the browser, several workspaces in one page, and accounts with a password.
