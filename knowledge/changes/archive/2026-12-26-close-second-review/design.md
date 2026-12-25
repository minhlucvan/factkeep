# Design

## Who worked on a task

A task now keeps who held it in the last 24 hours, with the time. The index sees only the newest version of each fact, so without this a program that starts again could not know who dropped a task. A task gets at most three claims before a person must answer, so the list stays short.

The instance chooses its own name. Someone who invents a new one for each request starts at depth 0 again. The limit of 1,000 unfinished tasks for each agent stops that one.

## One check of locks

The app layer checks the locks, and the team uses the same function. The commit expects the version of each lock, so nobody can take one in between.

## The length of a key

`Write::check` refuses a long key. Every store calls it before it writes, and never when it reads. So an old store with a longer key still opens.

## What is left as it is

Only a decision about one exact version approves it. The newest decision counts, also if it is about an older version, as before.
