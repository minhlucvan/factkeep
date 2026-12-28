# Design

## Context

The index of a space holds what each fact rests on, with its source and whether that moved, and all links as they are written. Pages stand in memory as lines. The team knows in memory which task gave a fact, who decided about it, and what a mandate said.

## The shape

`GET /v1/graph?in=<place>`

| Field | What |
| --- | --- |
| `things[]` | `key`, `id`, `version`, `title`, `kind`, `place`, `icon`, `standing`, `out_of_date`, `value`, `waits_value` |
| `lines[]` | `from`, `to`: places in `things`. `kind`: `rests`, `links`, `made`, `approved`. `behind` |
| `total`, `complete`, `upto` | As in other lists |

What is different from the first sketch, and why:

1. **`version` is new.** A yes goes to the version that the person saw, so the page needs it.
2. **`out_of_date` is a flag of its own,** because a page can be approved and out of date. `standing` is `approved`, `nobody`, `waits` or `refused`. Without the last one, a page that a person refused would stand there as "Nobody looked yet". Tasks and people have no standing.
3. **Above the most there are no things at all,** and not the first ones. The view "Not connected" would else show pages whose lines were cut.
4. **`in` also gives what the things there are tied to elsewhere.** A supplier in another place is why someone asks. `place` tells them apart. `total` counts all things of the answer, or, if none are given, those in the place.
5. **Only tasks that wrote the newest version of something in the answer.** A space can have 100,000 finished tasks, and most would stand there alone.
6. **`id` is missing** for a person without a page, and `value` for all but values. If a value waits, `value` is the approved one, or nothing if there was none, and `waits_value` the new one. Both are words, shortened as `/api/artifact` does it.
7. **`behind` is new.** A line of kind `rests` has it if it holds an older version than the newest, or one of something that is gone. So the page tells whether a thing is out of date itself or because of something below it, and draws exactly these lines red.

`made` leads from a thing to whoever wrote its newest version, and to the task in which they did. From a task it leads to whoever worked on it last. Who asked for the task has no line.

## Decisions

**Links are resolved when someone asks.** A link means another page as soon as pages come, move or change their title, so a table of ends would have to be put right with each of these. The words under which each link is looked for are already in the index, and the pages that have them in memory. `Known::leads` is the same rule that a page uses, so the graph cannot say something else. If 5,000 pages with 20,000 lines take longer than 200 ms, this decision is looked at again.

**Out of date is worked out here through all levels.** The lists mark a page only if something directly below it moved. The graph follows `rests` upward with the rule that `staleness` already has. So the graph can mark a page that a list does not. Making the lists the same is a change of its own.

*A known difference.* `staleness` promises that it travels through any number of steps. No spec says that the lists, the map or the trust page stop at the first one. Only the descriptions in `docs/openapi.json` say "something that it rests on has changed". So it is a gap and not a promise. This change leaves it as it is.

**One moment for pages and lines, a second one for tasks and decisions.** The index answers for one commit. The team can be a little further. What only one of them knows is left out, so no line leads to nothing.

**One gate, in one function.** Whether this reader may see something is asked for every thing before a line is made, also for tasks, agents and people. Lines are made only from what is left. Today every key of a space reads all of it, so the gate lets everything of the space through.

*For 0.2, when places can be closed:* the mark `out_of_date` must come only through things that this reader may see. A mark that comes from a closed thing alone would tell of it. The same holds for `behind`, and for a mandate or a task that is closed.

**The graph says the same as the page.** There are three ways to how a thing stands: a short one from the newest decision, a long one through all versions, and the one of the page itself. One test holds them together: `a_thing_stands_in_the_graph_as_on_its_page`. The words differ:

| The page says | The graph says |
| --- | --- |
| `approved` | `approved`, with a line to the person |
| `accepted` | `approved`, with a line to the mandate |
| `refused` | `refused` |
| `waiting` | `waits` or `nobody` |
| `let_on` | `waits` |

- The page has one word for what waits and for what nobody looked at. The test compares what it says besides: if the page names an approved version before, or what a mandate said, the graph never says `nobody`.
- For a yes from before a page came to a place that agents work by, the page says only `waiting`. The graph says `waits`.
- `let_on` is not in the test. Only what a run makes can stand like that, and nobody can say it about another page.

## Limits

The most is 2,000 things for now, because of the browser. In Chrome on one Mac, without the graphics card and with four lines for each thing, the graph was open after 3.8 s with 2,000 things and moved with about 30 pictures a second. With 1,000 it took 1.3 s and moved with 50, and with 5,000 it took 21 s and moved with 13. The number is also in `docs/limits.md`.

The server, built for release, on the same Mac, with an invented space. Each page had three links and rested on one value. The first number is the first answer after a start, the second the median of the next 11.

| Things | Lines | Time | Size | Memory of the server |
| --- | --- | --- | --- | --- |
| 1,102 | 5,397 | 23 ms, 12 ms | 328 KB | from 21 to 30 MB |
| 1,982 | 9,875 | 41 ms, 23 ms | 605 KB | from 23 to 39 MB |
| 5,502, with a higher limit | 25,797 | 99 ms, 67 ms | 1.6 MB | from 28 to 60 MB |
| 1,676, one place of the 5,500 | 1,955 | 68 ms, 40 ms | 280 KB | from 28 to 56 MB |

So links stay resolved when someone asks: that takes less than the 200 ms from above. The values were single numbers. A value can have 2,000 characters, and then the answer is larger.

## Risks

- **The browser can be slower than the server.** The drawing compares each thing with each other. If it is slow with fewer things than the server gives, the smaller number counts.
- **The first request after a start** waits for the team to read its store, as every first request that needs it.
