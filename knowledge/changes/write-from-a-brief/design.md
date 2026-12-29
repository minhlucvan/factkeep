# Design

## Decisions

1. **A brief is a task,** with `Task.brief`. Then claims, limits, rights and the history are those of tasks, and any agent can do it. Rejected: a new kind of value with a second way to claim.
2. **Two tasks, not one.** The first suggests and may write nothing. When the person has chosen, a second one writes, with the place as its scope, the pages as its results and a yes for each. So the agent that thinks about the list cannot already write.
3. **The person chooses the pages, not the agent.** The second task takes the list that the person sent, each page at the place or below it.
4. **A task for the person comes along:** to read the drafts. It comes after the writing.
5. **What the agent does not know it asks in the draft,** as a thread that names the person.
6. **Off is said before.** `quiet` is true if the server has not heard of the agent for more than 26 hours, or never.
7. **The place must be there:** a page that the person may read, or an address with such pages below it. So a closed place and one that does not exist get the same answer. Without a place, the server chooses a free address at the top from the first six words, and the answer names it. The person names no address, so the answer tells no more about a closed place than a new page does: that a name is taken.
8. **Whoever reads the drafts does not wait for their yes.** The task of the person begins when the pages are written, unlike other work that comes after a task with a yes.
9. **The task that writes hands in the chosen pages and nothing else:** no fact, no other page and no more tasks.
10. **It is no task to move by hand.** Changing, writing and dropping go through the brief, so that both tasks stay together.

## Addresses

`POST /v1/do/brief.ask`

```json
{"text": "We open a shop in Porto. I need all that the team must know.", "place": "shop/porto", "for": "agents/writer"}
{"brief": "sys/tasks/51d0", "version": 1, "is": "asked", "text": "We open a shop in Porto. …", "place": "shop/porto",
 "for": "agents/writer", "heard_at": "2026-12-27T08:00:00Z", "quiet": true, "pages": []}
```

Without `place` the pages go to a new place, such as `we-open-a-shop-in-porto`.

`GET /v1/brief?brief=sys/tasks/51d0` gives the same shape at any time. `is` goes from `asked` over `thinks`, `suggested` and `writes` to `written`.

`POST /v1/do/brief.suggest`, by the agent that holds it:

```json
{"held": {"task": "sys/tasks/51d0", "claim": 2}, "pages": [{"key": "shop/porto/plan", "title": "Plan", "about": "Who does what until May"}]}
```

`POST /v1/do/brief.change` with `{"brief", "saw", "text"}` asks again. `POST /v1/do/brief.write` with `{"brief", "saw", "pages"}` begins the writing. `POST /v1/do/brief.drop` with `{"brief", "saw"}` takes all of it away. Each gives the brief.

`GET /v1/briefs` gives `{"briefs": […]}`: those of whoever asks that are `asked`, `thinks` or `suggested`, the newest first, at most 20. Those that are `suggested` stand in `briefs` of `GET /v1/today` too.
