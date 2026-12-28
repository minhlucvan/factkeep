# Design

## A space is a workspace

The server already keeps workspaces apart, and hundreds of attacks on that found no hole. A key has one of four roles in one workspace. These are the four rights of the design:

| In the app | Role |
| --- | --- |
| sees | `read` |
| writes | `work` |
| says yes | `approve` |
| looks after | `manage` |

So rights per space need no new check in each query. The alternative was rights on parts of one workspace. It was rejected: every read, search, list, file, page and count would need the check, and one forgotten place shows a private page. See [[D-a-space-is-a-workspace]].

- The browser can be signed in to several spaces. The menu shows those, and each request names one of them. The server looks up the right for that one.
- A request names the space at the start of its path: `/s/ADDRESS/w/reports/may`, `/s/ADDRESS/v1/me`, `/s/ADDRESS/mcp`. It is cut off before any route sees it, so no route can forget it. A header was rejected: links, pictures and frames cannot send one. Without a name, a request is about the only space of its login. With several, it is refused and never guessed.
- A computer logs in to `https://HOST/s/ADDRESS`, so one computer can have a login for each space.
- A new space gets a name for people and an address that nobody can guess from it. So making a space tells nobody which others there are.
- The handbook of the company is `handbook/` in the space. With several spaces it is in each. A shared one waits for a real need.

**The start.** `factkeep server new FOLDER` makes the folder, runs the server and prints a link that works once and for 10 minutes. The page asks for the name of the person and of the space. It then shows the key once, for the password manager.

## The folder

`crates/sync` compares three things for each file: what is in the folder, what is in the space, and what both had last.

| Folder | Space | What happens |
| --- | --- | --- |
| changed | same | A new version in the space |
| same | changed | The file is written |
| changed | changed | Parts that do not touch are joined. Else both stay, the page shows them beside each other, and a person chooses |
| gone | same | The page goes to the trash. Its versions stay |
| same | in the trash | The file moves to a trash of ours beside our settings, never deleted |
| gone | changed | Nothing is removed. It is asked |

Two changes are joined only in a file that may be written from a page. For all others a person is asked.

**What both had last** stands in a record of the program on that computer, and nowhere else. A page says which file it came from and with which hash, but whoever may write a page may have written that. So where a page is written follows from the approved rule and the key of the page, or from that record. If the two disagree, nothing is written and `status` says so.

**The trash of the space** is a mark on the page, `trashed`. A status could not say it: an agent may only write `proposed` on a server.

**The rule of the folder** is a value of ours, `_folder` at `sys/folders/NAME`: which parts come in, where each goes, and what stays out and why. An agent suggests it, and the rule names that login in `kept_by`. No other one may keep the folder in step, or say on a server which file a page is. Only a version that a person approved counts, and each change needs a new yes.

**What never leaves,** also if the rule names it. The program checks this, not the agent:

- names that begin with a dot, what Git ignores, links, also those that stay inside, and files that are neither text nor a picture
- files for keys and logins by name, and text that looks like a key. The file is held back and listed by name, without its content

**What never comes back into the folder:** a file outside the parts of the rule; a file that gives orders to an agent or runs by itself, such as `CLAUDE.md`, `AGENTS.md`, `SKILL.md`, scripts and settings. Else someone who can write a page could give orders to every agent in that folder. These come in to be read, and a change is shown as a suggestion with the text to copy.

**Two more stops.** If more than 20 files and more than a tenth of a part are gone, or all of a part with two files or more, nothing is moved to the trash and a person is asked: a disk may be missing. `sync --gone 300` agrees to exactly 300. The same limit holds for texts that change in the space, with `--changed`. **What happened in the last 24 hours counts too,** or someone could empty a folder in steps of 20 that nobody is asked about. It counts for each part and direction, not for each login, because one person can use many logins. A yes begins the count again. And a file that changed since the last look is never overwritten: it is read again right before writing.

**The record belongs to one computer.** It has the mark of the folder that it lies in. If it was copied, or is lost, the next round begins as on a new computer: nothing is overwritten, and where both sides differ a person is asked. The helper file for writing has the same mark in its name, so two computers that share a folder never take each other's.

**What is in the trash** is in no list and no search. Who names it can still read it. Today and the journal say that it was moved there, also if a task did it. If a person agrees that an approved page goes, no older version of it works any more.

**The views of a collection** are kept beside its pages at `collection.views`. That key is no page: it never becomes a file, and no file can take it. It is no news in Today. The journal says who changed how the collection is shown, also if a task did it.

**Exactly the same.** A file comes back byte for byte if nobody changed it. The path is kept with the page, so names with capitals and spaces survive.

**Who wrote it.** The name on a version is that of the login that sent it, with the words "from the folder". We cannot know who typed in the folder, so we never say it was the person. For the same reason `sync` refuses the login of a person on a server.

**Commands:** `factkeep folder look` counts and suggests, `suggest` hands in a rule, `sync` does one round, `sync --watch` goes on, and `status` says what is not in step. The page shows when the folder was last heard from.

### How a page knows that it is in step

Added on 28 December 2026, by the lead. The program is the only one that sees both sides, so it tells, and the server never guesses.

**What is told,** after a round that ended, and never after a try: `POST /v1/do/folder.round` with the rule and its version, `upto` (the commit up to which the program had read the space), and `apart`: the addresses of the pages that are not the same as their file. No path, no reason and no file without a page is sent. The time is that of the server.

**The server keeps ids, and no address.** It asks which page stood at each address at `upto`, and keeps its id. A page can move after the round without a new version. By address it would then say `same` though it was apart, and another page that comes to the address would get its word. An address that names nothing at `upto` is dropped without a word, with one exception: **a page that this round itself made** came after `upto`. If its first version stands at this address and came from this folder, its id is kept. Else it would say `same` while its file waits.

- **`apart` is not the rest of the number `in_step`.** That number counts a file as the same if it was once, also if it is held back now. `apart` has every page whose file waits, is held back, moved during the round, or is only suggested.
- **Up to 1,000 addresses.** With more, `cut` is said, and then no page of this folder says that it is in step.
- **How often:** at once if something is other than before, else every five minutes.
- **If telling fails, the round is still good.** The program says it once and goes on. An older server does not know the way, and the program asks it no more.

**Who may tell:** only the login that the rule names which counts now. All others get one refusal, the same as for a folder that is not there.

**Where it is kept:** one line for each folder, in the database of the server where it is also kept who was heard. It is no fact and no commit, so an idle folder writes nothing into the ledger. After a loss of it, the page says nothing until the next round.

**What a page says,** beside `from_file` and only for the newest version: `round` with `at`, and `is`:

| `is` | When |
| --- | --- |
| `same` | the round had read this version, or this version came from the folder, and the page is not in `apart` and stands where it stood |
| `apart` | the page is in `apart`. What to do stands in `factkeep folder status NAME` |
| `changed` | the page has a newer version, which the round had not read, or it moved after the round: its file still lies at the old place. This counts before `apart` |

`silent` is said beside it if the round is more than an hour ago. The page then has no green dot, says since when, and gives the command that starts the program again. If there is no line, if it was cut, or if another version of the rule counts now, there is no `round` at all.

**What a reader can learn:** only something about the page that they read. `apart` as a list, the number of pages and the name of the login are in no answer.

**Limits:**

- A round over more than about 100,000 files can rest for longer than an hour, and then the page calls the program silent for a while.
- If somebody goes back to an old program, the page says "silent" until a new one runs, because nothing tells the two apart.
- A file that changed on the computer since the last round is not known here. So the page always says when it was looked at.

**Rejected: the time when the login was last heard.** Any window with this login counts there, and it says nothing about a file. **Rejected: a fact in the space.** Each round would be a commit.

### "Undo" after a decision about an agent

By the word of the lead, on 28 December 2026. The app draws it, and the server only gives it what it needs.

- **Once, right after the decision:** in the message that says what was decided, for the person who decided, in this window. The app takes `decided` from the answer of that action and sends it as `undo`.
- **Never from a list.** Every line of an agent has `decided`, and that is no reason to show the button.
- **None after an undo.** The undo is itself the newest decision, so the server would take it back too, and the first decision would count again. The message after an undo has no button.
- **If someone decided meanwhile,** the server refuses with `conflict`. The message says so, and nothing is undone.
- **The first decision can be undone too.** The agent is then in the team, as it stands without any decision. So the app always sends `undo`, and never `stands` with what it saw before: that could replace the decision of someone who was faster.

## Pages

The text that is stored stays the Markdown of the file, with its front matter. The editor shows it, and writes back **only the parts that a person changed**. Each part of the page remembers its lines. A part that the editor does not understand is shown as it is and is never touched. Test: every page of a large folder is opened and saved without a change, and not one byte differs.

- **Properties** are the fields of the front matter. The kind of a field is guessed from its values in that collection, and a person can set it.
- **A collection** is a folder. Its views (table, board, gallery, list, calendar) with filter, sort and groups are kept as one artifact beside it, so a person can change them.
- **Saving** happens two seconds after the last key. Each save is a version. The history shows those of one person within ten minutes as one.
- **Approval stays with one exact version.** An approved page that changed says so and asks for a new look, as decided on 26 December 2026.
- **What a page can do:** nothing. Text from others is shown by the editor from its own parts, never as HTML. The rule for scripts and styles of the server does not get weaker.

## Questions and work

Both are tasks, so claims, limits and history stay as they are.

- **A question** has a page with its exact version, and an agent. It ends with an answer: words, and the pages it rests on. It makes no artifact. The answer stands under the page until someone closes it.
- **Work that needs a yes:** a task can say so. Then the result waits in Today. A no opens it again with the words of the person, by the rule that steps of a run have.
- **A result finds its place.** Until the yes it stands only with the task. The yes writes it to its place in one commit. The place is a new page: a result never replaces one that is there.
- **From an answer** a person can put the words into the page, as their own edit that names the agent, or make work for someone with the answer as an input.

## Agents

- **The page of an agent is its folder** `agents/NAME`: the handbook in `AGENTS.md` with five headings (role, how it works, what it decides alone, what it asks first, what it must never do), its skills, and a small file with its place, its tools and whether it needs a window.
- **Nothing starts without a yes.** In a space, an agent gets a login only if a person approved a version of its folder. If the folder changes before that, the yes is asked again.
- **The place is held by the server.** An agent that only sees can read, answer questions, and nothing else. That is checked where the team writes.
- **Tools are words,** and in Claude Code a hook reminds the agent of them. The page says how far that goes: "The agent is told this. It is no lock."
- **First results.** A person takes the agent into the team at once, or reads five results first. Until then each result of it waits for a yes.
- **What it learned** counts at once and is a tip, as before. It never counts more than a handbook.
- **When it was last heard from** comes from its requests. After 26 hours it is called quiet.
- **admin** is part of the program: its handbook comes with a new space, already approved, because the person makes the space. It writes, and it can approve nothing and let nobody in.

**The window.** `factkeep start admin` and `factkeep start agent NAME` print the order. An agent without a window of its own is answered by admin, as a helper with that agent's own login and handbook.

### Claude Code: a plugin with hooks

The owner decided on 26 December 2026: in Claude Code this goes through our plugin and its hooks. A hook runs each time, while a model can forget an order. Other programs, such as Codex, get the order alone.

| Hook | What it does |
| --- | --- |
| `SessionStart`, also after `resume`, `clear` and `compact` | Loads the approved handbook, and says what the agent holds and what waits |
| `Stop` | Gives the next task. If there is none, a program waits, and no model |
| `PreToolUse` | Refuses a tool that the approved folder sets to no, and has the person asked for one that asks first |
| `SessionEnd` | Says that the window is closed. It has 1.5 seconds, so silence says the same later |

- **The command line comes first.** The owner said the same day that most of it must work with the command line alone. So the plugin holds no rule and no work of its own: each hook only calls `factkeep`. Without it an agent joins, reads its handbook, takes tasks, answers, waits and hands in. What is missing then: the handbook does not come back by itself after a long conversation was shortened, the next task comes only if the agent follows its order, and no tool is refused.
- **A window without an agent is left alone.** The window becomes one agent when `factkeep start agent NAME` runs in it, and only that window. In every other one each hook ends at once and says nothing.
- **The plugin comes from our program, never from a server.** `factkeep` writes it into its own settings folder, and Claude Code installs it from there, for this person and this project. A server that could send hooks could run code on every computer.
- **The person agrees to it once for a project,** and Claude Code needs `/reload-plugins` or a new window after that. The page says so. The text to paste stays short and has no key.
- **Words of the server stay information.** A hook gives our own fixed words, the handbook that a person approved, and the key of a task. What a task says is read from its folder, as before.
- **The person comes first.** They can type, interrupt and end it at any time. "Pause" on the page of the agent ends the taking of tasks. A window takes at most 50 tasks a day unless the person says more.
- **A tool set to no is held only here,** in Claude Code with the plugin. An agent with a shell can find another way, so it is a help and no lock. The page says for each agent whether its window has the plugin.

**What the documents of Claude Code do not say,** looked up on 26 December 2026: whether a hook with `asyncRewake` wakes a window that is idle, how long a hook may wait, and whether a refusal holds when the person turned all questions off. So 4.2 begins with a trial of these three. In this order we take what works: a hook with `asyncRewake` that waits, then a `Stop` hook that waits itself, then the order that waits in the background. Not chosen: monitors of plugins. They are marked as an experiment.

## The yes

It stands on the page, because a person approves what they have just read.

- **An ordinary page has no warning.** What a yes covers and the text does not show is one list beside the button: where links lead, evidence, sources, words about it. If the list is empty, it is not there.
- **What the page cannot say in words is never silent.** A change of a rule that has no words here says so and leads to what is stored. A rule or handbook that cannot be read has no yes on this page.
- **One's own change asks only others.** This approves nothing. If the approval that counts and every version after it are by the same person, that person gets no "Look again". The page and the lists say that nobody approved the version yet, because no other person may be there to be asked. What a folder brought is never their own, also if its program works under their name.
- **Which version agents get differs.** They work by the approved one of `handbook/` and `how-we-work`. Of every other page they get the newest one, so the page does not promise more.
- **The folder is no person.** A version that a rule brought in is named by its folder and the program.
- **The old view stays** at `/w/KEY?stored=1`, for versions side by side, files and hashes.

## Today and the journal

Both are worked out from versions, tasks and decisions. No messages are stored. Only what a person has seen is kept, for each person, in the file of the server and not as a fact.

- **Needs your yes:** results that wait, handbooks, the rule of the folder, playbooks, and approved pages that changed. Pages that came in from the folder do not wait for a yes.
- **Questions for you:** what agents ask.
- **New since you last looked:** what others changed, five lines and then more. Many pages in one round of the folder are one line.
- **The journal:** did, learned, not sure. By whom, about which page.

## Order

Four parts are built at once, each in its own crate as far as possible. Shared shapes come first, in one commit, so nobody waits for the other. Part 5 plays the whole journey, with stand-ins for the agents, then with real ones on an invented company.
