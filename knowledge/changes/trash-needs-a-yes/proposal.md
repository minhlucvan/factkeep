# An approved page stays until a person says yes

## Why

An agent can throw away a page that a person approved. The page is gone from the lists and from search at once, and Today asks about it only afterwards. Only policies hold on until the yes, and a mandate cannot be thrown away by an agent at all.

The lead of the release put this question to the owner on 30 December 2026: "Should an approved page stay in place until you say yes, when an agent wants to throw it away?" The owner's answer was "ok", as the lead passed it on.

## What Changes

- **An approved page stays.** If an agent throws it away, by any door, it stays in the lists, in search and at its address, with the same words. One line in Today asks whether it may go. With a yes it is in the trash. With a no it stays, and nothing waits any more.
- **A person who may not approve** gets the same as an agent. A person who may approve throws it away at once, as before.
- **A page without a yes** goes at once, for everybody, as before.
- **Coming back:** what a person put into the trash comes out of it by an agent only with a yes. What an agent put there comes back at once.
- **A folder with both kinds:** the approved pages wait, the others go, and the answer says which wait.
- **A person can say otherwise for a place.** With a mandate that also covers what people approved, agents throw away approved pages there at once, and a person can take that back. The wait is how a space begins, and no rule that people have to keep. The lead asked for this after words of the owner on the same day: people shape the space and how they work in it.

## Capabilities

### New Capabilities

- `approved-trash`: who may throw away an approved page, what stays until the yes, and what a yes and a no do

### Modified Capabilities

None that is archived. Two scenarios of changes that are still open say something else now, by the word of the owner above, and are changed where they stand:

- "An approved page goes to the trash" in `bring-a-team-into-a-space`. The page waits for a yes as before. New is that it is not in the trash until then.
- "An agent throws away what people approved" in `move-and-trash-a-place`. Before, a page went at once and only a policy held. Now each approved page holds.

## Impact

- **Shape:** `Artifact` has a new field `asks`, which is `trash` or `back`. Only the server writes it. An answer over HTTP and MCP says which pages wait. `docs/openapi.json` changes.
- **Older programs** cannot read a version that has `asks`. They read all others.
- **Where:** `crates/contract`, `crates/team`, `crates/server`, two lines in `crates/core` and `crates/sync`, and `web/app`.

## Not in this change

- **Moving** an approved page. Its rules stay as they are.
- **Mandates and kinds of pages.** An agent cannot throw them away at all, and that stays.
- **A page that only a mandate accepted.** No person said yes to it, so it goes at once, as before.
- **Whoever writes into the files of a vault** without the server. No program of ours is asked there.
