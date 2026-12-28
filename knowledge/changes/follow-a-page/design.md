# Design

## Context

The design is `readSteps`, `way`, `begin`, `next`, `wayDo` and `putOut` of the prototype. What the engine has at `cc1d3e9`:

- `Run` names a playbook at an exact version, and the version never changes. How far a run is stands nowhere.
- `Task` can be for an agent or a person, and can wait for a person.
- `Drafted` is a page that waits with its task, and a yes puts it at its place in the same commit.
- `Team::start` needs a kind and a key for each artifact. A page names none.

## Goals / Non-Goals

**Goals:** one text that people write, one yes that names exactly what was seen, one engine for runs.

**Non-goals:** a second form of a run, a second rule for a yes, guessing.

## 1. The words and the steps

The steps lie beside the page, at `sys/steps/PAGE_ID`, under the single name `_steps`. The id is in small letters, as `FactId::address` writes it, because a key takes no others:

| Part | Holds |
| --- | --- |
| The page | Its id, so a move changes nothing |
| Read from | The page, and each page that filled a role or that a step uses, at exact versions. A place of a result is not among them: News changes with each release, and the steps do not |
| Lead | An agent or a person, if the text names one |
| Steps, 1 to 20 | The whole sentence, a short title, the role, who, the page to use, the place of the result, whether it is a yes |
| Who read them, and when | From the key, as everywhere |

**Each reading that finds something new is a version.** The yes is a decision about one exact version, by the same function as a yes to a page. So a run names the steps as it names a playbook: a key and a version.

**A yes to the page is no yes to the steps, and the other way round.** A person who approves a corrected comma has not approved who signs.

**Who may do it:** whoever may write reads the steps. A person who may approve says yes or no. Only the team writes `sys/steps`, so no push and no commit goes around this.

**Older than the text** is worked out, not stored: the words of any page in "read from" are not those of the newest version. A changed property, look or order does not count. The versions compared are those of the newest steps that a person decided about. So after a "no" the page is quiet until the text changes again: the person has seen that text. If the text changes between the reading and the yes, the yes holds for the steps that were shown, and the page says at once that they are older.

## 2. How steps are read

A pure rule in `core`. It gets the Markdown of the page, that of the pages it links to, and the names of the members. It gives the steps, and what it did not understand.

1. **Roles.** A line that is only `Tester: checker` fills a role. It stands on the page, or on a page that it links to. The first one counts. The role "Lead" leads.
2. **Which sentences.** The items of the numbered lists, in order. Without such a list, the sentences that name a member or a role. Without those, each sentence. Code, live parts, questions and quotations are left out, and if a step has code, the reading says that it is missing. An item below another belongs to the words of that one.
3. **Who.** The first member or role in the sentence. If a name fits two members, nobody, and it says so. Someone who has left is not taken. A name counts only as a whole word, as it is written or with a large first letter. A role counts as it is written, or after "the" in any letters: "in plain words" does not mean the role "Words". The words of a link name nobody, unless the link leads to the page of a member.
4. **The page to use, and the place.** A link after "puts it into" or "goes to" is the place. The first other link is the page to use. The rule says which links do not count, and which lead nowhere.
5. **A yes.** The sentence says "signs", "approves" or "says yes", and the one who does it is no agent. If it is an agent, it is an ordinary step, and the reading says so.
6. **Nobody signs.** If no step is a yes, the reading says so, and so does the question for the yes: results go to their place without one. The rule may not know the word for it.
7. **The title** is the sentence without its first name, up to the first comma, at most 48 characters. It is for the map only. An agent gets the whole sentence.

"How we release" of the design gives five steps:

| Title | Who | Uses | Goes to | Yes |
| --- | --- | --- | --- | --- |
| Puts everything together that is finished | builder, as Maker | | | |
| Tries it on a phone and on a computer | checker, as Tester | What we check | | |
| Writes in plain words what is new | writer, as Words | | News | |
| Reads all of it and signs it | Ana, as Owner | | | yes |
| Puts it live | builder, as Maker | | | |

**The try:** `steps.read` with `try` gives the same answer and writes nothing. Without it, the steps wait for a yes, on the page and on Today.

## 3. A run

`Team::start` stays as it is for a playbook in a file. A start from a page is a function of its own in a new file. It uses the same `make_as`, so the brakes, the depth and the commit are the same.

- **One commit:** the run, the task of each step, the page of the run, and the page for the list if there is none.
- **Each step comes after all before it,** so it gets all their results at exact versions. Drafts do not hold up the next step.
- **What an agent reads** is the approved sentence, its role, the page to use at a version fixed by its claim, and where its result goes. The line "Release 14" and what stands on the page of the run are marked as text from outside, as `why` is today.
- **A step that names nobody** waits for a person to choose. No agent takes it by itself. The same holds if the one it names has left since.
- **Scope:** the place where the page stands. If that is one with power, such as `handbook`, the nearest above it that has none.

**The page of a run is a page,** with a title, words and comments. Its state is worked out and is not a property on it. So there are no two truths, and no version is written because a step ended. The list comes from `/v1/runs`, as the page Tasks comes from `/v1/tasks`.

**Where it goes:** below the page that the last start of the same work used, if it is still there. Else below a new page "Work: How we release", beside the page or, from a place with power, at the scope. A start can name another one. The run keeps a link to it and to its own page, and a link follows a page that moves. It cannot keep the id: a page gets that only with the commit that also writes the run.

## 4. Handing in, signing, sending back

| What | Who | What it writes, in one commit |
| --- | --- | --- |
| Hand in | The agent that holds the step, by `push` as today | The drafts and the end of the step |
| Done | A person who may write, for a step that nobody holds and that is no yes | The end of the step, by that person |
| Give | A person who may write | Who does the step now. A yes only to a person |
| Sign | The person the step names, if they may approve | A yes to each result at the version shown, each one at its place, and the end of the step |
| Send back | The person or agent whose step it is now | The chosen step and all after it up to now are open again, with the sentence |
| Skip | As today | As today |
| Stop | A person who may write, with a sentence. Never an agent | As today |

**Signing names what was seen.** It lists each result with its version. If one is missing or newer, nothing is written, and the refusal names it. It also names the place of each one, or that it stays. So nothing goes to a place that the person did not see, also if someone chose another one in the same moment. The run says where each should go, and the app sends that.

**The place of a result.** If a yes comes later in the work, a new page is a draft. It has the place that the text says, or it stays with the work. What the agent wishes does not count here, because a person approved the text. A person can change it before the yes. If no yes comes later, a page with a place goes there at once as a proposal, like every page of an agent. A page without one stays a draft of the work. What stands somewhere already is never replaced by a draft.

**Which yes a step belongs to** is one rule in `crates/core`, `signed_at`: the first yes after it that is not left out. A step is left out if a person skipped it or if it was dropped. What a person sees, what they sign and where a draft goes all ask this rule. A step is over if it is done or left out, and that is one rule too.

- **A part** that a step split off belongs to the yes of that step, and its new pages go where the words of the step say. It counts once it is done. One that ends after the yes stays with the work, and nobody signed it.
- **A place with power,** such as a page of the handbook, gets nothing by itself. If no yes comes after the step, the result stays with the work. The reading says so, and the person reads it again before the yes to the steps.
- **A choice of a place** counts only while the yes is open, so it is written only if the yes did not move. A skip and a stop move it too.
- **Work with a dropped step** goes on once a person lets it, and ends as work with a skipped step does. Nobody signs before all other steps are over.
- **Sent back,** the parts of a step stay as they are. A wrong page of a part is left out of the yes by putting it in the trash.

**Sent back** keeps everything: the run has a line with who, when, from where, to where and why. The step that is open again keeps what it gave, also if its agent hands in only one page of three again. A new version of the same draft is no second page. A page that an earlier yes has put in its place stays there, and gets the new version as a proposal. After three claims a step waits for a person, as today, so two agents cannot send work to and fro for ever. If a person sends it back, the claims are counted from there.

**An agent on trial:** its step waits for a yes before the next one begins, as its other results do.

**Facts** that a step hands in keep their own yes. Signing is about pages.

**With mandates.** A yes that a person still gives goes before a mandate: what a step or its part makes until then counts by no mandate, and no mandate is a signature. Without a yes to come, a proposal of the work is like any other, and a mandate may accept it. A mandate that a step makes is no draft and no result to sign, because its yes needs a look at what it means at its place. A yes to a plugin hands in what it carries, wherever that yes comes from: a page, a draft or a signature.

## 5. Reads and actions

| | |
| --- | --- |
| `GET /v1/page/steps` | For a page, by `id` or `key`: the approved steps, those that wait, whether they are older, how many runs stand at each step. If the page is a run or a list of runs, which |
| `GET /v1/steps` | The pages with approved steps, also below a place |
| `GET /v1/runs` | Also with `of`, a page. Each line has its page, state and who started it |
| `GET /v1/run` | Also the sentence of each step, what it made and where that goes, and what happened, in order |
| `POST /v1/do/steps.read`, `steps.decide` | Part 1 |
| `POST /v1/do/run.follow` | Starts work from a page |
| `POST /v1/do/run.done`, `run.give`, `run.sign`, `run.send_back`, `run.place` | Part 4 |

A run whose steps are older than the approved ones is counted at the step with the same sentence, else beside the map.

**For agents over MCP:** `playbook` with `start` takes the key of a page and the line. `hold` gets `send_back`. All descriptions together have 10,000 characters, and nearly all are used. The limit stays, so other words become shorter first.

What happened is read from the versions of the tasks, at most 20 of them, and from the run. Today reads the same for the work that changed since a person looked, at most the 100 that changed last, and shows the newest thing of each that somebody else did. It is not written a second time. What a signature was about is read from the decisions of its commit.

**On Today** a step of a person is a line for that person, and a step for nobody is one for whoever started the work. If an agent started it, it stands among the questions, for everyone. Each is said once.

## 6. Part 4 in detail, before it is built

**Every route is a line in the table.** "Rule" is the entry in the list of what only a person does. The table looks at the role, and the team refuses an agent. Both must say the same words. `decide_steps` still has words of its own, and gets `Decide`.

| Address | Role | Rule | Takes | Gives |
| --- | --- | --- | --- | --- |
| `GET /v1/page/steps` | read | | `id` or `key` | `PageSteps` |
| `GET /v1/steps` | read | | `scope` | A list of `Followable` |
| `GET /v1/runs` | read | | `RunsAsk`, now with `of` | `RunList` |
| `GET /v1/run` | read | | `run` | `RunStory` |
| `steps.read` | work | | `ReadSteps` | `ReadFrom` |
| `steps.decide` | approve | `Decide` | `DecideSteps` | `PageSteps` |
| `run.follow` | work | | `Follow` | `Followed` |
| `run.give` | work | `ChooseWho` | `GiveStep` | `RunLine` |
| `run.done` | work | `HandIn` | `StepDone` | `RunLine` |
| `run.sign` | approve | `Sign` | `Sign` | `RunLine` |
| `run.send_back` | work | | `SendBack` | `RunLine` |
| `run.place` | work | `PlaceResult` | `PlaceResult` | `RunLine` |
| `run.stop` | **work**, today approve | `StopRun` | `Stop` | `RunLine` |

- **By hand:** `run.stop`, `run.give`, `run.done`, `run.place`, and `run.send_back` without a claim need only the right to write, and a computer's login has that in the name of its person. So the server refuses such a login there, at the door of the action, at `/v1/team/stop` and in the tool `playbook`. A person uses the app, or their own key. With a claim, sending back is the work of whoever holds the step, and counts as a try.
- **A step that names a person** is never offered and never claimed, or such a login would do it with a push. It ends with `run.done`.
- **The gap that this closes:** the list says that whoever may write stops a run, and the table still asks for `approve`. No test sees it, because the test of the table looks only at actions that need `approve` or `manage`. It gets a second half: the role of each action with a rule is the one that the rule names. It must fail before `run.stop` is changed.
- **People** are the members without a standing, as `member_list` tells them apart. Each is called by the last part of the name, as the team does with agents.
- **Links** come from `leads`, for the newest version of the page. While the pages are not known yet, reading the steps is refused as busy, with the word to try again. Else each link would be told as one that leads nowhere, and a person would approve steps without their pages.
- **A step for an agent program** goes through `task.claim` and `task.hand_in` as today. No second way.

**Over MCP** no tool is added:

| Tool | New | How an agent learns the rest |
| --- | --- | --- |
| `playbook` | `start` takes the key of a page too, with the line in `why` and no `scope` | `list` shows such pages with the call that starts each one |
| `hold` | `send_back`, with `step` and the reason in `text` | A wrong step is refused. The refusal names the step that the work is at, and is to name the earlier ones too, which it does not yet |

The words were counted in `tools.json` of the suggestions, `971ab2c8`, as the test counts them, for a person's key, whose list is the longest: 9,910 characters before, and 9,993 with both. No field loses its words. 7 characters are left, so the shorter words of the suggestions have to be in the base first.

| Where | New words |
| --- | --- |
| `hold` | For a task you hold: `renew` it, `ask` a person what you cannot decide, `give_up`, `reply` to a question on a page, or `send_back` the work to an earlier `step`. All but `renew` end your claim. |
| `text` of `hold` | The question, what is done and left, your answer, or why |
| `key` of `playbook` | To `start` its name or page, to `show` a key or a run |

Only "for more time" beside `renew` goes. The field `minutes` still says what it is for.

No test in this repository shows that agents still choose the right tool after such a change: `the_tools_are_short` counts, and `evals/find` measures the search without a model. A trial with agents costs money and is the lead's to start.

**Tests, all in `crates/cli/tests/server/following.rs`:** Release 14 from the reading to the signature over HTTP. The same start and return over MCP. For each action with a rule, an agent whose key may approve is refused, in the words of the list. A person who may only write stops a run and cannot sign. A key of another space gets nothing of the steps, the runs and their pages. The server is killed while it writes a start, a signature and a return, and afterwards there is all of it or nothing.

## Decisions

- **Beside the page, not in it.** Steps inside the page would need a new version of the page for each reading, and a yes to one would be a yes to both.
- **The server says who the people are and where a link leads.** The team knows its agents, and reads every page itself. A second way to find the page behind a link would sooner or later find another one.
- **No `playbook.toml` made from the page.** It would be a second text that someone corrects, and a second thing that must move along.
- **No steps from an agent in 0.1.** An agent could name a step that is not in the text. The rule cannot: each sentence is a piece of the page. If people often read again because the rule did not understand them, an agent may propose steps, and each must name its sentence.
- **Comparing words, not steps, to call them older.** A new line under "If something breaks" may matter to a person, and the rule cannot know. If most such notes end with the same steps, compare the steps.

## Risks / Trade-offs

- **The rule knows only English words** for a yes and for a place. In a text in another language a person finds no yes in the try, and must write that word in English.
- **The rule reads something wrong.** Nothing runs before a yes, the whole sentence stands beside each step, and the try says what was not understood.
- **A text that looks like orders.** An agent can change a page, but no run follows the change without a yes to its steps.
- **Other sessions work in the same files.** Most of this is in new files. The lines in shared ones are named in the tasks.

## Answers of the lead, 28 December 2026

1. **Stop is as in the design:** a person who may write stops a run, with a sentence. An agent never does. The reason is a word of the owner on the same day: the design is the truth until the next version. The promise "A person can skip and stop" in `run-playbooks` asks for the right to approve. It changes with part 3, for playbooks in a file too. Skipping stays as it is.
2. **`playbook.toml` stays** for files. Tasks 3.1 to 3.3 of `run-playbooks` are replaced.
3. **English only,** with the words of the rule in one table, `crates/core/src/steps/language.rs`. If no step is a yes, the reading and the question for the yes both say that nobody signs.
4. **`Kind` and `Used in`** are filled at the placing of every draft. It is the last task of part 3. The nearest place above the page that describes properties counts, as in the app. `Kind` is filled if it is a choice that has "Document", and `Used in` if it is a page: it links to the page of the work. What the author wrote stays. Only text has room for properties, so a picture or a table goes to its place without them.
5. **A space is a page with members inside one workspace.** So a result can go to any place where the person who signs may write, and the choice says who can read it there and who cannot. foundation gives the function for it.
6. **What `sys/steps` is about,** for the wall between spaces: the page, and each page in "read from". Whoever may not see one of them gets no steps.
