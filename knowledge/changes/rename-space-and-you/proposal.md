# Rename the space and the person in Settings

## Why

The owner's C1 first day makes the first space “My space” with its person “You” from the one-time link. The plan (line 57 and D1) says both names are changed later in **Settings → Space → Name** and **Settings → Your account → Name**, but in 0.5 both stand read-only: there is no action of the server and no Edit control in the app. The mockup's note for C1 makes those two Edit controls the small new addition. A person who wants their own name, or a space called something other than “My space”, has nowhere to change it.

## What Changes

- **The space has a new title.** A person who may manage the space changes it in **Settings → Space → Name** with a small **Edit** control: a small field with **Save** and **Cancel**, and a plain refusal beside it. The server validates the title exactly as the first space's title is validated and updates `spaces.title`.
- **A person has a new own name.** A person changes what others see in **Settings → You → Your account → Name** with the same small **Edit** control. The server turns the typed name into `people/<slug>` with the same rule as the first person (`space::person`), refuses a name that another key in the workspace already has, and changes every key of that person, the owner that each agent names, and what the person keeps at hand, puts aside, has seen or was last heard from and takes for a day — all in one transaction. Only the person's own key does this: an agent or the login of a computer is refused.
- **Nothing that was written is rewritten.** Key ids stay the same, so a signed-in browser and a key go on working after a rename. Facts written before the rename keep the author name that stood on them, and history shows that old name; a task that names the old name (its `for` or its asker) keeps it too, so it leaves My tasks until it is given again.
- **The two names refresh without a reload.** After a save the app sends the action, asks again for the spaces, members, agents and logins, and asks `/v1/me` again so the side list, space menu and greeting show the new name at once.
- **The first person reads as “You”.** Where the reader's own name is shown, the default `people/you` stands as **You** and its avatar as **Y**, instead of the raw name of the key. `nameOf` and its rule for other people stay as they are.

## Capabilities

### New Capabilities

None. The server and the web app already own names and Settings; the change adds requirements to both.

### Modified Capabilities

- `server`: a space and a person can be renamed, with the rules for who may, what a rename moves, what it keeps and what it refuses.
- `team-app`: **Settings → Space → Name** and **Settings → You → Your account → Name** have small Edit controls that save and refresh the names without a reload, and a refusal stands beside the field in plain words.

## Impact

- **Server:** a new action module `crates/server/src/api/actions/rename.rs`; two actions in `crates/server/src/keys.rs`; the first-space rules in `crates/server/src/space.rs` become shared; one new fixed rule `OnlyPeople::RenameSpace` in `crates/core/src/fixed.rs` so the refusal and the list for people name it; two route lines in `crates/server/src/api/table.rs` and `docs/openapi.json`.
- **Web:** `web/app/settings/rename.tsx` and `web/app/settings/index.tsx`; `Space.refreshMe()` in `web/client/space.ts`; `ownName` in `web/app/words.ts`, used where the reader's own name is shown (Settings, the side list, Home's greeting, the Members list and the sign-in message).
- **No new crate, contract type, key format or schema step.** No store change: the facts keep their author name and all records that the rename moves are the server's own key and UI-state tables.
- **Out of scope:** renaming other people, renaming an agent or its key, changing a key's role or lifetime, changing the author on old facts, accounts, and a Settings look beyond the two names.
