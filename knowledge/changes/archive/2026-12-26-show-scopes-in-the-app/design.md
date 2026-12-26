# Design

## What stands on a task

`applies` in the stored task is the only source. It says what was approved at the claim, not now, so the words are "approved at the claim" and "not approved at the claim". Each line leads to that exact version, and its own page says how it stands today.

- **Never claimed:** the page says that the claim fixes the pages.
- **Claimed again:** the newest claim counts, because only that one is in the newest version of the task.
- **A scope without pages:** the page says that none applied.

## Which scopes the board offers

The board answers with `scopes` beside `agents` and `askers`, if the names were asked for: each scope that a task names, with how many tasks in it or below it are not over. A scope above that no task names is not offered, but its address `/?scope=prices` works.

The counts of the states stay those of the whole workspace, as for the other choices.

## The form

One scope counts for all tasks of the form. Tasks for several scopes are for agents and the command line. The server checks the scope, and its refusal leaves every word in place, as today.

## Looked at instead

- **A field to type the scope on the board,** without a change in `crates/team`. Nobody knows the names by heart, and a wrong letter gives an empty board.
- **Asking for each page how it stands now.** It needs more requests, and two states side by side confuse. The link answers it.
