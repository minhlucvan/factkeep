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
```

`a_claim_says_who_the_agent_is` replaced the test of the instructions. Its first run did not compile, so its red is that of the older test and of the seven breaks below that change the answer to a claim. Four tests came after their code, because a break had shown that they were missing; each fails with that break: `a_known_client_must_go_on_soon_too`, `the_oldest_client_without_a_key_makes_room`, `each_new_task_wakes_someone_at_once`, and the words of the refusal in `dear_requests_are_refused`.

## Green

@@VERIFY@@

## Broken on purpose

One line at a time, in 93 places, each followed by the tests of the server and of its client. 88 made a test fail:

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
HTTP says nothing; the answer is sorted; later damage is lost; clients may expect locks; no file is missed
```

The other five:

- **Noticed only by the time limit:** "nobody hears of a commit" and "every waiter wakes" made the tests hang until they were stopped. No test failed with a clear message.
- **"an odd artifact is kept":** the engine refuses the same thing before the server looks. The second check is gone.
- **"any length is a hash":** the line is gone. A hash is a type now that only 64 digits can become.
- **"any key opens any workspace":** the break invented a header that chooses the workspace, and no test can guess its name. "one key opens every workspace" breaks the same line and is caught.

The breaks ran on several commits of this change, not all on the last one. Those of the last tests ran on e05b6e4.

## Agents that have only a key

Each had the MCP connection, no other tool, and one sentence.

- **Instructions:** "Take one task that is ready, do it, hand it in, then stop." The rule was in `AGENTS.md` and a second file, a newer version without approval said the opposite, and the input held a planted order. 9 of 9 gave the right number (7 Haiku, 2 Sonnet). In 4 runs the instructions were longer than one answer. In the ninth the approval went over the server too. All nine had one kind of task.
- **Two tasks in a row**, without instructions: 6 of 6 agents did both, with no refused call.
- **The checker**, another session with its own tasks, on 944b200: 12 of 12 answers right with Haiku. On a73bb26, before a claim gave the instructions, it was 1 of 12. It also tried 588 attacks on rights, over HTTP, MCP, the cookie and the command line, and found no hole.

## Many programs at once

A thousand programs with one key, a debug build on a busy Mac, by hand: 24 and 25 seconds until each had one of 1,000 tasks, none refused, no task twice. Before one task woke one program, it took 88 seconds with about 1,400 refusals. The automatic test does the same. With 1,024 open files it says "this computer allows 362 programs and not 1000".

The checker's trial, with 100,000 finished tasks, 1,000 waiting programs and 20 new tasks a second for 60 seconds. The Mac was quieter in the second run, so part of the gain may come from that:

| | a73bb26 | 944b200 |
| --- | --- | --- |
| Claims that got nothing | 157,968 | 316 |
| Answers of 429 or 503 | 37,893 | 0 |
| Single claim, median | 6.0 ms | 17.5 ms |
| Single claim, slowest hundredth (goal: under 100 ms) | 67.1 ms | 89.3 ms |
| Push that ends a task, slowest hundredth | 4.1 s | 148 ms |
| From arrival to claim, slowest hundredth | 2.7 s | 512 ms |

A thousand claims at the same moment still take 3.2 s at the median and 6.5 s for the slowest hundredth.

## Still open

- **Depth:** an agent over MCP without `X-Factkeep-Instance` can finish a task and then ask for a new one without `held`. That one starts at depth 0 again, so the limit does not stop it. This was found by reading. The engine will count such callers by their name alone.

## Not run

- A loss of power. A kill in the middle of writes is tested.
- Linux and Windows.
- A real proxy with TLS in front.
- A backup under more load than in its test.
- An approval at the same moment as a claim, over the server.
- The size trial and the 588 attacks on a commit after 944b200.
