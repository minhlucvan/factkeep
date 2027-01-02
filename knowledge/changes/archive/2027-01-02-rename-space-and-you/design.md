# Design

## Context

The first day of C1 makes a space named “My space” whose person is `people/you`, and the plan says both names can be changed later in Settings. The server keeps a space's title in the `spaces` table of the keys file, and a person is only the `name` on their keys: the id of a key is what a session and a request use, and facts store the author name that stood on them. Everything that is kept for one person alone (`heard`, `seen`, `favourites`, `aside`, `task_days`) and every login of an agent points at that name. So a rename has to move those rows and no others.

## Goals / Non-Goals

**Goals:**
- A manager can rename the space, and any person can rename themselves, in Settings without a reload.
- The two rules for names are the same as the first day's: `space::title` and `space::person`.
- A rename moves every current reference to that name in one step; sessions and keys go on working; history keeps the old author.
- A taken name and a name that does not fit are refused in plain words.

**Non-Goals:**
- Renaming someone else, a key of an agent, a workspace membership fact, or the author on facts that were already written.
- Merging two people who already have keys, or reusing the name of a person whose key ended.
- Accounts, sign-in changes, or moving the names anywhere other than the two Settings parts.

## Decisions

### Two actions: `space.rename` and `person.rename`

Two actions in a new `crates/server/src/api/actions/rename.rs`: `POST /v1/do/space.rename` and `POST /v1/do/person.rename`, both taking `{ "name": "…" }` and answering with the commit link of any action. The space route needs the role `manage` and names the new fixed rule `OnlyPeople::RenameSpace`; the person route needs `read` and refuses a key that is not the own key of a person, as favourites does. The handler validates with `space::title` / `space::person` before touching the keys file.

**Rejected:** one action with a `kind` field, or reusing `space.add` / `key.*`. Two actions name what they change and follow the table's role rule: renaming the space is a manager's act, renaming yourself is a person's own. **Reversible if:** another client needs to rename both in one request.

### A rename moves names in the keys file in one transaction, and never rewrites a fact

`Keys::rename_space` updates `spaces.title` (and adds a `spaces` row for a workspace made by hand, so it has a title too). `Keys::rename_person` locks the keys file with `IMMEDIATE`, re-reads the caller's key by id, refuses an ended key or a key that is not a person's own, refuses a target name that any key in the workspace already has (including ended keys and the caller's own other keys), and then in one transaction updates: `keys.name` for all keys of the person (own keys and computer logins), `keys.owner` for every login that names them (agent keys and computer logins), and the `name` column of `heard`, `seen`, `favourites`, `aside` and `task_days` in that workspace. Key ids, hashes, roles, ends, parents and computers are untouched. Facts in the store are not touched at all, so a page version or a decision keeps the author name that was on it.

**Rejected:** renaming only the key that asked, or storing a display name beside the key. One person has several keys and their agents and favourite pages are keyed by the same name; a display name would be a second source of truth that every read would have to merge. **Rejected:** rewriting facts' authors. Facts are stored versions that are never overwritten, and a past author is who wrote it then. **Reversible if:** history should show the current name — then reads would map old names to the person, not history be rewritten.

### A taken name is refused; the same name is a quiet success

Because keys are never deleted, a name that ever had a key in the workspace is taken, even if that key ended. Refusing it keeps two people from merging their kept pages, aside items or tasks by a rename. Renaming to the name one already has (or to a name whose slug is the same) changes nothing and answers success, so a retry after a network error is safe. Another workspace's name is not taken here. A new name is moved only when no key in this workspace has it, so the primary keys of the UI-state tables cannot collide.

**Rejected:** allowing the name of an ended key, or merging rows on a collision. That can silently give one person another's favourites or tasks, and would need a merge rule for every table. **Reversible if:** a command to release a name is added; then a rename could take it.

### The space's title for a workspace made by hand is written on first rename

A workspace added with `factkeep server workspace add` has no `spaces` row and answers with its folder name. Renaming it inserts a row with `root` set to its own address so that the new title is kept like any other; a folder with no `spaces` row is unchanged until then, and `first_person` still looks at rows in creation order.

**Rejected:** refusing a rename for a hand-made workspace, or renaming only rows that exist (which would answer success and change nothing visible). **Reversible if:** hand-made workspaces are no longer listed for rename.

### One new fixed rule for the space's title

Every action that needs the role `manage` or `approve` names a fixed rule, so that the list of what always needs a person and the refusal use the same words. Renaming the space is something only a person who looks after it does, so `OnlyPeople::RenameSpace` is added to `crates/core/src/fixed.rs` with the words “renaming the space” and `Person::Manages`. Renaming your own name is like keeping a favourite: the route needs `read`, and the handler refuses a key that is not a person's own with a plain 403; it is not added to the fixed rules because an agent's key can never change a name and the route's role is not enough to be listed as a rule for people.

**Rejected:** reusing `OnlyPeople::MakeSpace` for the space title (the refusal would say “making another space”), and listing the person rename under the fixed rules (an agent or a computer login is refused by its key kind, not by a higher role). **Reversible if:** the same rule is wanted for both names, or the list for people should name the person's rename too.

### The web edits a name in place and asks the space to refresh itself

`web/app/settings/rename.tsx` holds `NameSetting` (a `Setting` that shows the name with an **Edit** button, and a small field with **Save** and **Cancel** while editing, with the refusal beside it in plain words) and `saveName`, which sends the action, re-asks the questions that show a name (`SPACES`, `MEMBERS`, `AGENTS`, `AT_WORK`, `LOGINS`) through `Space.act`, and then calls a new `Space.refreshMe()` that gets `/v1/me`, stores it and tells the space's watchers to draw again. That redraws the side list, the space menu and the greeting without loading the page. `Settings` passes the space title to one `NameSetting` and `ownName(me.name)` to the other, and the Members row for the reader uses `ownName` too.

**Rejected:** `location.reload()` after a save, and updating only the Settings row's local state. A reload loses what is typed and breaks the calm frame; local state would leave the side list and greeting with the old name. **Rejected:** changing `nameOf('people/you')` to “You”. Other people must not be called “you” in their lists; `ownName` is used only where the reader's own name is shown and `nameOf` and its test stay as they are. **Reversible if:** the greeting and side list move into an answer that carries the name, or people's own name should read “You” everywhere.

### No new schema step and no migration

All tables that the rename moves exist already (`keys` and the keys file's `spaces`, `heard`, `seen`, `favourites`, `aside`, `task_days` are in the current `STEPS`); `spaces.title` is already there from step 4. A server of 0.5 that has not been renamed keeps working with an older web bundle; an older server refuses the two actions with `unknown_name`, which the app shows as “This server cannot do that yet.”

## Risks / Trade-offs

- **A name is taken for ever in a workspace** because keys are never deleted. [A person wants a name that an ended key had] → the refusal names the taken name and says to choose another; an owner can still make a new key for that name by hand. The alternative was merging another person's kept state.
- **Facts that name the old name keep it.** [A page written before a rename, or a task assigned before it] → the author of an old version is who wrote it then, and a task's `for` or `asked_by` is not rewritten either, because facts are stored versions that are never overwritten. The person's current name is on their keys, members, logins and what they keep; a task that names the old name stays with the old name and leaves My tasks until it is given again. The design note says so, so no one takes it for a bug; moving live task assignments would need a new version of each task and a rule about what counts as an author.
- **A rename happens while another request runs.** [A request with the old name is in flight] → the transaction takes the keys file's write lock, and the next request with the same key id sees the new name; a key that ended meanwhile makes no rename. The state rows move once; a second rename with the old name from another tab is a quiet no-op because the key id is read again.
- **A hand-made workspace's first rename creates a `spaces` row.** [The folder has no `spaces` row yet] → its title then lives like any other, and the folder is the root of spaces made from it afterwards. Nothing moves for a folder that is never renamed.

## Migration Plan

No data migration and no new format step. An older web bundle with the new server keeps its two read-only names until it is rebuilt with the app bundle; an older server with the new bundle refuses the two actions, and the refusal shows beside the field. Rollback is reverting the web files, the two route entries, the action module, the keys methods and the fixed rule; the key and state rows that were already renamed stay with their new names and keep their ids.
