# Design

## Decisions

1. **To take back is one more version of the decision.** `Act::TakeBack` says that what was decided last does not count. What was said stays in the history. `Review.left` names the version that is approved after that, so a page that had an older yes has that again. Rejected: to remove the decision, because nothing stored is removed.
2. **Only the newest decision, only one's own, and only while nothing followed.** A yes that work has used, or a no whose task somebody claimed again, is not taken back. The refusal says what followed.
3. **A yes that put a draft in its place** is taken back by the trash for the new page, if nobody changed it since. The draft waits again.
4. **What waits is asked for one by one.** A list of 50 with every change would be slow, and a person looks at one at a time.
5. **The count.** The inbox lists every proposed page that nobody decided about, and that was read as "waits for a yes". Today counts only what needs one: a page that nobody ever approved needs none. An accepted scenario promises the list, so it stays, and `needs_yes_total` beside it counts by the rule of Today.

6. **The rule of taking back lives in one place** (`that_stand` in the core), and every reader of decisions goes through it.
7. **A program from before reads a refusal.** 0.1 leaves out a decision that it cannot read, so with a new word in the stored value it would count the yes that was taken back. So the value is a refusal as 0.1 writes it, and the status `superseded` of its fact says that it takes back what was said. The version that is approved after it stands in the evidence.
8. **What is put aside is no fact.** It stays with the server, beside what a person has seen. So nobody else learns of it, and no backup of the facts tells of it.
9. **A past day is worked out from the history.** Nothing new is stored for it. Titles are those of the versions of that day.
10. **A day is one of the person's clock.** They send how many minutes it is ahead of UTC. East of UTC the day before is over there while it still goes on in UTC. It is kept with what was put aside, so that this comes back at midnight there. Rejected: to answer for the running UTC day too, because then a day would mix two of theirs.
11. **A group has no yes of its own.** The server says which small changes are alike: the same properties, by one agent, at most three, on approved pages, with nothing resting on them. The person says yes to each that they ticked, with its own version and what was shown. Rejected: one request for all, because then one that changed meanwhile would stop or slip past the others.
12. **The day for which a person takes a task is theirs alone.** It is kept beside what they put aside. The last day of the task stays, because others read that. Rejected: to set `until`, which tells everyone and loses the real last day.

## Addresses

`GET /v1/today` stays, and gets `mentions` and `mentions_total`.

`GET /v1/today/one?key=shop/launch` gives one thing that waits.

```json
{"kind": "page", "key": "shop/launch", "version": 9, "title": "Launch", "by": "agents/stock", "at": "2026-12-29T09:00:00Z",
 "before": 7, "changes": [{"property": "shops", "called": "Shops now", "type": "number", "before": "42", "after": "40"}, {"before": "We open in May.", "after": "We open in June."}],
 "more": 0, "reason": "Two shops closed", "reaches": [{"key": "shop/plan", "version": 3}], "reaches_total": 1, "shown": "5f1c"}
```

A change of a property has `called`, what its page calls it, and `type` and `unit` if somebody said them. So have the `values` that changed in a page, in Today, in the journal and in what a mandate accepted.

Its answer also has `shown`. Give it to `page.decide`, so that a yes counts only for what the person saw.

`from` has what the new version rests on, and `holds_up` the tasks that wait for a yes: `[{"task": "sys/tasks/51d0", "title": "Send it", "for": "agents/writer"}]`. Either is left out if it is empty.

`GET /v1/today/alike` gives small changes that can be looked at together. Each in `of` has the shape of `GET /v1/today/one`, with its own `shown` for `page.decide`.

```json
{"groups": [{"by": "agents/stock", "properties": ["Stock"], "of": [{"kind": "page", "key": "teas/sencha", "version": 2, "title": "Sencha", "at": "2026-12-29T09:00:00Z", "before": 1, "changes": [{"property": "Stock", "before": "42", "after": "40"}], "more": 0, "reaches_total": 0, "shown": "5f1c"}]}]}
```

`POST /v1/do/today.take`, for a task that is for whoever asks. Without `day` it is taken for no day.

```json
{"task": "sys/tasks/51d0", "day": "2026-12-29"}
{"task": "sys/tasks/51d0", "day": "2026-12-29", "undo": {"task": "sys/tasks/51d0"}}
```

`GET /v1/my-tasks` has these in `days`, `[{"task": "sys/tasks/51d0", "day": "2026-12-29"}]`. A task that is taken for a day of this week stands in `this_week`.

`POST /v1/do/today.later`. Without `until` it comes back now.

```json
{"key": "shop/launch", "version": 9, "until": "2027-01-04"}
{"key": "shop/launch", "version": 9, "until": "2027-01-04", "undo": {"key": "shop/launch", "version": 9}}
```

`GET /v1/today` has these in `aside`, each with `key`, `version`, `title` and `until`, and counts them in `aside_total`.

`GET /v1/today/past?day=2026-12-28`

```json
{"day": "2026-12-28",
 "decided": [{"at": "2026-12-28T09:12:00Z", "by": "people/ana", "act": "did", "title": "The launch", "pages": [{"key": "shop/launch", "version": 7}], "judged": "approved"}],
 "decided_total": 1, "finished": [], "finished_total": 0,
 "without": [{"mandate": "mandates/tea", "title": "Prices of tea", "accepted": 2, "some": [{"key": "shop/tea", "version": 4}]}]}
```

Both take `offset`, such as `420` for seven hours ahead of UTC. Without it, days are those of UTC.

It is an address of its own, because it shares no field with `GET /v1/today`.

`POST /v1/do/page.decide` stays: `approve`, or `refuse` with `text` to send it back. Its answer names `decision`.

`POST /v1/do/page.take_back`

```json
{"key": "shop/launch", "decision": 5}
{"key": "shop/launch", "version": 9}
```
