# Proposal

## Why

A note that names its sources as links loses its warning too easily. If a price changes, and someone then corrects one word in the note that was built on it, the note counts as built on the new price, although nobody looked at it. Telling people about exactly this is what Factkeep is for. The owner asked on 25 December 2026 to correct it before 0.1.

## What Changes

- A link keeps the version it stood for until the value of the note changes, or someone says that they looked again.
- Saying so is what `factkeep link` already does. By hand, a person writes the version, such as `price/hosting@4`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `vault-store`: when a link moves to a newer version of its source

## Impact

Only `factkeep-store-vault`. Notes that are read again can show warnings that were hidden before. No note and no commit changes. Out of scope: other stores, which hold exact versions already.
