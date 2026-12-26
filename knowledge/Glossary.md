# Glossary

One word for each thing, in code, specs and talk.

| Word | Meaning | Not |
| --- | --- | --- |
| Fact | A value with its kind, status and what it rests on | memory, entry |
| Record | One stored version of a fact | row |
| Key | The name of a fact | id, path |
| Scope | A key and everything below it | namespace, folder |
| Version | The count of a key's records, from 1 | revision |
| Commit | One all-or-nothing write to a store | transaction, save |
| Rests on | The exact versions a fact was built from | depends, cites |
| Stale | Something it rests on has moved | expired, dirty |
| Store | A place that keeps records | backend, database |
| Account | A customer or tenant. Nothing crosses it | workspace |
| Space | A scope that one agent, team or project writes to. It is no wall before there is a sign-in | bucket |
| Valid date | When a fact was true | effective date |
| Public date | When anyone could have known it | published, released |
| Recorded date | When the store wrote it down. Only the store sets it | created, timestamp |
| Past view | The facts of an earlier point, read-only | snapshot, backup |
| As of | A past view by recorded date: what we knew | |
| Public by | A past view by public date: what anyone could know | |
| Evidence | A source, and its exact words if it has words | citation |
| Due | When someone must look again | expiry |
| Review | The list of facts that need attention, with reasons | audit |
| Artifact | A document, page, table, data, file or folder made from facts. It is a fact itself | work, output |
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
| Page of a scope | The artifact `how-we-work` in a scope, which says how work is done there | rulebook, guideline |
| Tip | What an agent learned: when it applies, what to do, why, and what would show that it is wrong | lesson, playbook, note |
| Playbook | How a kind of work is done: its steps, who does each, and where a person must say yes. It owns no outcome. **Not built yet:** it comes with the change `run-playbooks` | workflow, team play, routine |
| Run | One use of a playbook in one scope. **Not built yet:** it comes with the change `run-playbooks` | instance, process |
| Record of a tip | How many judged tasks used it, and how many of them it helped. It is counted, never written. Say "record" alone only for a version of a fact | score, rating |
| Agent | A folder with instructions, below `agents/`, whose approved version works | bot, assistant |
| Instance | One running copy of an agent | worker, process |
| Claim | The right of one instance to work on a task until a time | lease |
| Lock | What a claimed task holds, so that no other task changes it | mutex |
| Inbox | The tasks that an agent can claim now, and those it holds | queue |
| Outbox | The tasks that an agent asked for, and what it made that waits for approval | sent |
| Ledger | The one place where the facts of a workspace are decided: the store of its server | master, primary |
| Edge | A store that holds a copy of one scope of a ledger. Only `factkeep edge` writes it | mirror, replica |
| Rule of a folder | Which parts of a folder on a computer come into a space, and what stays out. It counts after a person approved it | mapping, config |
| Round | One look at a folder and its pages, that puts both in step | pass, cycle |
| Workspace | One store with its files and keys. On a computer, the folder of a pulled task | tenant, project |
| Space | What people call a workspace on a server. It has a name for them, and an address that says nothing about it | room, organisation |
| Mark | The single name that starts with `_` and says that a value is ours, such as `_artifact` | tag |
| Kit | A folder that works as it is and that a team copies and changes | template, starter |
| Package | The skill and the MCP server together, for one agent program | plugin |

"Pipeline" is not a word here: see [[D-links-are-the-pipeline]]. The words Tracked file and Cell address come with the change `track-a-folder`.
