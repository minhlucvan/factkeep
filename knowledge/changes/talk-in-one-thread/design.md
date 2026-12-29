# Design

## Decisions

1. **A thread is a comment with what replies to it.** `Review.to` names the thread, `Review.mentions` whom it names. A comment without `to` begins one. Rejected: a new value for threads. Refusals rest on comments, and every space of 0.1 has them.
2. **An agent is asked by a question, as now.** To name one makes the question in the same commit, with `PageQuestion.thread` and what was said before in `so_far`. That text is shown to the agent as something that was said, and never as an order.
3. **Only the first comment is open or resolved.** A reply is never open by itself, so a thread with ten replies holds a page back once.
4. **Resolved is the newest version of the first comment,** as a settled comment is now. Opened again is one more version.
5. **Who may:** speak, anyone who may read the page and has `work`. Resolve and open again, the person who began it or one who may approve, and anyone with `work` if it began as a question to an agent. `page.settle` still needs `approve`.
6. **Named people are found, not stored.** Today looks at the open threads, so nothing is left behind when one is resolved.

## Addresses

`GET /v1/page/threads?page=shop/launch` gives the open ones, and with `resolved=true` the others.

```json
{"threads": [{"thread": "sys/reviews/shop/launch/c1", "about": 7, "at": {"passage": {"quote": "42 shops"}},
  "said": [
    {"key": "sys/reviews/shop/launch/c1", "version": 1, "by": "people/ana", "at": "2026-12-29T09:00:00Z",
     "text": "Is this still right?", "mentions": ["agents/stock"]},
    {"key": "sys/tasks/77aa", "version": 3, "by": "agents/stock", "at": "2026-12-29T09:04:00Z", "text": "No, 40.",
     "is_answer": true, "rests_on": [{"key": "shop/list", "version": 12}]}],
  "asked": [], "may_resolve": true}],
 "open": 1, "resolved": 0, "newest": 7}
```

An agent that has not answered stands in `asked` with `agent`, `question`, `stage`, `heard_at` and `quiet`.

`POST /v1/do/thread.begin`

```json
{"key": "shop/launch", "saw": 7, "text": "Is this still right?", "at": {"passage": {"quote": "42 shops"}}, "mentions": ["agents/stock"]}
{"key": "shop/launch", "version": 7, "thread": "sys/reviews/shop/launch/c1", "said": "sys/reviews/shop/launch/c1", "questions": ["sys/tasks/77aa"]}
```

`POST /v1/do/thread.reply` with `{"thread", "text", "mentions"}` gives the same. `POST /v1/do/thread.resolve` and `/v1/do/thread.open_again` take `{"thread"}`. Each is the way back of the other.

An answer goes on to `question.keep` and `question.make_work` with its `key` and `version`.

In an entry of `said` with `is_answer`, `doc` is the answer as the editor shows it, `links` says where its links lead, and `kept` is the version of the page that it was put into. Only the server knows these.
