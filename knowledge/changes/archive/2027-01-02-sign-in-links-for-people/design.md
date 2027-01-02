# Design

## Context

The first-day change (`open-without-setup`, revised for C1) already replaced the key page at `/sign-in` with a fallback page that has no fields. Its hidden form posts `key` to `/sign-in`, and `/begin.js` reads the secret behind `#` and submits it. `/v1/do/key.add` (and `/api/keys/add`) still returns `secret` once. This change makes the screens that hand a person a way in use that link instead of showing the secret as a key, and removes the key entry from the space menu; no server route changes.

## Goals / Non-Goals

**Goals:**
- A person never sees, types or copies a Factkeep key to get in; they open a sign-in link the owner sends.
- One shape for a sign-in link and its words, used by Invite a person and by Logins and keys.
- A key for an agent or a computer stays a key shown once, because a program types it.

**Non-Goals:**
- A new link format, lifetime, single-use rule or server route. The link carries the existing key behind `#`; the key's lifetime and end behaviour are unchanged.
- Account sign-in, email, passkeys, cloud, or a change to `factkeep login` and machine keys.
- Changing the developer-owned model provider key dialog (C6).

## Decisions

### A sign-in link is the origin, `/sign-in#`, and the person's secret

The link is `location.origin + '/sign-in#' + secret`. The secret stands behind `#`, so a browser sends it to no server on the way, and the fallback page's script sends it on in the hidden form. The server keeps making the same key and returning `secret` once; the web app knows its own origin.

**Rejected:** a new server field with a ready-made link or a new link token. It would add a contract and server state for no behaviour change. **Reversible if:** another client needs the link, links must outlive keys or be single-use in a way keys are not, or accounts arrive and links become email sign-in.

### One `SignInLink` part and one set of words

`web/design/sign-in-link.ts` holds the link shape and the words, and `web/design/sign-in-link.tsx` shows the readonly link, **Copy link**, a status line and **Done**. Invite a person and Logins and keys both use it. The component selects the field when the browser refuses the clipboard, as `Secret` does for a key.

**Rejected:** adding a prefix option to `Secret` and reusing it. A key and a link are different things a person reads and sends; a single component would let a caller print the raw secret as a key on a person's path. `Secret` stays for agent keys. **Reversible if:** the two views need to share styling or behaviour that outweighs the wording difference.

### In Logins and keys, the name decides: `people/…` is a link, `agents/…` is a key

A made key for a person (`people/…`) is shown as a sign-in link; a made key for an agent or computer (`agents/…`) keeps `Secret`. The branch is on `isAgent(name)`, so the form still makes both, and the helper `madeKeyWords` owns the heading and description. The form's description says so.

**Rejected:** removing the person case from Make a key and pointing people at Members only. The owner asked for a sign-in link for a person from Logins and keys as well; a manager may need a second link later without inviting again. **Reversible if:** the owner wants one place only.

### The space menu drops the key entry, without adding a second invite entry

`Add one with a key` opened `/sign-in`, which is now a fallback page for a signed-out browser and no longer a way to add a space. It is removed. A manager keeps **Invite a person** and **New space**; a person gets in by the link the owner sends. The menu groups are a pure `accountGroups` function, and empty groups are left out.

**Rejected:** renaming it to “Add a person” and pointing it at `/sign-in`. The page now asks for a link; sending a manager there would show them a fallback and not a link. **Reversible if:** the owner wants another invite entry in the menu; it should open the invite window and make a link.

### No new server scenario; the existing sign-in requirements say no key is shown

The server spec's “People sign in with their key” and “Only people sign in to the page” now say the sign-in page shows no field for a key and asks for a sign-in link. The tests that already check that page are the first-day test in `people.rs` and the agent-page test in `logins.rs`; the modified team-app “Someone is not signed in” scenario gains a check in `app.rs` that a stranger gets the fieldless fallback page. The new web requirements are covered by vitest tests marked with their scenario names and, for the full dialog behaviour, by the ignored browser walk in `walk/agents.rs`.

**Rejected:** a new server route or a new scenario for a link's lifetime. No server behaviour changes here. **Reversible if:** the link stops being built from the existing key.

## Risks / Trade-offs

- **The link contains the key behind `#`.** [A manager pastes the link somewhere public] → the words say to send it in private, and the link is shown once in a held window. Existing keys already had this exposure; the link adds no new secret. The fragment is not sent to the server or written to its log; after the hidden form posts and the server redirects to `/home`, the fragment is gone from the address bar.
- **Clipboard permission can fail.** [The browser refuses `writeText`] → the link is selected and a status line says to copy it yourself, as `Secret` does.
- **An old key already handed to a person keeps working.** [No migration] → existing keys and sessions stay valid; the owner can end a key in Logins and keys as before. The owner can send a sign-in link instead from now on.
- **A test that only renders the helper could miss a screen that prints the raw secret.** [Regression] → the logins test renders the `MadeKey` branch for `people/ana` and for `agents/writer`; the invite test renders `SignInLink`; the walk checks the real Invite window shows a link and no key remains after it closes.

## Migration Plan

No data migration. The web bundle is rebuilt with `cargo xtask app`; an older web bundle with a newer server still works, because no server route changed. Rollback is reverting the web files and the walks; keys and sessions are untouched.
