# Sign-in links for people

## Why

The owner's comment C7: a sign-in that asks for a key is anti-human, because a person does not know where to get one. In 0.5 keys still pass between people: the space menu offers “Add one with a key”, an invitation shows the owner a `fk_…` secret to hand over, and “Make a key” in Logins and keys shows a person's secret as a key. C8 adds that there is no cloud or account sign-in in this fix. A person should enter by opening a link the owner sends, and keys should stay with machines and agents.

## What Changes

- **Inviting a person makes a sign-in link.** After the name, the window shows the link `{origin}/sign-in#<secret>` with **Copy link**. It never shows the raw key. Its heading and words say sign-in link, that it is sent privately, that opening it signs the person in, and that nobody can see it again.
- **The space menu loses “Add one with a key”.** A manager keeps **Invite a person** and **New space**; a person gets in by opening the link the owner sent.
- **“Make a key” in Logins and keys shows a person a sign-in link.** For a name below `people/`, the window shows the link with **Copy link** instead of the raw secret. A key for an agent or a computer stays a key, shown once, because a program types it.
- **The sign-in page asks for no key.** It is the fieldless fallback page owned by the first-day change: it says the browser is not signed in and asks the person to open or ask for the sign-in link the space's owner sent. Opening a link signs that browser in; an agent's key or a computer's login still gets no cookie.
- **No account sign-in is added (C8).** Email one-time link/passcode and passkeys wait for accounts and cloud. The only key a person types is the model provider's key for built-in AI, which belongs to the one-click setup change.

## Capabilities

### New Capabilities

None. The sign-in link and the invitation use the existing server and web app.

### Modified Capabilities

- `server`: a person signs in with the own key of a person sent as a sign-in link; the sign-in page shows no field for a key; only a person signs in to the page.
- `team-app`: a browser that is not signed in is asked for a sign-in link; invitations and Logins and keys give a person a sign-in link with a copy action; a key for an agent or a computer stays a key; the space menu has no key entry for a person.

## Impact

- **Where:** `web/app/settings/invite.tsx`, `web/app/frame/account.tsx`, `web/app/logins/index.tsx`, a shared sign-in link part under `web/design/`, web tests under `web/app/`, ignored browser walks under `crates/cli/tests/server/walk/`, and one assertion in `crates/cli/tests/server/app.rs`. The lead updates `docs/people.md`, `docs/settings.md` and `docs/server.md`.
- **No new crate, contract type or import rule.** No new server route, key format or store change. The link carries the key the server already makes behind `#`, so no server log receives it.
- **Out of scope:** account sign-in (email one-time link or passcode, passkey), cloud, a change to key lifetime or single use in the browser, `factkeep login` and machine keys, and the model provider's key for built-in AI.
