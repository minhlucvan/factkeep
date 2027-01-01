# Glossary

One word for each thing, in code, specs and talk.

| Word | Meaning | Not |
| --- | --- | --- |
| Fact | A value with its kind, status and what it rests on | memory, entry |
| Record | One stored version of a fact | row |
| Key | The name of a fact, and its address: where it stands now. A fact can move to another one | id, path |
| Id | What a fact keeps when it moves. The store works it out from the first commit, and nobody chooses it | key, number |
| Move | A commit that gives a fact another address. It adds no version | rename, copy |
| Old address | A key that a fact left. It leads on to the fact. If a new fact stands there, only a link to an older version still means the one that left | redirect, alias |
| Recipe | How a version was made: by a formula, a query, a script or a step. It is a claim of the writer | provenance, lineage |
| Scope | A key and everything below it | namespace, folder |
| Version | The count of a key's records, from 1 | revision |
| Commit | One all-or-nothing write to a store | transaction, save |
| Rests on | The exact versions a fact was built from | depends, cites |
| Stale | Something it rests on has moved | expired, dirty |
| Store | A place that keeps records | backend, database |
| Account | A customer or tenant. Nothing crosses it | workspace |
| Valid date | When a fact was true | effective date |
| Public date | When anyone could have known it | published, released |
| Recorded date | When the store wrote it down. Only the store sets it | created, timestamp |
| Past view | The facts of an earlier point, read-only | snapshot, backup |
| As of | A past view by recorded date: what we knew | |
| Public by | A past view by public date: what anyone could know | |
| Evidence | A source, and its exact words if it has words | citation |
| Due | When someone must look again | expiry |
| Review | The list of facts that need attention, with reasons | audit |
| Policy | A page below `policies` that a person approved. It says what people want, and no program checks it | |
| Mandate | A yes that a person gives ahead of time: which changes count at once, after which checks, and until when | |
| Accepted | Taken over under a mandate. No person looked at it, so it is not approved | |
| Artifact | A document, page, table, data, file or folder made from facts. It is a fact itself | work, output |
| Canvas | A versioned artifact of elements, frames and references, with stable element IDs. Elements are not facts. A canvas has no chat and no public link | board, whiteboard |
| Canvas proposal | A typed change to a canvas that waits for a person's yes. It stands outside the accepted canvas versions; a moved base is refused, not rebased | suggestion, draft |
| Canvas snapshot | A file with the selected canvas elements and the linked facts the requester may read, carried as a task input. A selection is context, not a wall: a member of the space may read it, another space may not | image |
| Collection | The pages below one key, shown together with their properties | database, folder view |
| Property | A field in the front matter of a page | attribute, metadata |
| View | One way to look at a collection: how it is drawn, with its conditions, order and groups | |
| Place | A passage, a cell or an element of an artifact | anchor, position |
| Cite | To say which fact a place comes from | link, reference |
| Lost | A place that is not in this version, or could be more than one | orphaned |
| Decision | An approval or a refusal of one version | sign-off |
| Seal | The mark on a decision that only the holder of the key can make | signature |
| Plugin | A separate program that gives files, proposals, scores or reports: a connector, renderer, processor, resolver, selector or tool | extension, add-on |
| Tool | A plugin that answers a question with a report and facts. A script or an agent does it | function, action |
| Bundle | A folder with a `plugin.toml` and its tools and triggers. It is an artifact, so a person approves each version | package |
| Trigger | What makes a tool of its bundle answer by itself: a change, an approval or a time of day | hook, automation |
| Runner | The program that answers questions to tools on the computer of a person who allows it | worker, executor |
| Harness | A program from a bundle that runs an agent behind a wall | engine, runtime |
| Proxy | The only way out for an agent behind its wall. It adds the keys, holds the hosts and counts the tokens | gateway |
| Wall | What macOS puts around an agent and all that it starts: its own folder and its proxy, and nothing else | container, sandbox |
| Selector | A plugin that orders search results and leaves out what does not help | reranker, gate |
| Processor | A plugin that turns a document into proposed facts with quotes | parser, extractor |
| Connector | A plugin that fills a folder from a source | sync, importer |
| Renderer | A plugin that turns an artifact into one file | exporter |
| Resolver | A plugin that proposes a new value for a derived fact | hook |
| Source | A thing outside the store that a fact comes from. A tracked file is a source with versions | origin |
| Insight | A fact that someone worked out from others. A word for talk, not a type | finding |
| Schema | The shape that the values in a scope should have | type, model |
| Projection | A scope of facts and a shape, which together give a surface. A report with a template is one kind | view, query |
| Shape | How a projection writes facts: Markdown, CSV, JSON or a template | format, layout |
| Surface | What a projection gives, or any other place where facts are shown, such as the review app | output, frontend |
| Refresh | To repeat every step that needs no judgement | sync, run |
| Task | Something to do about some facts, that one agent claims | job, ticket |
| Page | A document as people see it in the app: an artifact at a key | note, file |
| Page of a scope | The artifact `how-we-work` in a scope, which says how work is done there | rulebook, guideline |
| Tip | What an agent learned: when it applies, what to do, why, and what would show that it is wrong | lesson, playbook, note |
| Playbook | How a kind of work is done: its steps, who does each, and where a person must say yes. It owns no outcome | workflow, team play, routine |
| Session | What one agent on one runner keeps between tasks and messages, and after a new start of the runner, as long as the harness remembers it: its talk and its folder of work | thread, context |
| Message | Words of a person to an agent that a harness runs, or Stop, with what became of it | chat, prompt |
| Live work | What an agent that a harness runs does right now. A server holds it in memory and never stores it | log, trace |
| Suggestion | Other words for a page, which one agent tries in its own work while the page stays as it is. A person decides whether they count for everybody | proposal, experiment, test |
| Result of a suggestion | A page or a draft that the agent made with the words of its suggestion. A person judges it as always | trial run, sample |
| Run | One use of a playbook in one scope | instance, process |
| Record of a tip | How many judged tasks used it, and how many of them it helped. It is counted, never written. Say "record" alone only for a version of a fact | score, rating |
| Agent | A folder with instructions, below `agents/`, whose approved version works | bot, assistant |
| admin | The first agent of a space, `agents/admin`. It brings the folder in and prepares the others. It approves nothing | root, owner |
| Offer | An agent that comes with the program, as a folder. Whoever takes it gets an ordinary agent, and a newer program changes nothing in it | template, preset |
| Handbook | The `AGENTS.md` in the folder of an agent: its role, how it works, and what it asks first. The pages below `handbook/` are the handbook of the space, and hold for everyone | prompt, persona |
| Place of an agent | Whether it only sees or also writes, and whether it has a window of its own. The file `agent.toml` says it. Say "place" alone only for a place in an artifact | permission |
| Helper | A window or program that does the work of an agent without a window of its own, beside another one | subagent |
| Trial | The time in which each result of an agent waits for a yes | probation |
| Instance | One running copy of an agent | worker, process |
| Question | What a person asks an agent under a page. The answer is words and changes no page. What an agent asks a person about its task is a question too | comment, chat |
| Let on | A person let work go on with a result, and has yet to sign that work. The result is not approved | approved |
| Draft | A new page that waits with its task until a person approves it. The yes puts it in its place | |
| Today | What needs a person's yes, what agents ask, and what is new since that person looked | notifications, feed |
| Journal | Who did, learned or asked what. It is worked out, never written | log, activity |
| Trash | Where a page is that no list and no search shows. Its versions stay, and it can come back | deleted, archive |
| Claim | The right of one instance to work on a task until a time | lease |
| Result with a name | What a task must give, at a key that whoever asked chose, with its form in words. In data the word is `gives` | deliverable, output file |
| Lock | What a claimed task holds, so that no other task changes it | mutex |
| Inbox | The tasks that an agent can claim now, and those it holds | queue |
| Outbox | The tasks that an agent asked for, and what it made that waits for approval | sent |
| Ledger | The one place where the facts of a workspace are decided: the store of its server | master, primary |
| Edge | A store that holds a copy of one scope of a ledger. Only `factkeep edge` writes it | mirror, replica |
| Rule of a folder | Which parts of a folder on a computer come into a space, and what stays out. It counts after a person approved it | mapping, config |
| Round | One look at a folder and its pages, that puts both in step | pass, cycle |
| Workspace | One store with its files and keys. On a computer, the folder of a pulled task | tenant, project |
| Space | What people call a workspace on a server: the pages, the work and the agents of one team. It has a name for them, and an address that says nothing about it. It is a wall | room, organisation |
| Map | What a space or a place says of itself at one look: its places, how much of each is approved, and the rules that hold there. It has a fixed size, and nobody writes it | overview, sitemap |
| Rule | What a person approved in the handbook or below `policies`, or on a page that says how work is done. With `holds_for`, `from` and `until` it says for whom and when | policy, guideline |
| Fixed rule | What always needs a person, whatever a space decides. The program holds it, and names it in the same words when it refuses | policy, permission |
| Passage | A part of a page below one heading. A page is found by its passages | chunk |
| Mark | The single name that starts with `_` and says that a value is ours, such as `_artifact` | tag |
| Kit | A folder that works as it is and that a team copies and changes | template, starter |
| Package | The skill and the MCP server together, for one agent program | plugin |

"Pipeline" is not a word here: see [[D-links-are-the-pipeline]]. The words Tracked file and Cell address come with the change `track-a-folder`.
