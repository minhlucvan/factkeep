# Design

## The shapes

| Action | Asks | Gives |
| --- | --- | --- |
| `POST /v1/do/place.move` | `key`, `to` | `moved`: each page at its new address; `needs_yes`: keys whose yes does not count there; `tasks`: open tasks whose place stays behind; `mandates_new` and `mandates_gone`; `files` of a folder outside that go along; `stayed`: pages that came meanwhile |
| `POST /v1/do/place.trash` | `key` | `pages`: each page that went, at its new version |
| `POST /v1/do/place.restore` | `pages`, as `place.trash` gave them | `pages`: each at its new version |

## Decisions

1. **`to` is the whole new address,** not the folder. So a rename is the same action, and the app asks for another address if one is taken, as it does for a new page.
2. **Nothing may stand at or below `to`,** also not in the trash. Otherwise the way back would take pages along that were there before.
3. **The way back is the same action** with the two addresses the other way round. An older address of a page is free for this page.
4. **`place.restore` names pages and versions.** A folder can hold pages that were in the trash before, and those stay there. If one of them changed meanwhile, nothing comes back, and the answer names it.
5. **At most 500 pages at once.** All of them are one commit, and more would hold up everybody else who writes.
6. **Values that are no pages stay where they are** when a place goes to the trash. The trash knows only pages.
7. **What names the place follows, or the answer names it.** Comments, decisions, the views of a folder and the inputs of a task go along, as with every other move. A folder among the favourites follows in the same way as after a move by the command line. The place of a task does not follow, because it says where the work may write, so `tasks` names the open ones. A place that a folder outside brings goes by the rule of `factkeep mv`: a move that a file cannot follow is refused, and `files` names those that go along. **Not told yet:** a plugin gets the pages below the places that a person approved, so a page that leaves such a place does not reach it any more.
8. **No move changes what a mandate covers.** Its place is what its giver said yes to. But pages come under another mandate or leave one, and that changes what agents may do with them. The answer names both, also if the person may not approve. A person who may write can still move an open page to where a mandate works. An agent cannot, since [let-admin-prepare-and-move](../let-admin-prepare-and-move/proposal.md).
9. **The rights are those of one page.** Moving goes by the rules of every move, and the trash by those of every new version: a lock or a refusal for one page keeps all of them. An agent that throws away a policy or an approved page writes a version that waits, and the approved one holds until a person says yes. A mandate it cannot throw away at all, so a folder with one in it stays as a whole.
10. **The places that Factkeep works by stay:** `handbook`, `policies`, `mandates`, `types` and `agents`, each only as a whole and only at the top. Nothing takes their address either.
11. **Someone writes into the folder meanwhile.** The commit names each page that it moves, so a change of one of them stops it. A new page is not among them and stays at the old address, and `stayed` names it. We do not move it in a second commit, because that one could be refused, and then half of the folder would be gone.
12. **Moving takes more along than the trash.** Moving takes all below the address, also what is in the trash and values that are no pages, because their address is what changes. The trash takes only pages that a list shows. The views of the folder and its values stay where they are, no list shows a folder that holds only those, and they are there again when a page comes back. The answer names the pages, and the app says how many went.
