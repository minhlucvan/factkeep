# Proposal

## Why

When many agents write to one library, someone must be able to ask what one agent wrote, or to check again what one model added. Today a version says what, when and why, but not who. Adding it after people have saved facts is much harder.

## What Changes

- Each commit names its writer: agent, model, session and person, as far as they are known. Every version shows it.
- A search can be narrowed to one writer.
- The command takes the writer from the environment, so an agent has nothing to type.
- In a vault the writer is in the message of the Git commit, where ordinary Git tools show it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `store`: every version says who wrote it
- `asking`: facts are found by their writer
- `command-line`: where the writer comes from
- `vault-store`: how Git holds the writer

## Impact

`contract` gains `Author`, and `Store::commit` one argument. All stores, `factkeep-app` and `factkeep` change. The SQLite file format goes to 2. No release has written format 1. Out of scope: proof of who someone is. That needs accounts, in 0.4.
