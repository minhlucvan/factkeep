# Design

## The rule for one file

A file **follows** one version of its page:

| The page | The file follows |
| --- | --- |
| was never approved | the newest version |
| has an approved version | the newest approved one |
| had a yes, and all of them were taken back | nothing, so the file stays |
| has a yes to its move to the trash | the trash |

What happens then depends on who made the text in the file.

| The text in the file | The followed version is newer | The followed version is older |
| --- | --- | --- |
| The program wrote it | written | written |
| A person typed it, and it was sent | written | not touched, and named as not approved |
| A person typed it, and it was not sent yet | sent first, and joined with what waits | the same |

## Decisions

1. **The record knows two versions of a page, and who wrote the file.** Today it has `page`, the newest text, and `both`, what the two sides had last. New are `follows`, the version above, and beside `both` whether the program wrote it. `both` keeps its meaning: what stood in the file when a round last left it.
2. **The step for one file gets one more text.** The file against `both` says whether a person typed. `follows` against `both` says whether there is something to write. The newest text matters only when the file is sent. `step` stays a pure function in `crates/core/src/folder`, and a table in its test names every case.
3. **A file that is sent is joined with what waits.** The file still has the approved text, so its change does not rest on the newest version. Sent as it is, it would silently undo the change that waits. So the joining takes the approved text as the common one. Its result goes only into the page, because it holds words that nobody approved, and `both` is then the text of the file. That text is no version of its own, so the record keeps it as the common one for the next change. Else the second save in the same line would already ask a person.
4. **`FORMAT` of the record goes up to 2.** An older program would take the waiting text for a new one and write it. The new program reads format 1.
5. **Who wrote the text, in a record of format 1.** It does not say. The version in `both` says whether it came from a folder. If so, the text counts as typed, and else as written by the program. So in doubt a file stays.
6. **A decision makes a page news.** A round reads what changed in the space, and a decision is a fact there, at `Review::decision_key`. So is what a mandate settled, at `Ruling::key`. If one is about a page of the record, the versions and decisions of that page are read again. The first round of format 2 does this for all pages, in calls of 100.
7. **One rule says what is approved.** The parts are in `crates/core`: `approval` with `by_a_person`, `yes_counts` for a page that moved, and `accepted_by` for a mandate. The function that joins them goes there too, and the index of `crates/team` uses the same one. Rejected: a new address of the server that tells the program what counts. The program now checks by itself, and it would need a new server.
8. **The first yes can take text out of a file.** If someone approves an older version than the file has, the file goes back to it. It counts among the many texts that need the word of a person.
9. **`FolderRound` gets `kept_back` and `not_approved`,** lists of pages like `apart`. An older program leaves them out. A page with a waiting change is in `kept_back` and not in `apart`. All three together count towards the 1,000 pages that a round names at most. An answer changes what the file should have without a new version of the page. So the server says `changed` for such a page if somebody decided about it after the round.
10. **The page says it in the line that it has already,** beside when the folder was looked at. There is no new box. In 0.2.0 that line is "Saved in the folder shop", which would be wrong here, so other words stand in its place.

Rejected as a whole: to write the new text with a line on top that it waits, and to hold back only what an agent changed. The reasons stand in `proposal.md`.

## Risks

- **A file stays old, and the person does not know why.** The command and the page say it, and Today has the change.
- **More reads in each round.** Only pages with news are read again. The first round reads all. It is measured with 5,000 notes, as in `docs/limits.md`.
- **Two programs of different age on two computers.** The old one still writes waiting text on its own computer. It changes nothing on the other one.
- **A round is stopped after it wrote a file for the first time, and before it wrote that down.** If the page then gets another text, nobody can say who wrote the file. So it stays, and a person is asked. If the page moves away before the next round, the file comes in as a page of its own. 0.2.0 does the same.
