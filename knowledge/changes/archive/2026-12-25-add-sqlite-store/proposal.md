# Proposal

## Why

The memory store forgets everything when the program ends. Agents need facts that survive a restart and a crash, that several programs can share on one computer, and that need no server. One SQLite file gives all three.

## What Changes

- `SqliteStore::open(path, clock)` keeps every version in one file and passes the shared store suite.
- What it says is committed survives a crash. A commit cut short leaves nothing behind.
- Several programs, and several handles in one program, can use the file at the same time.
- It refuses a file that is not a Factkeep store or that a newer Factkeep wrote, and leaves that file as it was.
- The file itself refuses changes to history, whichever tool makes them.

## Capabilities

### New Capabilities

- `sqlite-store`: what a store in one SQLite file promises beyond the shared `store` behaviour

### Modified Capabilities

None.

## Impact

- `factkeep-store-sqlite` owns the whole change. The contract and the import rules stay as they are.
- That crate turns on exact number reading in `serde_json` (`float_roundtrip`). Cargo then applies it to every crate built with it.

Out of scope:

- Upgrading old files: there is only one file format so far.
- Accounts: use one file per account.
- Files on a network drive, and encryption.
- Thinning old versions, and a command to back up or repair a file.
