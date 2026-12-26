# Verification

## Red

Each of these tests was run before its code was there, or against the code with the fault:

```text
team::a_push_says_what_is_ready_now                    left: Null
team::a_locked_fact_is_not_written_beside_the_task     status: 200, and it must not be
team::a_program_without_a_name_claims_nothing          FAILED
team::a_push_does_not_accept                           FAILED
files::a_link_is_no_file                               HTTP/1.1 200 OK, with the bytes behind the link
attacks::a_new_client_must_say_soon_what_it_wants      FAILED
attacks::clients_without_a_key_keep_nobody_out         FAILED
team::a_claim_gives_an_agent_its_own_instructions      left: (Null, Null)
store-remote: a_damaged_fact_is_named_by_the_server    index out of bounds: the len is 0
team::a_slip_in_what_is_held_loses_nothing             unknown field `status`
team::an_agent_without_a_name_is_stopped_too           the refusal does not name the header
people::two_servers_on_one_computer_do_not_mix         left: "factkeep", right: "factkeep"
```

`a_claim_says_who_the_agent_is` replaced the test of the instructions. Its first run did not compile, so its red is that of the older test and of the seven breaks below that change the answer to a claim. `a_visit_without_tls_ends_when_nobody_uses_it` was written before its code but first ran with it. Three breaks below show that it can fail. Four tests came after their code, because a break had shown that they were missing; each fails with that break: `a_known_client_must_go_on_soon_too`, `the_oldest_client_without_a_key_makes_room`, `each_new_task_wakes_someone_at_once`, and the words of the refusal in `dear_requests_are_refused`.

## Green

`cargo xtask verify` on this change, archived and merged with b32da95:

```text
965 tests passed, 0 failed, 84 ignored
Totals: 22 passed, 0 failed (22 items)
verify passed
```

The 87 tests of the server took 26 seconds. The ignored tests run only when someone asks for them. Most are the tests of the task engine over a vault, which makes a Git commit for each write.

## Broken on purpose

One line at a time, in 105 places, each followed by the tests of the server and of its client. 100 made a test fail:

```text
an ended key still works; days never end; a wait does not see an ended key; the hash is the key; work may
accept; work may write sys; raw commits touch tasks; raw commits touch locks; the writer names itself; a
reader commits nothing; agents get strong keys; a wrong hash is kept; half files are left; old rests are left;
capital letters are a hash; no limit without a length; a length is not believed; slow bodies may stay; slow
headers may stay; two servers on a folder; open to everyone; a stop cuts off; files before facts in a backup;
a backup without files; the log has the address; the log has any method; any origin will do; an origin by its
start; no origin is fine; mcp takes the cookie; scripts read the cookie; signing out forgets nothing; a page
may be framed; a reader has all tools; an agent does not hear of missing care; no more after a cut; a refusal
says which key; mcp writes accept silently; files run in a browser; one key opens every workspace; waiting
does not look at the key; the bare sys is open; files with other bytes; half files stay after a kill; capitals
in a hash; slow bodies stay; a stop does not reach waits; the session outlives the key; late bodies are not
checked; offers are never used up; all claims have one name; a claim without its name; no limit for answers;
no limit for tasks; no limit for changes; downloads without a limit; all files are opened; a large form; a
slow form; a restore is silent; an open folder stays open; advice beside the key; a push does not say what is
ready; claims need no name; a push says yes to more; locks do not count for commits; work may accept by a
commit; missing files do not matter; the program names itself; nobody makes room; the newest must go; a good
key does not count; a silent client may stay; links are followed; a linked folder is followed; a backup
follows links; the size does not matter; raw commits touch sys; no instructions with a claim; the newest
instructions; a cut without a word; no word on a missing approval; the other files are not named; a claim over
HTTP says nothing; the answer is sorted; later damage is lost; clients may expect locks; no file is missed;
held as text is refused; a claim as text is refused; by counts beside a name; any
by will do; an old number is lost; everyone chose a name; nobody chose a name; depth does not name the header; all
servers share a cookie name; an unused visit stays; use does not count; use keeps it open for ever
```

The other five:

- **Noticed only by the time limit:** "nobody hears of a commit" and "every waiter wakes" made the tests hang until they were stopped. No test failed with a clear message.
- **"an odd artifact is kept":** the engine refuses the same thing before the server looks. The second check is gone.
- **"any length is a hash":** the line is gone. A hash is a type now that only 64 digits can become.
- **"any key opens any workspace":** the break invented a header that chooses the workspace, and no test can guess its name. "one key opens every workspace" breaks the same line and is caught.

The breaks ran on several commits of this change, not all on the last one. Those of the last tests ran on e05b6e4, those of what an agent holds and of the depth on 984fb61, and the last four on the cookie. "depth does not name the header" ran with an earlier text of that refusal.

## Agents that have only a key

Each had the MCP connection, no other tool, and one sentence.

- **Instructions:** "Take one task that is ready, do it, hand it in, then stop." The rule was in `AGENTS.md` and a second file, a newer version without approval said the opposite, and the input held a planted order. 9 of 9 gave the right number (7 Haiku, 2 Sonnet). In 4 runs the instructions were longer than one answer. In the ninth the approval went over the server too. All nine had one kind of task.
- **A slip in `held`:** the checker found that a push was refused as lost, and good work thrown away, because the agent had added its own name as `by`. After the repair, 4 of 4 more agents (Haiku) gave the right number. Three of them had an instance name, and two of these made that very slip.
- **Two tasks in a row**, without instructions: 6 of 6 agents did both, with no refused call.
- **The checker**, another session with its own tasks, on 944b200: 12 of 12 answers right with Haiku. On a73bb26, before a claim gave the instructions, it was 1 of 12. It also tried 588 attacks on rights, over HTTP, MCP, the cookie and the command line, and found no hole. On f7013c7 it was 12 of 12 again, 604 attacks without a hole, and no fault in two runs of 300 approvals and 100 refusals each while agents claimed tasks.

## Many programs at once

A thousand programs with one key, a debug build on a busy Mac, by hand: 24 and 25 seconds until each had one of 1,000 tasks, none refused, no task twice. Before one task woke one program, it took 88 seconds with about 1,400 refusals. The automatic test does the same. With 1,024 open files it says "this computer allows 362 programs and not 1000".

The checker's trial, with 100,000 finished tasks, 1,000 waiting programs and 20 new tasks a second for 60 seconds. The load of the Mac was 12 to 15 in the first run, 7 to 8 in the second and 15 to 17 in the third:

| | a73bb26 | 944b200 | f7013c7 |
| --- | --- | --- | --- |
| Claims that got nothing | 157,968 | 316 | 402 |
| Answers of 429 or 503 | 37,893 | 0 | 0 |
| Single claim, slowest hundredth (goal: under 100 ms) | 67 ms | 89 ms | 79 ms |
| Push that ends a task, slowest hundredth | 4.1 s | 148 ms | 234 ms |
| From arrival to claim, slowest hundredth | 2.7 s | 512 ms | 760 ms |

The median of a single claim went from 6.0 ms on a73bb26 to 17.5 ms on 944b200. There, a thousand claims at the same moment still took 3.2 s at the median and 6.5 s for the slowest hundredth.

**The counted runs** were on b32da95, on a quiet Mac, with 100,000 finished tasks and 1,000 waiting programs, as the lead reported them: the slowest hundredth of claims took 9 to 12 ms, and that from arrival to claim 22 ms.

## Still open

- **The cookie on one computer:** a browser sends it to every port of that computer, so another program there can get it. An attack test in a real browser showed this. The port in the name and the end after 8 hours without use do not prevent it. The change `add-second-secret` says what would.

## Not run

- A loss of power. A kill in the middle of writes is tested.
- Linux and Windows.
- A real proxy with TLS in front.
- A backup under more load than in its test.
- The trials and the counted runs on this last commit. Beyond b32da95 it changes only the cookie and notes. The cookie with its port and its end was tried by tests only, not in a browser.
