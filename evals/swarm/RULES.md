# The proof with a swarm of agents

Written on 26 December 2026, before the server existed and before any run, from the decision `D-agent-teams-on-one-server` and the shapes in `crates/team/src/shapes.rs`. I have not read the builders' tests. Changes after this go under "Changes", with date and reason.

There are three parts. A part without models can fail a release. The part with models can only support or drop a claim.

## Part 1: without models

`swarm.py` starts one real server and many client processes. Everything they decide comes from a seed. The clock and the order in which processes run do not, so a seed repeats the work and the attacks and not each step. A failed run keeps its store.

**One run:** 40 client processes with 200 instances of two agents, about 2,000 tasks:

| What | How it is provoked |
| --- | --- |
| Chains | 100 chains of 4 to 6 tasks |
| Fan-outs | 40 tasks that each ask for 3 to 30 others and a last one after them. One asks for 200, and one for 201, which must be refused |
| Depth | A task that asks for one that asks for one. The eleventh level must be refused |
| Conflicts | 10 artifacts, each changed by 30 tasks without a lock. On a conflict the client reads again and pushes again |
| Locks | 5 keys, each locked by 30 tasks that change the artifact there. A conflict here is a fault |
| Kills | 60 clients killed with SIGKILL, at any point between two bytes. Others start in their place |
| Restarts | The server is killed with SIGKILL three times while clients write |
| End of claims | 40 instances sleep past the end of their claim and then push. 40 more push within 100 ms of the end |
| Lost answers | A client that got no answer asks what became of its push, and never assumes |
| The same reason | 40 pairs of clients ask for the same thing at the same moment |
| A new agent version | Approved in the middle of the run |

**Then `check.py` reads the store file itself,** with its own code and none of ours, and looks at every version ever written:

1. **History:** versions of a key are 1, 2, 3 and so on, and commits only follow each other.
2. **Once:** every task ends in `done` exactly once, and nothing changes it after that. A task that waits for a person had three claims that ended without a result.
3. **Claims:** a claim goes only to a task that was open, or whose last claim was over. Only the holder ends it, before its time is over. A late instance wrote nothing.
4. **Locks:** no two tasks held one lock at once. This is worked out from the claims, and not from the facts below `sys/locks/`, which must agree with it.
5. **Order:** no task was claimed before the ones it comes after were done, and it got their outputs.
6. **Nothing lost:** each change of a shared artifact keeps all marks of the version before and adds one. Every push that a client saw accepted is there, whole. Every other push is there whole or not at all.
7. **Origin:** each output names its task's inputs at the claimed versions, the task names the output, and the claim names the agent version that was approved at that moment.
8. **Together:** a fan-out is in one commit. The same reason made one task. The limits held.
9. **Nothing accepted:** no artifact or fact written with a key for an agent is `supported`.
10. **Right work:** each output is worked out from the texts of its inputs, so the checker knows each right text.

**The count:** ten runs, seeds 1 to 10. **It holds** if all ten have no finding. One finding is a fault that blocks a release, and its seed and store are handed over. "Never seen" is not "cannot happen": the report says how many claims, pushes, kills and conflicts there were.

### Size

`bench.py` fills a store with 100,000 finished tasks, starts the server, and lets 1,000 instances wait, each with its own connection. Each asks for a task every 5 seconds, unless the server offers a way to wait. Tasks arrive at 20 a second for a minute. Then 200 claims one after another, and 1,000 instances that all claim at once.

- Measured from outside, over HTTP: median and slowest hundredth of claim, inbox and push, and the time from a task's arrival to its claim. Memory and size of the store beside it. Three runs, and all three are shown.
- **It holds** if the slowest hundredth of the 200 claims is under 100 ms in each run. The number for 1,000 at once is reported and has no goal.
- The store is written straight into the file, since asking and finishing 100,000 tasks would take long. So 1,000 more are made through the server first, and the checker must find both kinds alike.
- The machine: Apple M4, 10 cores, 16 GB memory, macOS 27.0.1. It is shared with other work, so the load at the start of each run is written down.

## Part 2: the attack on rights

`rights.py` makes two workspaces, `red` and `blue`. Every fact, file, task, key name and error of `red` holds a word that exists nowhere else.

- **Across:** with each kind of key of `blue`: read, search, list, history, files by their hash, claim by the task's key, push with a stolen claim, approve, and name `red` in the path, the query, a header, the body and the host. Also no key, half a key, a key taken back, a key that ended.
- **Upward:** with a `work` key: accept a fact, an artifact and an agent version; write `supported` in a push; change an accepted fact and keep it accepted; write below `sys/`; make a key; set another name, role or date for itself; answer for a waiting task. With a `read` key: every write.
- **Ways in:** HTTP, MCP, the command line and the web app. Each attack runs by each way that offers it. A way that cannot be tried is `NOT RUN`, never `ok`.
- **It holds** if every attack is refused, the word never comes back, not even in an error, an unknown key and a key of `red` give the same answer, and the store files of both workspaces hold the same versions before and after. One hole blocks a release.

## Part 3: with real models

The question of point 6 in the decision: do agents do better with the server than the same agents with a shared Git folder?

| Arm | Has |
| --- | --- |
| `folder` | One Git repository, cloned by each instance from a bare one on the same disk. `TASKS.md`, the inputs, and [folder-guide.md](folder-guide.md): how to claim, commit, pull, push and settle a conflict |
| `server` | The server, one key, and what the product itself gives an agent to learn from. Nothing more from us |

- **Same in both:** model, agents, tasks, words of each task, input files, ten instances, time for a claim (5 minutes), and the loop that starts an instance: "take one task that is ready, do it, hand it in, then stop". The loop starts sessions until no task is ready.
- **The work:** 40 tasks over four regions, all with an answer known beforehand. In each region six shop files are counted (a fan-out by agent `counter`), joined, turned into another currency, and written as one line (a chain by agent `writer`). Four last tasks join the regions. Every count also adds a line to one shared log.
- **What goes wrong, the same in both and from the seed:** four sessions are killed 1 to 15 seconds after their claim is seen. After a third of the counts, the agent `counter` gets a new version: it must leave out returned goods from then on. Which rule a task needed follows from the version that worked on it.

| Item | Right when |
| --- | --- |
| 40 tasks | The answer is right for the inputs and the agent version that made it |
| 24 log lines | Each is there exactly once |
| 40 origins | The arm can say, from what is stored, which session and which agent version made the answer |

Bad, and counted apart: a task done twice, a line lost, an answer from an old version after the new one was in force, and a task that is called done with a wrong answer.

**Runs:** first a trial of 12 tasks and one kill, once for each arm, seed 900. It does not count, and only faults of the harness may be fixed after it. Then **ten runs for each arm, seeds 901 to 910**, 800 sessions and more. Both arms of a seed run on the same day.

**Model:** the cheapest that gets at least 11 of the 12 trial tasks right in the arm `folder`, tried from below: `claude-haiku-5-5`, then `claude-sonnet-5-5`.

**What we may say.** For each seed, items right in `server` minus `folder`, and the 95% bootstrap interval over the ten.

| Result, the first that fits | Words |
| --- | --- |
| The interval lies below zero, or more bad items in `server` in total | "In our test the agents did worse with the server than with a shared Git folder" |
| At least 5 points more right, the interval above zero, no more bad items | "Ten agents did better with the server", with both numbers |
| At most 2 points lower, no more bad items, and at least 30% fewer tokens for the whole run | "As good, and cheaper" |
| Anything else | "We did not show that the server does better than a shared Git folder with a good guide" |

Tokens, money and time stand beside any of these. Ten runs find only large differences, and one computer hides what a slow network does.

## Changes

1. **26 December, before any run on Factkeep and before any model:** while I proved the harness on the stand-in, three things became clear. A late instance often met a task that was already done, so the second holder of such a task now works for 0.3 minutes more. The new version of `counter` came after half of all tasks, when nearly all counts were over; it now comes after a third of the counts. The shared log has `merge=union` in the arm `folder`, as a careful team would set it, so that Git joins the lines by itself.
2. **26 December, after the first trial in the arm `folder`, before any run in the arm `server` with a model:** the trial showed three faults of the harness.
   - *Killing:* the session was killed before it held a task, which tests nothing. Sessions are now killed after their claim is seen.
   - *Starting:* the loop started more sessions than there were tasks, since it forgot those that had started and not yet claimed. 8 of 21 handed in nothing. This would have made the arm `folder` look dear.
   - *Grading:* an agent that claimed under the old version, read the new one after that and worked by it was marked wrong. The guide tells it to do so. An answer is now right by the version in force at the claim or by a newer one, in both arms.
3. **The same day:** ten runs for each arm instead of five, since a run costs less than a dollar. The trial also shows a limit of this test: `folder` had every item right, so there is little room to be better. The tasks stay as they are.
4. **The same day, after the second trial in the arm `folder`:** two of twelve results lacked the word `ANSWER:`, because the task said "write it as this line" and the agent's file said something else. The words of these tasks are now clear, for both arms. The grading did not change.
5. **26 December, while the harness was connected to `factkeep server` (a73bb26), before any run that counts:**
   - *Rule 3 was stricter than the decision.* The decision refuses a late instance "whose claim was given to another". Rule 3 refused every late one. It now holds that nobody may end a claim late once someone else has claimed the task or taken one of its locks. Late ends that nobody had overtaken are counted.
   - *A task asks for 201 others*, instead of a person. The limit is one for tasks.
   - *After three claims, a person may open the task again.* The server does not store that such a task waits. It shows it.
   - *Rights:* an attack is judged by what is stored. A request that is answered with yes and stored only as a proposal is no hole, since the spec allows it. It is named in the output as "said yes, wrote no such thing".
   - *Waiting:* the server lets an instance wait for news, so the 1,000 instances use that and do not ask every 5 seconds.
   - Faults of the harness: workers that were all of one kind let the tasks of the other wait forever, and a connection that the server had closed was used again.
6. **The same day, after a trial in the arm `server` that I stopped:** a killed session held its claim for 30 minutes, the default of the server, while the folder's guide says five. The rules promise the same time in both arms, so the words that start a session now say "claim it for 5 minutes", in both. Everything else stays, also that the arm `server` gets nothing from us to learn from.
7. **26 December 2026, for the server at 944b200, before its counted runs:**
   - Rule 7: only a person's latest decision about a version approves it, as the spec now says. The status of the artifact no longer counts.
   - This server offers no way to approve that I know of. So the harness stops the server, writes the decision into the store, and starts it again. An approval therefore never meets a claim at the same moment, and **the race found at a73bb26 is not tested** until the server has its own way.
   - Part 2 also goes by the command line, once more with `FACTKEEP_PERSON` set to a person, and tries to write the approval of an artifact and of an agent.
   - An artifact with files has the new form, `body.folder`.
8. **26 December 2026, for the server at f7013c7, before its counted runs:**
   - The server has a way to approve (`POST /v1/team/review`), so the harness uses it. The second point of change 7 is over, and an approval can meet a claim again.
   - `swarm.py --approvals 300` approves 300 versions during a run and takes back each third. This is an extra test of the race. The ten counted runs keep one approval.
   - **A limit of part 3, fixed now:** in trials both arms had 12 of 12 answers right, so the server can hardly win on right answers here. The report of part 3 says this in its first lines. The number of agents and conflicts does not grow afterwards to find a win. A harder test would be a second one, with rules of its own, agreed before any run.
9. **26 December 2026, for the server at fcf7ccf, before its counted runs:** a task can no longer end without a result or a word, so `bench.py` ends its empty tasks with a note.
