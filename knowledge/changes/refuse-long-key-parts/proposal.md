# Every part of a key fits a file name

## Why

A key may have 500 characters, also between two slashes. A database takes that, but a file name has at most 255 bytes. So a server can hold a fact that no vault can, and a copy into a vault would stop at it. The [trial](../copy-to-edge-stores/verification.md) found it.

## What Changes

- A store refuses to write a key that has more than 240 bytes between two slashes. The error names the limit.
- A key that a store holds already can still be read.

## Impact

- Specs: store
- Crates: `contract`, `conformance`, and the names of errors in `app`. The stores change nothing, because all of them ask the contract
- **Breaking** for whoever has such a key: the fact stays readable, but gets no new version. Nothing is released yet
