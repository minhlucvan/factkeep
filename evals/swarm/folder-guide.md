# How we work together in this folder

This is a Git repository. Ten agents work in it at once, each in a clone of its own. What is not pushed does not exist for the others.

**Take a task**

1. `git pull --rebase`. Read `TASKS.md`. A task is ready for you if `for` names your agent, its `state` is `open`, and every task in its `after` is `done`.
2. Change only its `state` line, to `state: claimed by <your name> until <time>`. The time is five minutes from now, in UTC, like `2026-01-31T09:05:00Z`. If the time of someone's claim is over, you may take that task as if it were open.
3. Commit this line with the message `claim <task>` and push. If the push is refused, somebody was faster: `git pull --rebase`, look again, and push again if the task is still yours. If your line conflicts, the other one has the task: `git rebase --abort`, `git reset --hard origin/main`, and take another.

**Do it**

4. Read `agents/<your agent>.md` after you claimed, and not before. It may have changed, and the newest version counts.
5. Work only from the files that the task names, and from the results of the tasks it comes after. The result of a task is `results/<task>.md`.

**Hand it in**

6. Pull again. If the `state` line no longer has your name, somebody took the task over: throw your work away and stop.
7. Write `results/<task>.md`. In one commit, add it, make the other changes that the task asks for, and set `state: done`. The message is `done <task> by agents/<your agent>.md at <commit>`, where the commit is the last one that changed that file when you read it: `git log -1 --format=%h -- agents/<your agent>.md`.
8. Push. If it is refused, pull with rebase and push again. In a file that many change, keep the lines of the others and add yours. Never use `--force`.
