# Design

## Three words that people mix up

| | What it is | Who gives it | What happens with it |
| --- | --- | --- | --- |
| Policy | A page in plain words: what we want | A person approves it | Agents get it with their task. Nothing enforces it |
| Mandate | What may count without a person, with checks | A person approves it, for a time | The ledger applies it to each change |
| Fixed rule | What always needs a person | The program | No mandate gets past it |

The page keeps them apart, and says in one line each which of the three it is.

## The page

There is a drawing of each screen, with invented data. It lies in the shared notes of the team as `policies-and-mandates-drawing.html`, not in the repository, as the design of the app does.

It stands at `/trust`, in the side list below "Handbook". Today leads to it from the lines about mandates. Today itself stays as the owner approved it.

Below the title stands one sentence: "Policies say what we want. A mandate lets agents make some changes without asking you." The second half comes with the mandates.

1. **Waits for you:** a suggested mandate, a newer version of a policy. Only if there is one, and only for people who may approve.
2. **Our policies,** as a collection like any other, with For, Until and Approved by, and the views "Hold now", "Later" and "Ended". A press opens the page itself, where it is read, edited and approved as today.
3. **What agents may do without asking.** One line for each mandate: what it accepted, what it left to a person, its last day, and whether it is paused. Below stand "Let something happen without asking" and "Pause all".
4. **What always needs a person.** One sentence that leaves no kind of rule out: "Our rules, what an agent may do, who gets rights, moving what a person approved, and work that waits for a person." The list and who may approve are behind one press, with one more line: "What may run on a computer is decided there, by the person whose computer it is." One of the rules has an exception, and its line says it: a mandate can name what a person wrote or approved.

Scripts are not drawn. They get a drawing of their own when the engine runs.

**Words.** "Taken over without asking you", not "count": beside so many numbers that reads as counting. "Left to you", not "stopped", because a person can stop a mandate too. "In Buying", not "below Buying". "Accepted" is by a mandate, and "approved" only by a person.

## The page of one policy

A press on a policy opens its own page. That page is being made anew (`web/app/page` on the branch `claude/build-the-app-on-a-client`, read at `c2f191b`). A policy gets no page of its own kind there: its text, its properties, its versions and the yes are those of every page. This is left:

1. **The way back.** The step "Policies" above the title leads to `/trust`. The new page builds its way with `folderAddress`, so it would lead to the folder. It takes `wayTo` of `web/app/frame` instead. The join shows no conflict here, so a walk has to hold it: from a policy back to "Policies".
2. **For whom, and how long.** The new page shows `holds_for`, `from` and `until` as properties, and nothing where they are empty. For a policy, empty means everyone and without an end. The properties have to say it.
3. **What holds now.** After a no, or while a newer version waits, the page has to say that the approved one still holds. Today it says only that someone said no, or that it waits.
4. **In the trash.** The page says "It is in no list". A policy there holds until a person says yes to the move, and the page has to say that.
5. **One way to make a page.** `makePolicy` goes, and "New" uses `makePage` with `policies` as the place.

The lead decided on 28 December 2026: points 1, 3, 4 and 5 are in 0.1, as one commit after the new page has joined. Without 3 and 4 the page says something untrue. Point 2 is not in 0.1, because the list "Our policies" already says "Everyone" and the last day.

The words for 3 and 4 are those of app-design. They are the last sentence in the box that the page already has, with a link on "the version that Ana approved", or "you approved" for the reader. They have no version number, because people know versions by person and day.

| When | Words |
| --- | --- |
| A newer one waits | Until a person says yes, the version that Ana approved holds. |
| A person said no to a newer one | Ben said no to this version. The version that Ana approved still holds. |
| In the trash, before the yes to that | This policy is in the trash, but it holds until a person says yes to that. Its versions are all here. |
| The version that holds, opened while a newer one waits | This is the version that holds. A newer one waits for a yes. |
| The same after a no | This is the version that holds. A person said no to a newer one. |

- "A newer one waits" is also for the reader's own change, where it replaces both sentences about what agents work by, and for "look again" if the version is newer than the approved one.
- The last two replace "This is how the page was then", which is untrue for the version that holds.
- If the approved version begins later, it "holds from 1 March 2027". If it has ended, the sentence is left out.
- After the yes to the trash, and for a page that never had a yes, the line of today stays.
- After a no the page never asks to "look again" (`crates/server/src/holds.rs`), so the no is always seen.

For point 2, later, app-design wants no line below the title. The property says "For" and not "Holds for", and "Everyone" if it is empty.

The walk for the way back is written first and has to fail: it presses "Policies" above a policy and lands on `/trust`. Points 3 and 4 get a scenario each before they are built.

## A mandate

It has a page of its own, `/trust/<name>`.

| Part | What stands there |
| --- | --- |
| In words | "Prices from Hill Farm in Buying are taken over without asking you, until 30 June. At most 20 a day." |
| What to do | Near the top, so that stopping is quick: try it on the last 30 days, pause, take back |
| Its checks | One line for each, with its limit in words |
| How it went | One line of text: accepted, left to a person, corrected of the last 50, and how many of the sample were looked at. Below it stands what is left to a person now, with the reason |
| Policies here | Those that hold where the mandate works. Nothing is said about whether they fit |
| What it accepted | Newest first. A press on one shows its whole way: source with quote, writer, checks with their numbers, mandate, and the person who gave it |

**The words are made from the mandate, by one function with a test for each kind of check.** So they cannot say something else than what the ledger applies. A check that has no words shows its own text and is never left out.

**Taking back has two steps.** The first says how many, since when, what rests on them, and what people changed since and stays. The day can be pressed and changed, with a short pick as for other dates, and the numbers follow it. The second does it.

## A new one

1. A person writes a sentence, such as "Take over prices from our suppliers, if they move by less than a fifth." There is one line to type in, and no form.
2. It becomes a task for an agent of the space that may make mandates. The page says which one, and when no agent is there to do it.
3. The agent hands in a mandate. It waits, as any suggestion.
4. The page shows it in words, beside the sentence, with what it would have done in the last 30 days: how many it would have accepted, and which of these a person refused or corrected.
5. A person says yes, writes what should be different, or leaves it. What should be different is a task again, and the yes waits for the new version.

## Who sees what

- **A mandate is seen whole or not at all.** It works behind one wall. Whoever sees it sees all of it, with its numbers, its limit for a day and the reason of a pause. Everybody else gets the answer for something that never was. The rules and their scenarios stand in the spec `mandates` of `accept-by-mandate`, under "A mandate works behind one wall" and "What a mandate did is as closed as its pages". The page adds none and repeats none.
- **A change that several mandates left** stands with each of them, with its own reason. "Left to you now" lists all that waits, for any reason. The numbers in "How it went" follow the ledger: a failed check counts as stopped, no room left for the day counts as over, and what waits because of a person, a pause or the last day counts as neither. So the list can be longer than the number.
- **Reasons and quotes** are shown only with the change that they are about.
- **Pause, take back and yes** are for people who may approve. Others do not see these buttons, and the server refuses the call.
- **An agent** can suggest and try. The map tells it that something may count without a person, and where, but not the limits. Whoever knows "less than 20 percent" can go in steps of 19. If its own change waits, it gets the reason.
- **The map has a fixed size.** It names at most three mandates, and how many more the reader may see.

## Decisions

- **One page and not three.** The question of a person is "what happens here without me, and by which rules". Three entries in the side list would split the answer.
- **Policies are not copied.** The page lists them, and a press opens the page itself.
- **The fixed rules come from the code that applies them.** The places with power stand in `crates/core/src/power.rs`. Others stand elsewhere: that no agent approves, the handbook of an agent, work that waits for a person, and moving a page that ever got a yes. The lead gives the final list for task 1.2. One list collects them, and the app has words for each entry. Rejected: a text about it, because it would be wrong after the next change.
- **No sign that says "safe".** The page shows numbers and lets people look. Rejected: a score for trust, because nobody could say what it means.
- **Scripts wait.** An empty page would promise something that does not exist.
- **Policies and fixed rules come first and can stand alone.** They need nothing of mandates. If they ship without them, the entry and the page are called "Policies", and no line speaks of mandates.

## Risks

- [A person approves a mandate because the words sound right] → what it would have done on the past stands before the button, with the changes that a person had refused.
- [Few corrections look like good work, but nobody looked] → "of 40 to look at, 3 were looked at" stands beside the corrections.
- [Someone takes a policy for a wall] → the line above the policies says that agents get them and that no program checks them.
- [An agent learns a limit from the reasons of its own changes, or by trying] → the page cannot stop that. `docs/limits.md` says it, and whether `moves-at-most` should also count from the last value that a person approved is a question for `accept-by-mandate`.

## For the owner

1. **For which release is this?** Answered on 28 December 2026, after the drawing: 0.1. Scripts come after the engine.
2. **Is "Policies and mandates" the right name in the side list?** The drawing has it, and the owner did not object. Until mandates are on it, it is called "Policies".
3. **Should small steps be limited?** Yes, on 28 December 2026: first by the lead for the owner, then by the owner in the session of mandates. `moves-at-most` also counts from the last value that counts without such a check having let it through, in any mandate. It is built in `accept-by-mandate`.
4. **Is the new drawing right?** It is built as it is. The lead decided that after the owner had handed over the decisions for the night. The owner has not judged it yet, so the look can still change.
