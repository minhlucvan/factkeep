# Design

## The page is an ordinary artifact

`<scope>/how-we-work` needs no new kind of value. Approval, history, comments and the view side by side work at once, and a team can write it by hand.

- **Which version applies:** the newest approved one. If none is approved, the newest proposed one is given and marked "not approved", so that a lead agent can open a new scope without waiting for a person.
- **When two pages differ,** the nearest one wins, but what an approved page above calls a limit always holds. The text that an agent gets says so. The server cannot judge words, so it cannot enforce this, and nothing claims that it does.
- **No page is fine.** A scope without one is only a place.

## What the task keeps

`Task` gets `scope`, and `applies`: the pages with their versions, fixed at the claim. They stand apart from `inputs`, because an output rests on its inputs. Else each small change of a page would make every result below it stale.

A page that cannot be read stops the claim, as an input does: an agent must not start without a limit that it cannot see.

## Who may write where

| Way in | Rule |
| --- | --- |
| Push with a claim | Each artifact and fact is in the scope of the task |
| Any other write, by an instance that holds tasks with a scope | It is in the scope of one of them |
| Any write by a person | As before |

An instance that chose no name counts as its agent, as for the depth of tasks. After its claim ends, an agent can propose anywhere, as today. A task without a scope also allows writing anywhere: whoever makes the task decides.

A task for another scope is always allowed. It is how work is handed over, the board shows it, and the limits on depth and number hold.

## Looked at instead

- **A new value `_scope` below `sys/`.** It needs its own ways in, its own approval and its own page, for the same result.
- **Pages as inputs.** See above: too much would be stale.
