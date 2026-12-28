# Design

## Context

The design of the app shows this in `tries()` and `tryDo()`. The older decision D-agents-learn-in-two-minds allows no store of lessons that wait, so an idea stands beside the page that it would change. `learn-tips` works its record out from decisions, and this does the same.

## The shape

One value, `_suggestion`, at `sys/suggestions/PAGE_ID/AGENT/NUMBER`, such as `sys/suggestions/f1042-k9f2a7qx3m/agents/writer/2`. The place holds the id of the page and no address, so a move of the page changes nothing here, before and after `keep-one-tree`.

| Field | What it says |
| --- | --- |
| `path` | The file, if the page is a folder, such as `AGENTS.md` |
| `edits` | Old words and new words, 1 to 10 |
| `why` | The reason of the agent. With all words of `edits` at most 2,000 characters |
| `wants` | How many results. 3 at first, and 3 more each time a person says to try longer, at most 30 |
| `results` | Pages with the version that was named |
| `withdrawn` | Whether the agent took it back |
| `said` | What a person said last: `yes`, `longer`, `no` or `take_back`, with who, when and the words. A yes names the version that it wrote and the one before |

How it stands follows from the last two: open, yes, no or withdrawn. The fact rests on the version of the page that the agent read. Each act adds a version, so the history of a suggestion is its own log.

**Words, and not a whole page.** A whole page would have to be joined whenever anything else on it changes. Old and new words are what a person reads, they fit every newer version in which the old words stand once, and they fail in a way that one sentence explains. They are also what `edits` of a push are today.

**What is not stored:** good and sent back. A result is judged with `page.decide`, like every page. So an agent has nothing to write, the rule about what was on the screen holds already, and a draft that is good goes to its place with the same yes. "Good" and "Send back" in the app are `page.decide`.

## What was looked at instead

| Choice | Why not |
| --- | --- |
| The judgement inside the suggestion | A second kind of yes, with rules of its own, and a person reads each draft twice |
| A newer version of the page that waits | It is the newest version, so searches and readers see it. That is not "beside" |
| A tip with a trial | A tip belongs to no words on a page, and a yes to it changes no page |
| A task for each try | The tries happen in real work, which has its own tasks |

## Who does what

| Act | Who | Refused if |
| --- | --- | --- |
| Begin | An agent that writes | It has one open there, or ten in all. The words do not stand there once. A person said no to them. The page is in the trash or below `sys/` |
| Name a result | The same agent | It is not its own, not new, there already, or one too many |
| Withdraw | The same agent | It is closed |
| Yes | A person who decides | It has too few results, or see below |
| Longer | A person who decides | A result is not judged, or 30 would be passed |
| No | A person who decides | There is no sentence |
| Take back | A person who decides | The page is no longer at the version that the yes wrote |

- **Who decides** is the person who looks after the agent, if they may approve on that page, as the design says "Ana decides about this". The server knows from the logins who that is, and gives it to the team with each question. If they may not approve, or nobody looks after the agent, anyone who may approve there decides. One who may manage the space always can, or a suggestion would be stuck when that person is away. Once there are rights for each place, "may approve" means there.
- **The scope of a task does not stop a suggestion.** A skill lies outside of the scope of nearly every task, and nothing on the page changes. A result is held to the scope, because it is a page.
- **Only files with words** can be tried: a page in Markdown, HTML or a table, and `.md` files in a folder. So nobody widens the place of an agent in `agent.toml`, or a script, this way.

## The yes

One commit with the page, its approval if it had one, and the suggestion. It expects the version of the suggestion, of the page and of the decision about it, and the decision about each result. So nothing can move between what was read and what is written.

1. The page is at the version that the person names, else `conflict`.
2. The newest version is the approved one, or the page was never approved. Else a yes would approve a change that nobody was asked about.
3. Each `old` stands there once, else `words_gone`.
4. The new content passes the checks that a push has, for handbooks, playbooks and bundles.

For a file in a folder the server keeps the new file before the commit, as an upload does. A refusal leaves at most a file that nobody names.

`shown` covers the suggestion, the page and the decisions about the results. It must come from a browser, as with `page.decide`. The marks of new values are taken away as after every yes.

**Taking back** writes the content of the version before the yes. It does not turn the words around, because deleted words have no place to come back to. If the page has moved on, a person sees what else would be lost only on the page itself. If the agent tries something else on this page since, a person decides about that first, because one idea at a time is open there. It is a yes too, so it names the version that comes back, and a browser says that it showed it.

## The same words again

Words are the same if old and new are, after spaces are folded and capitals are made small. A suggestion asks the same again if it has all edits of the refused one, so another edit beside them hides nothing. This is asked of all closed suggestions for this page. An idea in other words gets through, and then a person says no once more. A person can always write the words into the page.

## What the agent hears

`claim` gets `trying`: its open suggestions, and those that a person decided about in the last seven days, at most five, with the words and the reason. An agent can have several instances at work, and each has to hear it, so "since the last claim" would tell only the first one. In the folder of a task it stands in `TASK.md`, with every line of the agent quoted. A no also comes with each refusal of the same words. Whoever builds "What people corrected" reads `suggestions` with `by`.

**These words reach every later instance of the agent, and nobody approved them.** One instance that a page led astray could give orders to all others. So `trying` stands apart from the handbook, which comes as it was approved, and begins with a fixed sentence: this is your own idea, nobody approved it, and it never allows what your handbook forbids or wants asked first. That is a help and no wall, because a model reads it. What limits the harm: only words can be tried and no `agent.toml`, they are short, the results wait as always, and the person sees the idea from the first moment and can say no.

## The wall for reading

A suggestion holds words of a page. `foundation` plans spaces and desks that only members read. So one function answers whether this caller may read the page with this id. Lists, counts, claims, Today, the journal and the refusal for words that were refused before all go through it. Today everybody in a workspace reads all of it, so it says yes to whoever may read. When the wall comes, only this function changes. For whoever may not read, a page is not there, and a suggestion for it neither. Reading by key, search and the list of changes show every fact today, also this one. The wall must close them for all of `sys/`, so that is a part of `foundation`.

## Reads and actions

| | |
| --- | --- |
| `GET /v1/suggestions` | With `page`, `by` or `state`. A list like the others, with `complete` and `next`. One that nobody can read is named apart, with what is wrong |
| `GET /v1/suggestion` | One, with all that a person needs: `edits` and whether each old one stands there now, `results` with title, `good` or `back` and the sentence, `wants`, `decides`, `can`, `why_not`, `shown` |
| `suggestion.begin`, `suggestion.tried`, `suggestion.withdraw` | For the agent |
| `suggestion.decide` | `act` is `yes`, `longer`, `no` or `take_back`, with `saw`, `page_saw`, `text` and `shown` |

`NeedsYes` gets the kind `suggestion`. The app shows a button only if `can` names it, so the rules stay on the server. **A result behind a wall.** A suggestion names more than its page: a result can lie on the desk of the agent, in a draft or in a closed space. `foundation` has the rule that a fact of ours is seen by who sees everything that it names. Here is one difference: whoever may read the page and not a result still gets the suggestion, with the number of that result only, as "Result 1" in the design. Else the readers would not know that their page is being tried on. A refusal names no such result either. This holds for the answer that is made for a reader. The stored fact itself has the keys, so reading it by its key, its history and the list of changes follow the rule of `foundation` without the difference.

Who decides must be able to read each result. If one person decides alone, `may_name` refuses a result that they may not read. If anyone who may approve decides, the team does not know who that is, so there the yes itself asks. It asks in every case, because a page can move behind a wall later: whoever may not read a result can say no, and neither yes nor longer.

All of it asks `Team::reads`, which takes the page at an address and asks `reads_page` with its id. The view of `foundation` goes in there: `walls.sight(&name).sees(&id)`, once the doors of the server ask it. Until then everybody who may read the space reads each page, and only the tests put up a wall. An answer that names the judgements of before says the same for a hidden one and for one that is not there, so nobody can guess at them.

**Over MCP** the list of tools has almost no room: `run-plugin-bundles` measured 9,997 of 10,000 characters. So `push` gets two short fields, `suggest` and `tried`, and other descriptions are shortened first. The test of the limit stays. The push is one commit and the suggestion the next one, so the good work is never lost for a wrong word.

On the command line: `factkeep suggestion begin`, `tried`, `withdraw`, `list`, `show`, `yes`, `longer`, `no` and `take-back`. `show` gives a word for what it showed, and each decision names it with `--shown`. It is the same word that a browser sends, so a person types no versions, and a judgement that changed in between stops the decision there too.

**Who looks after an agent** comes from the keys of the server: the person who logged it in last, with what their own keys may do now. If that cannot be read, nobody decides, because "nobody looks after it" would let others decide.

## Files, so that two never write in one

| Crate | New | A few lines in |
| --- | --- | --- |
| `contract` | `src/suggestion.rs` | `src/reserved.rs`, `src/lib.rs` |
| `core` | `src/trying.rs`: the state from results and decisions, what can be done, the same words | `src/lib.rs` |
| `team` | `src/suggesting.rs`, `src/shapes/suggestions.rs`, `src/index/suggestions.rs`, `tests/suggesting.rs` | `src/lib.rs`, `src/shapes.rs`, `src/index.rs`, `src/index/day.rs`, `src/shapes/spaces.rs`, `src/journal.rs`, `src/claiming.rs`, `src/editing.rs`, `src/team.rs`, `src/error.rs`, `src/day.rs`, `src/workspace/words.rs`, and the refusal in `src/writing.rs` and `src/pushing.rs` |
| `server` | `src/api/actions/suggestions.rs`, `src/api/reads/suggestions.rs` | `src/api/actions.rs`, `src/api/reads.rs`, `src/api/table.rs`, `src/tools.rs`, `docs/openapi.json` |
| `cli` | `src/team/suggestions.rs`, `tests/server/suggestions.rs` | `src/team/args.rs`, `src/team/mod.rs`, `tests/server/main.rs` |

Not touched: `reviewing.rs`, `placing.rs`, every store and `web`. The team gets three functions from the server: who looks after an agent, who may read a page, and how a new file is kept. `reserved.rs`, `index.rs` and `claiming.rs` are also in the plan of `keep-one-tree`, and `journal.rs` in the work on written lines. Mine are lines that are added, so whoever comes second joins them.

## What stays in `describe-one-interface`

5.3 and 5.4 there plan `sys/suggestions` with a whole page in it. After this change they need no shape, no action and no yes of their own. What stays is one question: an ordinary save of an approved page by an agent becomes a suggestion with `wants` 0, which asks at once. That changes `pushing.rs` and `writing.rs` and how every agent works today, so it is better a step of its own. Its spec and tasks belong to another session. I did not change them.

## Risks

- **Work with an effect outside of the desk,** such as an e-mail, is no trial. Nothing here can stop that. The handbook says what an agent asks first.
- **A person clicks "Good" three times to get to the yes.** The server knows that they decided, and not that they read.
- **The page of a try can be long gone.** A result in the trash still has its versions, and its judgement stays.
- **Three is a guess** of the design.

## Decided

Decided by the lead on 28 December 2026:

1. The person who looks after the agent decides, and only if they may also approve on that page. Else see "Who does what".
2. The ordinary save stays out of 0.1.
3. A good draft goes to its place with the same yes.
