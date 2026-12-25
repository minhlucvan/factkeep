# Verification

On 26 December 2026 a work was renamed to an artifact, and `_work` to `_artifact`. The runs below are from before that and keep the old names, unless they say otherwise.

## Red

The page and the server existed as stubs. `cargo test -p factkeep-review`:

```text
test a_copied_approval_does_not_count ... FAILED
test a_huge_work_is_offered_as_a_download ... FAILED
test a_large_file_must_match_its_hash ... FAILED
test a_long_table_is_whole ... FAILED
test a_moved_source_blocks_approval ... FAILED
test a_new_start_still_trusts_the_same_key ... FAILED
test a_number_shows_its_source ... FAILED
test a_page_is_sent_without_any_rights ... FAILED
test a_refusal_and_its_comment_reach_the_agent ... FAILED
test a_refusal_needs_a_reason ... FAILED
test a_settled_comment_stays_in_the_history ... FAILED
test a_shared_seal_key_is_refused ... FAILED
test an_altered_work_loses_its_approval ... FAILED
test an_invented_approval_does_not_count ... FAILED
test an_old_version_cannot_be_approved ... FAILED
test an_svg_is_a_page_and_only_known_images_are_images ... FAILED
test another_host_name_is_refused ... FAILED
test another_website_cannot_decide ... FAILED
test comments_stay_or_are_listed_as_lost ... FAILED
test data_needs_the_secret ... FAILED
test deciding_the_same_thing_twice_changes_nothing ... FAILED
test each_start_has_its_own_secret_on_this_computer_only ... FAILED
test home_shows_where_each_work_stands ... FAILED
test no_path_leaves_the_app ... FAILED
test odd_requests_get_a_clear_answer_and_the_app_goes_on ... FAILED
test only_what_changed_is_marked ... FAILED
test stopping_the_app_frees_its_port_and_a_taken_port_is_explained ... FAILED
test stored_scripts_stay_data ... FAILED
```

The tests for the security review, before its fixes. Each ran in a process of its own, because one of them ended the program:

```text
FAILED a_change_outside_the_text_is_named
ok     a_comment_belongs_to_one_fact
FAILED a_header_without_end_is_refused: no answer in 25 s
FAILED a_page_cannot_open_connections
FAILED a_person_can_always_comment
FAILED a_pipe_or_a_link_is_no_file: no answer in 25 s
FAILED a_seal_key_that_others_could_plant_is_refused
FAILED a_small_work_cannot_fill_the_memory
ok     a_source_that_moves_while_approving_stops_the_approval
ok     an_altered_comment_is_not_confirmed
FAILED an_approval_counts_in_one_store_only
FAILED everything_that_is_stored_can_be_read
FAILED no_program_can_stop_the_app_without_the_secret: the app ended: memory allocation of 1000000000000000 bytes failed
FAILED nothing_the_person_asked_leaves_the_home_page
FAILED settling_never_signs_an_agents_words
FAILED the_persons_comment_is_never_buried
FAILED words_that_the_page_leaves_out_are_listed
```

The three that passed are for rules that already held and that no test guarded. Four tests came with the breaks below: an unclear length, a part of the secret, a silent connection, and more cases of the changes that must be named. The rules they test were already written, so only the breaks show that they can fail.

After the vault store was merged in, the tests for facts that cannot be read:

```text
test one_broken_fact_does_not_hide_the_others ... FAILED
test a_source_that_cannot_be_read_is_named_with_the_fix ... FAILED
test a_decision_that_cannot_be_read_is_not_taken_for_none ... FAILED
test days_are_those_of_the_store ... FAILED
test a_removed_fact_is_not_shown_as_present ... FAILED
```

After writers were merged in:

```text
test what_the_person_does_carries_their_name ... FAILED
test every_version_says_who_wrote_it ... FAILED
test a_name_that_no_store_takes_is_refused_at_the_start ... FAILED
```

`a_name_never_counts_as_approval` passed at once, because the seal already decides. The break "a name counts as a seal" shows that it can fail.

`a_removed_fact_is_not_shown_as_present` was found by the trial over a real vault. The memory store cannot remove a fact, so no test had shown it.

## Green

`cargo xtask verify`:

```text
== format
== lint
== checks
== tests
439 tests passed, 0 failed, 6 ignored; of these the review crate has 62 and the core 55
== specs
Totals: 12 passed, 0 failed (12 items)
verify passed
```

One test had to change with the behaviour: `home_shows_where_each_work_stands` expected four works, and now expects the fifth, which an agent had set aside. It no longer disappears.

## Broken on purpose

In a copy, one at a time, each against all tests of the crate.

54 breaks: Sec-Fetch-Site ignored; a pipe is read; a post without Origin; a secret of the same start; an agent settles a comment; any Origin; any content type; any host; any seal holds; app can be framed; approval though sources moved; bytes of a file not checked; chunked body taken; comment on a deeper fact taken; content sent as itself; content shown, not saved; cut value not said; endless header; endless request; evidence change not named; form change not named; frame without sandbox; header sent twice; heavy work drawn; hidden words not listed; inline scripts allowed; link tags kept; next number after the last; no secret needed; old connections kept; old version decided; old version too large, not said; person's comments cut; place not looked for; refusal without a reason; seal key in an open folder; seal key made readable; seal key may be a link; seal key readable by others; seal leaves out the review; seal leaves out the store; seal leaves out the version; seal leaves out the work; set aside not said; settling keeps an agent's words; settling signs an agent's words; source change not named; source changed unseen, not said; sources may move while approving; status change not named; text change not named; title change not named; two lengths; value change not named. All are caught now. At first 11 of them were not: a secret of the same start; chunked body taken; comment on a deeper fact taken; endless header; old connections kept; seal key may be a link; settling keeps an agent's words; source change not named; source changed unseen, not said; status change not named; two lengths. Each has a test since then. An earlier round had also missed "sources may move while approving" and "seal leaves out the review".

Not every break was run again after the last tests were added. Those tests only add checks, and the code did not change.

After the merge, 10 more, all caught: one bad fact closes all; unchecked only one level up; approve around a bad source; decide around a bad decision; bad decision not marked on the first page; removed fact taken as present; removed source not said; removal not heard by an open page; bad facts not listed; the store's days ignored.

With writers, 6 more, all caught: a name counts as a seal; the app writes no name; any name taken at the start; writer of a version or a comment not sent; writer of the latest version shown for the one that was used.

## Over the real stores

A program outside the repository opened the app over a vault in Git and over an SQLite file, with the facts and the second actor of the example.

| What | Result |
| --- | --- |
| Journey 3 over the vault, in the browser | Refused, repaired, settled and approved. Each step is a commit |
| Journey 3 over SQLite, by HTTP requests | The same |
| A note gets a date that is no date, with a script in it | Named with file, line and fix. The script is text. Three works "cannot be checked", the rest are listed |
| The note is mended while the page is open | The page offers the new state |
| A note gets an unknown status | The fact is gone from the store, and the app says so |
| An agent approves with plain Git, in a vault whose Git name is the person's | The work still waits: "1 decision was written without your seal and does not count" |
| Dates in a browser at +07:00 | The vault, set to +07:00, shows 22:35. SQLite, at UTC, shows 15:35 |

## In the browser

The real page of the example `demo`, in the Chromium of the Claude app, on macOS. A second actor in the same program reads only stored records.

| What | Result |
| --- | --- |
| Press Search 41,200, read its source, comment and refuse | Written in one step. Home lists it under what agents must fix |
| The actor finds the refusal, corrects the fact and writes version 2 | About 6 seconds later a bar offers the new version. Nothing moves under the reader |
| Look at version 2 | 39,800 with 41,200 struck out, 24.15 for 25.00, the comment "then 41,200, now 39,800" |
| Settle and approve version 2 | Approved. Done again on the last build, where a script pressed these two buttons |
| The same by keyboard only, dark | Works. One press used a focus set by a script |
| Phone width, 390 px | No sideways scrolling, and the decision stays in reach |
| Scripts in titles, values, comments, documents, SVG and HTML | Shown as text or as a dead page. No request left the app |
| Links, forms and frames inside the HTML page | Blocked, and the app says how to get the page back |
| A page on 127.0.0.1:4688 posts, reads, frames and guesses | All failed, and the work still waited |
| A hidden change of title, text and link definition | Named above and below the text |
| 20,000 rows; 20,000 paragraphs with 2,000 changes; 9 MB | 0.14 s; 0.76 s; offered as a download (a debug build) |

Pictures: `docs/review-app`. The website, one link in the frame and the sizes were run again on the last build, because the server is new. The form and the other links were pressed only before the security fixes; the rules that stop them did not change.

## Security review

By an agent that did not write the code, with working proofs. It confirmed the seal, the rules for deciding, the checks on requests and the handling of paths. What it found:

| Weight | Finding | Outcome |
| --- | --- | --- |
| High | Any local program could end or stall the server | Own reader with limits |
| High | A program that had the port earlier could own the address in the browser | Port 0 advised. Remains with a fixed port |
| High | "Nothing changed" was shown when the title, value or reasons had | Every change is named |
| High | Text could be approved without being shown | Left-out words listed, all that is stored can be read. Remains for words hidden by the style of an HTML page |
| Medium | An approval counted in another store | The seal covers the store's name |
| Medium | A comment with the highest number stopped all later ones | First free number |
| Medium | A thousand comments buried the person's | The person's are always shown |
| Medium | Small works that grow with the square of their size | Weighed before they are read |
| Medium | A pipe in the folder of files hung the app | Only plain files, up to 200 MB |
| Medium | Settling sealed an agent's words | A record of the person's own |
| Low | Unconfirmed author pushed out of sight; home trusted unsealed records; a source named `constructor`; early connections; a planted key file | Fixed. The early connection was not seen in this browser |

A second review looked at the fixes: see below.

## Not run

- `cargo deny`: it is not installed here. The licences of all 90 outside crates were read from `cargo metadata`, and `deny.toml` allows each. Its list of known flaws was not consulted.
- Safari, Firefox, a real phone, a screen reader, Linux and Windows. On Windows nothing checks who can read the seal key.

## The command

Before `factkeep review` was there:

```text
test a_start_that_makes_no_sense_is_refused ... FAILED
test the_link_is_not_given_to_a_program ... FAILED
test a_person_decides_and_the_next_start_still_knows ... FAILED
```

The tests start the built program at a terminal that `script` makes, and speak to it over HTTP. 7 breaks, all caught: the link is given to a program; the store is named as typed; every store has one name; a past view is taken; any name is taken; the key is made in the project; a wrong folder of files is taken. The third was missed at first, so the test now also opens a copy of the store, where the approval must not count.

`docs/review.md` was followed by hand in an empty folder with an empty home, in the same Chromium: the work waited, `20 dollars` led to its fact, and a refusal with a comment was found by `factkeep find --scope reviews`.

Not run: `cargo deny`, which is not installed here. Read from `cargo metadata` and the licence files instead: `pulldown-cmark` is MIT, `sha2` is MIT or Apache-2.0, and each crate that they use can be had under MIT. `deny.toml` allows both. Known flaws and withdrawn versions were not checked.

Not tried: the command on Linux and Windows.

## Second security review

By another agent that did not write the code, with programs that show each finding. It found no way to forge a seal, to run stored script, or to read without the secret. Each finding became a test that failed first, except the two that only a browser shows.

```text
second_look:   test result: FAILED. 0 passed; 12 failed
core:          test result: FAILED. 54 passed; 5 failed
command line:  test a_commit_that_is_amended_is_not_approved_unseen ... FAILED
```

| Weight | Finding | Outcome |
| --- | --- | --- |
| High | An approval sealed what the store held then, not what was shown | The page sends back the name of what it showed. Tested with `git commit --amend` in a vault |
| High | "Nothing changed" was said about another kind of value, order, chart or place of a citation | Each is named. If nothing can be named, the page says that |
| High | Signs such as `&Pay;`, and words shown elsewhere, covered for hidden words | The parser says which part of the source is shown. All the rest is looked at |
| High | Status, dates and how a fact is known were approved unseen | Shown below the title and with each source |
| Medium | A source changed in place kept the approval | The seal covers the direct sources |
| Medium | A link with a false secret signed the person out | A new secret is kept only if the app accepts it. Seen in the browser |
| Medium | An unsealed approval took a proposed fact off the first page | Only the person's own decisions count there |
| Low | A flood of connections cut off answers | One that is being answered never goes |
| Low | Empty links, lost strikethrough, list numbers, comments on no version, long titles, the number of sources, a connection left open, three groups of invisible characters, the owner of the key | Fixed. The connection left open, when the system has no thread to spare, has no test |

Broken on purpose: 29 rules, 28 caught. One was missed at first, about a chart that shows another table; its test is now better. The one that is still missed changes nothing: a refusal that is sealed with its sources stands all the same, because the app compares sources only for approvals.

In the browser: a false link kept the person signed in; a decision about something that changed was refused with "Open it again", and worked after that; a long title was shown in full; no sideways scrolling at 375 px. This also showed the new notes struck through, which is fixed.

What remains:

- A seal made before this change no longer counts. Nothing was released with it.
- Facts deeper than the direct sources are not in the seal. If one is changed in place, the approval stays.
- The one invisible character that gives an emoji its color is shown as it is, but only right after an emoji.
- A flood of connections can still cut off a request that is arriving: 10 of 300 in the reviewer's trial.

## Third review

The same reviewer looked at the fixes and would merge them. 1,500,000 random documents hid no word. Each point below had a failing test first:

```text
the_first_start_works_where_folders_are_shared ... FAILED
an_edit_that_is_not_committed_can_be_put_right ... FAILED
who_does_not_know_the_secret_makes_room ... FAILED
```

| Finding | Outcome |
| --- | --- |
| With `umask 002` the first start always failed | The app makes its folder for the person only |
| Programs that do not read their answers kept the person out | Only a request with the secret, or for an open frame, keeps its place |
| Approving a note with an edit that is not committed gave 500 | 409 with the same reason. The contract has an error of its own for this |
| Moving a refused work hides the refusal | In `docs/limits.md`. The moved fact does not name its old key, and a link that an agent can write must not lead to an approval |
| Whoever reads `standing` must also read `unchecked` | Said where the type is defined |

The random documents are now a test with 50,000 rounds, which takes about two seconds. It passed from the start.

## Folders, 26 December 2026

Red, before the page knew folders, `cargo test -p factkeep-review --test folder`:

```text
test a_file_that_is_missing_or_altered_is_never_shown ... FAILED
test a_changed_file_is_compared_with_the_version_before ... FAILED
test each_file_of_a_folder_can_be_opened ... FAILED
test result: FAILED. 0 passed; 3 failed
```

Each asked for an address that did not exist yet. Afterwards all three pass. In the built-in browser (Chromium, macOS) an agent's folder with two versions was opened at laptop width in dark and at 375 pixels in light: Markdown, Python, SVG and HTML files opened, changes were marked, and a comment on a file could be written. Nothing overflowed and the console was empty. A comment names the whole file, not a place inside it.
