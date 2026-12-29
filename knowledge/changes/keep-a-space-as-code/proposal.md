# A space is a folder that agents can program

## Why

An agent is at its best with files, versions and tests. Today it changes a kind through one door, a mandate through another and a view through a third, and each change stands alone. Nobody can try "a kind for orders, with its screen and its rule" as one thing, read it as one thing, or take it back.

The owner said on 29 December 2026: "the space are code first like, where we have the code repo and can define the logics … but in user respective it is notion."

## What Changes

- **What a space is made of, as one folder:** kinds, views, rules, mandates and logic, in files with one form. Pages stay where they are, and can be there too.
- **Four commands:** get it, check it, try it, hand it in. They work without a person and without a browser.
- **One hand-in is one change.** A person reads in plain words what will be different, sees it with real pages, and says yes or no once.
- **It can be tried on a copy** that holds the pages the agent may read, and nothing that happens there reaches anybody.
- **It can be taken back as a whole.** Pages keep what people wrote.
- **What people change in the app stands in the files** the next time an agent gets them. Neither side overwrites the other.
- **A start for others:** the folder can be given to another space, without its pages.

## Capabilities

### New Capabilities

- `space-code`: the files of a space, and how a change of them is checked, tried, read and taken back

### Modified Capabilities

None. A folder in step ([docs/folder.md](../../../docs/folder.md)) stays the way for pages.

## Impact

- **Who owns it:** what differs between two states is a pure rule in `crates/core`, storing it as one is in `crates/app`, the commands are in `crates/cli`. No new crate.
- **Needs** [make-views](../make-views/proposal.md) for views. Kinds, rules and mandates could come first.
- **A yes to one change that holds many things is new.** Today each thing has its own.

## Not in this change

- **A Git server, or branches for people.** Git is a copy that the user looks after. Who wants pull requests uses their own host, and hands in after the merge.
- **Building anything from the code,** such as packages from outside.
- **Changing pages in bulk** when a kind changes. The check says which pages no longer fit, and an agent mends them as ordinary changes.
