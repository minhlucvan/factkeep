# Design

## Decisions

1. **Where it stands is not what it may change.** `Task.page` is new, and `scope` stays the wall of the work. Without `page`, a task stands on the page of its scope. `on_no_page` says that a person took it from there. Rejected: to move `scope` along. A move for order would then open or close pages to an agent.
2. **A person begins by a mark, not by a claim.** `Task.begun` names the person and the moment, and the state stays `Open`. Rejected: a claim, because it ends by itself after hours, and a new state, because each reader of a task would have to know it.
3. **Changed words do not break the claim.** The version of a task is the number of its claim, so a change by a person would throw the agent out. The claim keeps its own number in `Claim.claim`, and whoever holds it goes on naming that. The next write of the holder drops it. `Claim.words` names the version whose words the holder follows. Rejected: to refuse a change while someone works, because then the person waits for a machine.
4. **One word for where it stands.** `Line.is` says to do, in work, waits, done or dropped. The app derives nothing from `state`, `decide` and `begun`.
5. **Its own page has the title of the task.** Both are written in one commit, by whichever way the title changes.
6. **Who may move and change:** a person whom it is for, who asked for it, or who may approve. One that is for nobody, anyone with `work`. Agents do neither: they claim and hand in.
7. **An undo is the way back as a request.** The answer of a move and of a change holds it. It names the version, so it does nothing once somebody else changed the task.

## Addresses

`GET /v1/tasks` takes more than before: `page=shop/launch` (with all below it), `for=people/tom`, `for_nobody=true`, `is=to_do`. A task on a page that the caller may not read is not in the list, and is not counted.

```json
{"tasks": [{"key": "sys/tasks/9f3c", "version": 4, "title": "Compare the prices", "for": "people/tom", "is": "in_work",
  "page": "shop/launch", "until": "2027-01-08", "begun": {"by": "people/tom", "at": "2026-12-29T09:10:00Z"},
  "asked_by": "people/ana", "made": [{"key": "shop/prices", "version": 2}],
  "state": "open", "changed_at": "2026-12-29T09:10:00Z"}]}
```

`GET /v1/my-tasks?day=2026-12-29` gives `this_week`, `later`, `asked` and `done`, each with lines as above and `…_total`.

`POST /v1/do/task.move` begins, finishes, opens again and drops.

```json
{"task": "sys/tasks/9f3c", "saw": 4, "to": "done", "note": "Two were wrong"}
{"line": {"key": "sys/tasks/9f3c", "version": 5, "is": "done"}, "undo": {"task": "sys/tasks/9f3c", "saw": 5, "to": "in_work"}}
```

`POST /v1/do/task.change` changes what is named. `null` takes a day, a page or a person away.

```json
{"task": "sys/tasks/9f3c", "saw": 5, "title": "Compare all prices", "until": null, "page": "shop/plan"}
{"line": {"key": "sys/tasks/9f3c", "version": 6}, "undo": {"task": "sys/tasks/9f3c", "saw": 6, "title": "Compare the prices",
  "until": "2027-01-08", "page": "shop/launch"}, "works_by_older": "agents/stock"}
```

`POST /v1/do/task.open_page` with `{"task", "saw"}` gives `{"line", "page": {"key", "version"}}`. A second time it gives the same page.

`POST /v1/do/task.add_result` with `{"task", "saw", "page": {"key", "version"}}` says that a page came out of a task of a person.

`task.assign` takes `page` and `until` for each new task, and a person as `for`.

An agent that holds a task gets `new_words` with `version`, `by`, `title` and `goal` when it renews, asks for its inbox or hands in. It names that version as `words` in its push if it followed them.
