# Design

## What happens

1. A person presses "Bring it back". The page shows the copies that the server heard, each with when it was last heard and what it holds. With one copy there is nothing to choose.
2. The page gives a line with a word that works once and for ten minutes: `factkeep start agent writer --back WORD`.
3. The new window runs it. The old copy is written down as replaced, and then its claims become claims of the new one. This is no new try of a task. If the server stops in between, the old copy writes nothing more, the page still shows its work, and the person can ask for a line again.
4. The new window gets its order as always, and beside it what it took over: the task, the drafts that were handed in, and since when nothing came.

**Nothing changes before step 3.** If nobody pastes the line, the old window works on, and no work lies between two chairs.

## Decisions

- **One copy is replaced, never "all others".** So two copies on purpose stay possible. Somebody who wants to end all has Stop and "Let it go".
- **The refusal has a code of its own, `replaced`.** An agent program must tell it from `lost`, which is about one task. The sentence:

  > Ana brought this agent back in another window at 09:12, so this one writes nothing more. What you did not hand in is still in your folder. Tell your person, and stop.

- **The replaced copies stand beside the logins, not in the space.** So no stored shape changes, an older program loses nothing, and `PROTOCOL` stays. The price is that both cannot be in one commit. A backup of the space alone does not know who was replaced.
- **It may still read,** so that it can tell the person what it had. It cannot claim, push, write facts or answer messages.
- **It gets no way back by itself.** A person can bring the agent back in that window like in any other.
- **Who may do it:** a person who may say yes, or the person through whose login that copy came in. An agent never can. Whoever may only write gives work, and does not end the window of somebody else.
- **The server keeps for each copy when it was last heard,** beside the login, for 30 days. It keeps no more than the name of the copy, the computer if it has a name, and the time.

## A name for the new window

The lead session had this idea, and the trial in `verification.md` says that it holds.

- **The line gives the new window a name,** such as `back-7f3a`. Its order says: set `FACTKEEP_INSTANCE=back-7f3a` for each `factkeep` command. Programs without a name of their own get such a sentence for `FACTKEEP_AGENT` today already.
- **It stays in the conversation and not in a file.** Two windows can share a folder, and a file in it would give both the same name.
- **It gives no right.** Whoever knows it still needs the login. It only tells two windows apart.
- **After it, no window of this agent may go without a name.** The old copy can be "each window without a name on this computer". So `start agent` gives a name to every window whose program gives none, also without `--back`. Else the next one would be refused too.
- **The choice says so.** For such a copy the page reads "Every window without a name on Ana's computer", because they cannot be told apart.

## The largest risks

| Risk | What we do |
| --- | --- |
| **Two windows can have one name.** A program that names no window, and a conversation that is open twice in Claude Code | The new window gets a name of its own with the line, see below |
| **The folder of a pulled task keeps the name of the old copy,** and that name wins today over every other. Tried: a new window with a name of its own renewed the claim of the old one, only because it stood in its folder | The name that came with the line wins over the folder. The folder keeps the old name. So in one folder the new window goes on, and the old one is refused |
| **The new window forgets its name,** because an agent has to set it for each command | It then counts as the old copy and is refused. Nothing is written under a wrong name. The sentence says: "If this is the new window, set the name that your order gave you" |
| **The old window gets a new name by `/clear`,** and is then a copy that nobody replaced | The hook that knows the agent again after `/clear` keeps the name of the window, so it stays replaced. Without the hook, the window is no agent after `/clear` |
| **Work is lost in silence.** The old window did half a day of work that nobody handed in | The page and the order of the new window say so before anything else. Nothing is deleted. We never say that it "has everything" |
| **Both write in the same moment** | The handing on names the version of the task. Whoever comes second is refused. If the old copy finished it first, the new window hears that it is done |
| **The wrong copy is chosen,** one that works well on another computer | It is refused at its next write, and loses nothing. The person brings it back there. The page shows what each holds before the choice |
| **It is no wall.** All copies on one computer share a login. A program that gives itself another name goes on, and so does one over MCP that sends no name: only the task that it held is refused | The guide says so. Who must end a program for sure ends its login |
| **An old program does not know `replaced`** | It shows the sentence, because it shows every refusal. Task 1.1 tests this with the program of 0.3.0 |

## What would reverse it

If agents forget the name in more than one of ten commands in task 1.3, it does not belong into the words of an agent. Then the program must keep it by itself, and programs without a name of their own get only the open work, and stop nobody.
