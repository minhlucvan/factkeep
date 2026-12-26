# Design

The store remembers the state at the last commit it read. When Git's last commit is another one, it asks Git for the main line between the two. If the oldest commit on it has the known commit as its first parent, only the commits between are read and applied.

It reads everything again if the settings changed, or if the known commit is not on the main line of the new one: after an amend, a reset, a rebase or a switch of the branch, and after a merge that has the known commit as its second parent. `git merge-base --is-ancestor` would say yes in the last case, but the main line before that merge is another one.

What was read stays what it is, because a commit of Git never changes and its name says what it holds.

Not done: keeping the state in a file between two programs. It could be out of date or damaged, and nobody has asked for it.
