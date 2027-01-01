---
id: D-keys-live-in-a-sealed-vault
type: decision
date: 2027-01-01
status: active
title: Keys and values live once in a sealed vault of the server, and a saved secret is never shown again
---

# Keys and values live once in a sealed vault of the server, and a saved secret is never shown again

## Decision

The owner accepted this on 1 January 2027, with the change `secrets-models-and-profiles` (decisions V1, V2 and V11 of [the plan](../../docs/plans/secrets-models-and-profiles.md)).

- **One vault for one server.** Model providers (DeepSeek, Anthropic, OpenAI, OpenRouter or another compatible address), services (GitHub, Stripe, Slack, Notion, Postgres), general secrets and plain values stand in `vault.db` in the server folder, once for every space of that server.
- **Sealed at rest.** A secret is sealed with a key of 32 random bytes, and the key is not in the folder that a backup copies: the login Keychain item `dev.factkeep.vault` on a Mac, or a key file (`FACTKEEP_VAULT_KEY_FILE`, or `~/.config/factkeep/vault.key`, mode 600) elsewhere. `FACTKEEP_VAULT_KEY` names it for a test or an explicit server. Without the key the vault refuses clearly and the rest of the server keeps working.
- **A saved secret is never returned again.** No answer, log, refusal or server backup of the folder holds it in clear. Only a plain value is shown, and only to a person who may manage.
- **A person who looks after the space changes it, with their own key.** An agent cannot read the vault; a computer login and a writer do not change it.
- **The vault is the server's, not an account's yet.** Accounts, hosted models, billing, sync and a shared space vault wait for the cloud layer; the sealed file is ready for them.
- **The old way stays.** A `runner.toml` with `model`, `model_at` and a key in `env` keeps the key at that computer and calls its provider directly. It is the profile path that reads the vault. This changes the old `Where the key is` wording: a key given at a Mac for a legacy file still never reaches the server; with a profile it rests sealed in the vault and the computer gets only a profile token.

## Why

- The owner asked for a place to keep keys and values once, instead of repeating them for each agent and each space (V1, V2, V11).
- An agent with a shell can read its environment and its files. A key that an agent never holds is one it cannot print, log or send elsewhere.
- A backup is copied to other disks and computers. A key that is not in the copy cannot leak with it.
- A key changes in one place, and every route and profile that uses it takes the new one at the next call.

## What would reverse it

- A deployment or a customer requires that no key ever rests on the server. Then the vault moves to each computer's Keychain and the server keeps only references; the legacy `runner.toml` path already keeps keys there.
- The Keychain or key-file path proves unsafe or too fragile on a supported Mac, for example after a Keychain reset loses the key without a warning. Then a hardware-backed key or an explicit export of the key is added before the vault is used further.
- A shared vault for a team space is needed. Then the master key is scoped by space or account, and a person's own key wraps it, before any shared entry is kept.
