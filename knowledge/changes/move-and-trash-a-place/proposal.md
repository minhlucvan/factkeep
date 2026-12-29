# A page moves, and a folder goes to the trash, with one press

## Why

In 0.1 a person can move a page only with the command `factkeep mv`. The three dots of a folder answer "There is no text here that could go to the trash", and a page goes to the trash alone, while all that lies in it stays. The owner found the app "very anti human and hard to use", and approved a design on 29 December 2026 in which each row at the side has "Move to" and "Move to the trash".

## What Changes

- **Moving:** one action moves a page or a folder with all that lies below it, with its comments, its decisions and its views. Each page keeps its versions, and links lead to it as before.
- **The trash:** one action puts a page or a folder with all that lies below it into the trash, and one takes exactly those pages out again. Each is one commit.
- **The side list** offers both, for pages and folders, each with an undo.

## Capabilities

### New Capabilities

- `page-places`: moving a place, and putting it into the trash and taking it out, over the team server

### Modified Capabilities

None. `factkeep mv` and the action for one page in the trash stay as they are.

## Impact

- **Where:** the shapes in `crates/team`, two lines of rules in `crates/server`, and `web/app/frame`. The move itself is that of `crates/app/src/moving.rs`, which the command uses too.
- **Rights:** nothing new. The team server already checks who may move what, for each write.

## Not in this change

- **The tree** of the change `keep-one-tree`. This uses what 0.1 has.
- **Joining two places.** A place moves only to an address where nothing stands.
