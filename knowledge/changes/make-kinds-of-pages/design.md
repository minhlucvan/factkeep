# Design

The type of `describe-properties`, sections 2, 5, 6 and 9, is the ground. This says what is new or different. The shapes stand in `crates/team/src/shapes/kinds.rs`, and `crates/team/src/shapes/kinds/examples.json` has a true example of each question and answer.

## 1. Where a kind stands

| What | Where |
| --- | --- |
| Name, sign, colour, cover, what it is for | The page `types/variety` |
| What it has, what it does, who works with it, where its card stands | Beside it, in `types/variety/collection.views` |
| How a new one begins | The page `types/variety/begins` |

A folder gives its pages a kind with `gives`. A page says its own with the word `type`. Which one counts is `type_of` in `crates/core/src/types.rs`, with two lines before it: **a policy and a mandate are known by their place.**

## 2. Kinds with Factkeep

`standard()` in `crates/core/src/page_kinds.rs` has them. The first change of one writes its page and its properties in one commit. From then on people can add things to it and change what has no lock. What has a lock is read from the program, so a file that says something else about it changes nothing.

Notes of today that say `type: decision` are decisions now. Their words in the file stay, and the properties of these kinds have words of their own (`decided_by`, not `about`), so no value of an old note gets a new meaning.

## 3. Which values are taken

The rule gets the fields before and after a write, the properties of the kind, and what is known of the pages at the ends of links. It names each value that is **new or changed** and does not fit.

| Kind of value | Fits |
| --- | --- |
| Choice, status, several | A word of a choice, also an older one. Without choices, all |
| Number | A plain number, between the least and the most |
| Day | `2026-02-06`, with a time where a time belongs |
| Yes or no | `true`, `false` |
| Page | A page of the kind. If nobody knows the page yet, it is taken |
| Needed | Taking the value away is refused. A new page may lack it, and says so |

- **Where:** in the team, before each write that brings a page: app, HTTP, MCP, command line and folder. So no way in can forget it.
- **A page that gets another kind** is not refused for its old values. They are marked.
- **A folder that is followed:** a file with such a value is not taken, and the round says why, as for each file that cannot be taken. The file on the disk stays as the person wrote it.
- **The change of a kind refuses nothing** and says how many values do not fit any more.
- **Agents** cannot change what pages say through a kind: they may add a thing, a choice, a limit and a sentence. The rest is for people.

**A refused value costs no text.** `page.save` and the save of the app write the page with the value of before, and name what was not taken in `not_taken`. A hand-in, `page.set` and `page.save` with `edits` are refused as a whole, because whoever sends them still has all of it.

The refusal has the code `does_not_fit` and in `values` one sentence for each, such as "Germination goes from 0 to 100".

## 4. Addresses

| Address | Who | What |
| --- | --- | --- |
| `GET /v1/kinds` | `read` | All kinds for the map, the list and each page of a kind |
| `POST /v1/do/kind.make` | `work` | An empty one, one by its name, by a sentence, or like another one |
| `POST /v1/do/kind.change` | `work` | What it does, who works with it, where its card stands |
| `POST /v1/do/collection.change` in `types/variety` | `work` | What it has. New: `add`, `bring_back`, `needed`, `limits`, `choices`, `leads_to`. In a folder: `gives` |
| `POST /v1/do/kind.take_set`, `kind.put_back` | `work` | A ready-made set, and one step back |
| `POST /v1/do/page.begin` | `work` | A page of a kind with its text, its sign and its word |
| `GET /v1/rows` with `in=types/variety` | `read` | The pages of this kind, wherever they stand, in the views of the kind |

A page is renamed, thrown away and brought back as every page. For the five of Factkeep that is refused.

**A page says more,** in the app and in `GET /v1/page`:

| Field | Holds |
| --- | --- |
| `kind` | Which one, or nothing |
| `led_here` | The pages that lead to it, for each kind and property |
| `properties.list[]` | Also what the kind has and the page has not, with `held: null` and `missing: true`. New in each line: `has` with `id`, `type`, `choices`, `min`, `max`, `to`, `needed` and `locked`, and `fits` with a sentence if the value does not. What Factkeep needs of a task or a mandate does not stand in the text, so it is not told as missing |

## 5. What a reader may not see

This release has no closed places inside a space. A reader sees all pages of a space, and nothing of another one. `led_here`, the number of pages and the pages at the ends of links go through one function that asks what this reader may see, so that the walls of the next release have one place to stand. A page in the trash is not told.

## 6. A kind in a sentence

"A customer has an address, a contact person and a next visit." is read without an agent: the name before `has`, the things behind it, and the type by a few words such as `date`, `price` or `person`. Each further sentence becomes something that the kind does. It is a beginning, and a person sees and changes it right away. It reads English only, and says so if it finds nothing.
