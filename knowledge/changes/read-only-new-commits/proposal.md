# An open vault reads only what is new

## Why

After each commit a vault store read the whole Git log again and built every version again. One commit took about 65 ms with a short history and 320 ms after 10,000 commits. A copy of a ledger writes thousands of commits in a row, so it would need hours. The [trial](../copy-to-edge-stores/verification.md) measured it.

## What Changes

- A store that stays open reads only the commits since the last one it knows, its own and those of people.
- If the history was rewritten, or anything else does not fit, it reads everything again.

## Impact

- Specs: vault-store
- Crates: `store-vault`. No change of the contract
- A command that opens the store for one question reads everything, as before
