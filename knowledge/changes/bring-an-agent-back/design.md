# Design

## What happens

1. A person presses "Bring it back". The page shows the copies that the server heard, each with when it was last heard and what it holds. With one copy there is nothing to choose.
2. The page gives a line with a word that works once and for ten minutes: `factkeep start agent writer --back WORD`.
3. The new window runs it. In one commit, the claims of the replaced copy become claims of the new one, and the old copy is written down as replaced. This is no new try of a task.
4. The new window gets its order as always, and beside it what it took over: the task, the drafts that were handed in, and since when nothing came.

**Nothing changes before step 3.** If nobody pastes the line, the old window works on, and no work lies between two chairs.

## Decisions

- **One copy is replaced, never "all others".** So two copies on purpose stay possible. Somebody who wants to end all has Stop and "Let it go".
- **The refusal has a code of its own, `replaced`.** An agent program must tell it from `lost`, which is about one task. The sentence:

  > Ana brought this agent back in another window at 09:12, so this one writes nothing more. What you did not hand in is still in your folder. Tell your person, and stop.

- **It may still read,** so that it can tell the person what it had. It cannot claim, push, write facts or answer messages.
- **It gets no way back by itself.** A person can bring the agent back in that window like in any other.
- **Who may do it:** a person who may say yes, or the person through whose login that copy came in. An agent never can. Whoever may only write gives work, and does not end the window of somebody else. *This is narrower than "who may give it work". The owner decides.*
- **The server keeps for each copy when it was last heard,** beside the login, for 30 days. It keeps no more than the name of the copy, the computer if it has a name, and the time.

## The largest risks

| Risk | What we do |
| --- | --- |
| **Two windows can have one name.** In Claude Code each session has a name of its own. In a program that gives none, all windows of one person on one computer count as one copy. To refuse the old one would refuse the new one too | `start agent` with `--back` compares the two names first. If they are the same, it hands on nothing, stops nobody, and says that the old window must be closed by hand. Task 1.2 measures which programs this is |
| **The folder of a pulled task keeps the name of the old copy.** A new session in that folder works under the old name, and would be refused | `--back` writes the new name into the folder if it stands in it. Elsewhere, a pull of the task makes a new folder and leaves the old one alone |
| **Work is lost in silence.** The old window did half a day of work that nobody handed in | The page and the order of the new window say so before anything else. Nothing is deleted. We never say that it "has everything" |
| **Both write in the same moment** | The handing on names the version of the task. Whoever comes second is refused. If the old copy finished it first, the new window hears that it is done |
| **The wrong copy is chosen,** one that works well on another computer | It is refused at its next write, and loses nothing. The person brings it back there. The page shows what each holds before the choice |
| **It is no wall.** All copies on one computer share a login. A program that gives itself another name goes on | The guide says so. Who must end a program for sure ends its login |
| **An old program does not know `replaced`** | It shows the sentence, because it shows every refusal. Task 1.1 tests this with the program of 0.3.0 |

## What would reverse it

If the measuring in task 1.2 shows that most windows have no name of their own, the program must give each window one first. Then that is the first change, and this one waits.
