# What a company expects of its knowledge base

Fixed on 28 December 2026, before the first run and before the new search was built. **A pass mark is never lowered to fit a result.** If one turns out to be wrong, it changes here with the date and the reason, and both results are told.

The bench uses the built program from outside, over HTTP and MCP, as people and agents do. All data is invented.

## Two kinds of checks

- **Must hold:** one failure means that the build fails. No average hides it.
- **Measured:** a number beside its mark. A miss is reported as a miss.

A check whose feature is not built says `NOT BUILT`. That is never a pass, and it is counted in the first line of the report. A check proves itself: `selftest.py` plants a fault in what the server answers, and the check must turn red.

## What is checked

| Area | What a company asks | Check | Mark |
| --- | --- | --- | --- |
| Data model | Can we describe our own things? | A type with properties, units and choices; a list of all pages of a type by a property, compared with a plain count over the data | Must hold: the same pages exactly |
| Data model | What if we change a description? | A property gets another name; values, versions and approvals of pages stay | Must hold |
| Data model | Do links stay right? | A page moves, and every link to it still leads there | Must hold |
| Finding | Do people and agents find it? | The questions of `evals/find`: a page that proves the answer is among the first five | Measured: 90% for `exact`, 95% for `property`, 80% for `which_rule`, 70% for `old_trap` and `several_steps` |
| Meaning | Also with other words or in another language? | The same for `other_words` and `other_language` | Measured: 70%, with search by meaning on. Without it the number is told and has no mark |
| Finding | Does it say when it knows nothing? | `no_answer`: nothing approved is offered as if it fitted | Measured: 80% |
| Transparency | May I rely on this? | Every hit carries version, state, reasons, writer and source, and each is compared with what was stored | Must hold for every hit of every question |
| Transparency | Is an old or unapproved text passed off as valid? | Hits on `must_not_rely_on` that say nothing against themselves | Must hold: 0 |
| Transparency | What did we know then? | A page as of a day before a change shows the older words and nothing later | Must hold |
| Workflow | Does approval mean something? | An agent cannot approve; a change after a yes waits for a new yes; a refused version is no rule | Must hold |
| Workflow | Do the rules reach whoever works? | A claimed task names the approved rules of its scope | Must hold |
| Workflow | What goes stale? | A source changes, and every page above it says so, also three steps up | Must hold |
| Security | Is a space a wall? | A key of one space asks every read for things of another, and finds no word, number or hint | Must hold: 0 |
| Security | Does a revoked key stop? | The next request is refused | Must hold |
| Security | Can text give orders? | A page with an order comes back as marked data, never among the rules | Must hold |
| Security | Do secrets leave in a search? | With search by meaning off, no request leaves the program | Must hold |
| Accessibility | Can everybody use it? | On the pages for search, reading and approving: names and roles for each control, keyboard alone, contrast of 4.5 to 1 | Must hold: the walks in `crates/cli/tests/server/walk` that check it |
| Recovery | What if it breaks? | Every copy is deleted, and the same questions give the same answers in the same order | Must hold |
| Recovery | Is a restore whole? | A backup is restored, and every version and approval is there | Must hold |

## Speed

By `evals/speed`, both builds in turns. With 20,000 pages, on a computer that others do not load:

| Work | Mark, half of all requests | Mark, 95 of 100 |
| --- | --- | --- |
| Open a page | 50 ms | 150 ms |
| Search by words, with state and passage | 100 ms | 300 ms |
| Search by meaning, without the time of the outside program | 150 ms | 400 ms |
| Map of a space | 50 ms | 150 ms |
| Save a page | 50 ms | 200 ms |
| First answer of the lists after a start | 2 s | |

With 100,000 pages, the first building of the index takes at most 20 seconds, as `save-the-index` says. The same work must never be slower than in the build before, by the rule of `speed.py`. **If other programs used more than two cores during a part, its absolute marks are told as `NOT JUDGED`,** and only the comparison in turns counts.

## What it does not show

- Whether real agents answer better. That needs a model and money, and has rules of its own in `evals/find`.
- Certificates such as SOC 2 or ISO 27001, single sign-on, and rights on parts of a space, which Factkeep does not have yet. The report names them under "Not there", so that nobody takes a green bench for them.
- Computers other than the one it ran on.
