# Design

## The shapes

| Action | Asks | Gives |
| --- | --- | --- |
| `POST /v1/do/place.move` | `key`, `to` | `moved`: each page at its new address; `needs_yes`: keys whose yes does not count there |
| `POST /v1/do/place.trash` | `key` | `pages`: each page that went, at its new version |
| `POST /v1/do/place.restore` | `pages`, as `place.trash` gave them | `pages`: each at its new version |

## Decisions

1. **`to` is the whole new address,** not the folder. So a rename is the same action, and the app asks for another address if one is taken, as it does for a new page.
2. **Nothing may stand at or below `to`,** also not in the trash. Otherwise the way back would take pages along that were there before.
3. **The way back is the same action** with the two addresses the other way round. An older address of a page is free for this page.
4. **`place.restore` names pages and versions.** A folder can hold pages that were in the trash before, and those stay there. If one of them changed meanwhile, nothing comes back, and the answer names it.
5. **At most 500 pages at once.** All of them are one commit, and more would hold up everybody else who writes.
6. **Values that are no pages stay where they are** when a place goes to the trash. The trash knows only pages.
