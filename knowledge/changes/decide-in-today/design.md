# Design

## Decisions

1. **To take back is one more version of the decision.** `Act::TakeBack` says that what was decided last does not count. What was said stays in the history. `Review.left` names the version that is approved after that, so a page that had an older yes has that again. Rejected: to remove the decision, because nothing stored is removed.
2. **Only the newest decision, only one's own, and only while nothing followed.** A yes that work has used, or a no whose task somebody claimed again, is not taken back. The refusal says what followed.
3. **A yes that put a draft in its place** is taken back by the trash for the new page, if nobody changed it since. The draft waits again.
4. **What waits is asked for one by one.** A list of 50 with every change would be slow, and a person looks at one at a time.
5. **The count.** The inbox lists every proposed page that nobody decided about, and that was read as "waits for a yes". Today counts only what needs one: a page that nobody ever approved needs none. An accepted scenario promises the list, so it stays, and `needs_yes_total` beside it counts by the rule of Today.

6. **The rule of taking back lives in one place** (`that_stand` in the core), and every reader of decisions goes through it. A program from before 0.2 does not know `take_back`.

## Addresses

`GET /v1/today` stays, and gets `mentions` and `mentions_total`.

`GET /v1/today/one?key=shop/launch` gives one thing that waits.

```json
{"kind": "page", "key": "shop/launch", "version": 9, "title": "Launch", "by": "agents/stock", "at": "2026-12-29T09:00:00Z",
 "before": 7, "changes": [{"property": "Shops", "before": "42", "after": "40"}, {"before": "We open in May.", "after": "We open in June."}],
 "more": 0, "reason": "Two shops closed", "reaches": [{"key": "shop/plan", "version": 3}], "reaches_total": 1}
```

`POST /v1/do/page.decide` stays: `approve`, or `refuse` with `text` to send it back. Its answer names `decision`.

`POST /v1/do/page.take_back`

```json
{"key": "shop/launch", "decision": 5}
{"key": "shop/launch", "version": 9}
```
