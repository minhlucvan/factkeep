# Limits

What does not work in Factkeep 0.4, what can surprise you, and what nobody has tested yet.

## Not there yet

- **No package manager.** Download a file from the releases, or build the program from this repository.
- **[The desktop app](desktop.md) is only for macOS,** with a download for Apple silicon and one for Intel. It is not signed by Apple, so macOS blocks it when a browser downloaded it, until you allow it in System Settings. It has no updates, it does not open the server of a team elsewhere, and nobody tried it on Windows or Linux.
- **You can look at a file in the app, and not change it there.** Change it in your own program and [put it in again](pages.md#put-a-file-in): it is then a page of its own beside the old one. An agent changes parts of an Excel, Word or PowerPoint file with [the command line](commands.md#artifact-edit) or over HTTP, and that is a new version. Nobody can change a part of a PDF.
- **The app shows a simple view of Word and PowerPoint files,** with their words, and not how a page or a slide looks. What it leaves out, such as a chart, it names. It opens Office files of up to 64 MB, and text of up to 8 MB. A larger one you download.
- **No search finds the words in a PDF.** Of a very long file it knows only a part.
- **A file with macros,** such as `.xlsm`, is sent without a type. A folder in step leaves all Office files out, unless [its rule says](folder.md#excel-word-and-powerpoint-files) that Excel, Word and PowerPoint files come in.
- **No button and no command makes a formula or a check of a kind.** Only a request to the server does, and [you say yes to a check on the page of the kind](kinds.md#values-that-are-worked-out-and-checks).
- **Nobody looks for keys and passwords in a picture,** also not in one inside of an Office file. Most hold only what a person sees. But the kinds EMF and WMF, which Office makes when you paste a table as a picture, can hold its words as text.
- **Two kinds of parted keys in an Office file are not found,** even by the part of Factkeep that reads such files. Word can store one word in pieces. A key in pieces is missed if it stands directly behind another word without a space, or if a field of Word, such as a link or a page number, stands between its pieces.
- **[`factkeep mv`](commands.md#mv) takes the pages below only with `--all`.** In the app they always go along when you move a page, and also when you throw it away from the side list. The menu on the page itself throws only that page away.
- **`factkeep mv` on a vault, without a [server](server.md), leaves the yes to the rules of a kind behind.** The rules go on when a server next runs over that vault, and only with what happens from then on. For what happened in between, they make no task. A check goes on at once. A move in the app or through a server has no such gap.
- **No mandate decides by a script of yours:** it has only the checks that [the command](commands.md#mandate) lists. Tools of a team do run scripts, on [a computer of yours](#scripts-of-a-team).
- **An agent without a shell cannot put in a file,** such as a picture or an Excel file. It hands in pages, and changes files that are there.
- **An agent that is connected only over MCP cannot read a PDF or a picture.** It reads text, and Excel, Word and PowerPoint files in parts. Of the others it learns only the name, the kind and the size. Copy the words that it needs from the PDF onto the page, or give the work to an agent with the command line: that one gets the file itself with [`factkeep artifact get`](commands.md#work-in-a-team).
- **A letter made with two keys can get lost in a page that is not there yet.** If you press New page and begin at once with a letter such as é, typed as an accent and then the letter, look whether the title has it. As soon as you see the title, nothing gets lost.
- **Macros stay in this browser,** and can hold values that you typed. They go when you sign out, or when the app sees that your login ended. If it ends while no page is open, they go when somebody next opens that space as another person.
- **Tabs of the app are in one window only.** They go when you close it.
- **The app shows no playbooks from a file yet,** beyond the yes to one and the tasks of a run. They are for the [command line](commands.md#playbook) and MCP. In the app, [work follows a page](repeated-work.md).
- **No walls inside a store.** Everyone in a space can read all of its pages, and no page or folder can be closed. That includes what is stored for the page **Today** of a person, at `sys/today/`. The app shows it only to them, and only they can write there. But everyone with a key of the space, also an agent, can read it with a command or a tool, and a copy holds it. Use one store, or one workspace on a [server](server.md), for each customer.
- **A [scope](agent-team.md#rules-for-one-part-of-the-work) is no wall either.** It keeps an agent in its part of the work, but not one that wants to get out. An agent is free again when it gives its task up, takes one without a scope, or says that it is another agent or another running copy. Without a server, `factkeep serve --mcp` counts as the copy that claimed only if both have the same `FACTKEEP_AGENT` and `FACTKEEP_INSTANCE`. It also gets past if it changes the files of a vault by hand, if a program without a name in `X-Factkeep-Instance` asks for a task elsewhere without its claim and then takes that task itself, or if one program writes in the same moment in which another of the same copy claims.
- **The hook that holds an agent to its tools is a help and no wall.** It reads files in your own [settings folder](commands.md#keep-an-agent-at-work-in-claude-code), and whoever can delete them is past it.
- **No proof of who wrote** without a server. The names on a version are what the writer said. On a [server](server.md), the name comes from the key.
- **No encryption.** The rights on your files are the only protection.
- **No check of the source.** Factkeep keeps a link and a quote. It does not open the link or look for the quote in it. So the check `said-by` of a [mandate](commands.md#mandate) trusts the writer: an agent can name `people/ana` and make the quote up.
- **No repair by itself.** It tells you that a fact is stale. You or your agent must correct it.
- **No way to delete a fact.** You can mark it `wrong`. Do not write secrets or personal data in a fact: an old version stays readable.
- **No approval in a status** without a server. An agent can set any status, so `supported` does not show that a person agreed. Only a decision in the [review app](review.md) does. On a [server](server.md), an agent can only propose.
- **Only a server can be copied, into Git or SQLite:** see [Copies of a server](edges.md#what-to-know). No command copies a vault to SQLite or back.
- **[Files made from facts](commands.md#facts-as-files) go one way.** Editing one changes no fact. Inside a vault they can only be CSV or JSON. Markdown pages and CSV show no quotes. If the program is killed while it writes them, the next write puts them right, but a file such as `.factkeep-123-0.tmp` can stay. You can delete it.

## Names that belong to Factkeep

Some names are kept for Factkeep, so that a later version can use them without changing your facts:

- **A value that is an object with one single name starting with `_`**, such as `{"_artifact": ...}`. An object with more names, or such a name deeper in a value, is yours.
- **The key `sys` and every key below it**, such as `sys/reviews/...`, where the review app keeps comments and decisions.

This version knows `_artifact`, `_tip`, `_review`, `_task`, `_lock`, `_edge`, `_triggers`, `_run`, `_steps`, `_suggestion`, `_message`, `_folder`, `_member`, `_ruling`, `_tally`, `_hand_in`, `_view`, `_view_switch`, `_script_trust`, `sys/reviews/`, `sys/tasks/`, `sys/drafts/`, `sys/locks/`, `sys/triggers/`, `sys/runs/`, `sys/steps/`, `sys/suggestions/`, `sys/messages/`, `sys/folders/`, `sys/agents/`, `sys/tallies/`, `sys/today/`, `sys/hand-ins/`, `sys/views/`, `sys/trusts/`, `sys/desks/` and `sys/edge`. It refuses to write any other, also with `--dry-run`, and says what to do instead. Tasks, locks, runs, members and how far the triggers are change only through a team, not as plain facts. `factkeep mv` moves nothing into or out of `sys`.

`find`, `check`, `due` and `get` without a key leave out what is in those places. Name one to see it: `factkeep find --scope sys/reviews`.

**Agents can read what a [mandate](commands.md#mandate) allows,** with each limit, and the reason of each answer names the limit too. So a mandate stops mistakes. It does not hide from a writer how far they can go.

**An agent that runs by itself reads its messages from anyone who may work in the space.** Whoever may give it a task can also write to it. Its answers are read by everyone who reads the space.

**Messages to an agent are not private.** Every person, agent and key that reads the space can find them, with their old versions. Do not write a password or anything secret to an agent.

**Whoever holds the login of an agent can let it go on after a Stop, or turn it on again.** Such an agent never holds that login: it lies on the computer of its runner. If you also log the same agent in elsewhere, such as in Claude Code, whoever has that login can do this too.

**What such an agent does right now is held in the memory of the server,** the last 200 steps of each agent. It is gone when the server starts again. The whole log stays on the computer of the agent for 14 days.

**Stop reaches a computer that is reached.** One without a network goes on until its claim ends, one hour at the most, and hands nothing in.

**Each save asks whether the giver of a mandate may still approve,** once for each mandate that covers it. On a server, the answer comes from the file with the keys. Nobody has measured what that costs with many mandates.

**A decision counts before a mandate, also at the same moment.** That holds for the fact itself and for the one that `agrees-with` compares it with. If something further away changes at that very moment, such as a source below the compared fact, the change can still be accepted by what was true just before.

**The check `agrees-with` also takes a value that nobody approved.** Then two agents that agree make a value count that no person saw, and the reason says that nobody approved the other one. Two agents of one person count as two sources.

Reading always works. If your vault already has a folder `sys`, or a note with such a value, you see its facts like all others. But:

- Factkeep cannot write a note in that folder, or a note `sys.md`. To change that, rename it yourself and commit. The keys of the notes change with it. You can move a fact that such a note rests on: the note stays as it is, and its link still means that fact.
- The review app takes everything below `sys/reviews/` for reviews and does not list it as facts.
- Nothing stops you from writing such a name into a note by hand. Factkeep then shows it like any other data, but a later version may read a meaning in it.

## Reserved for later

This version stores this like any other data, but a later version will give it a meaning of its own. Do not use it for something else:

- a source of evidence that starts with `=`

The names of fields and settings can still change before 1.0. The [changelog](../CHANGELOG.md) will say so.

## Models, profiles and the vault

- **Known services are given as environment variables or only to tools, not added by Factkeep itself.** GitHub, Stripe, Slack and Notion reach an agent as a value in its environment, or a tool script only; Factkeep does not add their headers to the agent's calls in this version. A model provider's key is added by the router.
- **One door, one route, one key per provider.** A route has one to eight models of providers that speak its door (Anthropic or OpenAI) and tries them in order. A client's `model` is ignored: the route chooses. Cross-protocol translation, OAuth and several accounts per provider are not there.
- **Usage counts tokens and calls, not money.** Models shows today's tokens and calls per route and profile. There is no price table.
- **A window agent has no daily limit.** `factkeep launch` gives Claude Code or Codex a profile token and the router adds the provider key, but the program runs outside the wall and outside `tokens_per_day`. Runner agents keep their limit in the proxy.
- **A profile never widens the computer's limits.** `tokens_per_day`, `memory_mb`, `disk_mb`, `hours` and `per_day` stand in `runner.toml`; a profile chooses the model route, the keys and values, and the hosts the agent may reach.
- **Secrets are sealed and never shown again.** After saving, a value is in no response, log, refusal or backup of the server folder, and `vault.db` holds it sealed. The master key stays out of the folder: on a Mac it is the login Keychain item `dev.factkeep.vault`, otherwise the key file at `FACTKEEP_VAULT_KEY_FILE` or `~/.config/factkeep/vault.key` (mode 600). `FACTKEEP_VAULT_KEY` (64 hex digits) names it for tests and for a server. Without it the vault refuses to read or change; the rest of the server works.
- **A change takes effect on the next call or start.** A removed grant, a changed route or a removed profile applies at the next start of a runner agent and the next model call; a running agent keeps what it started with until then. A profile token ends after seven days.
- **An environment name that belongs to the computer or to Factkeep is refused.** `PATH`, `HOME`, `TMPDIR`, the proxy variables, and anything starting with `FACTKEEP_`, `ANTHROPIC_`, `OPENAI_` or `DEEPSEEK_` cannot be granted to a profile. Hosts are plain names: no scheme, path or port, at most 20; a host of a model provider in the profile's route is not granted, because the router is the only way to it.

## Vaults

- The folder must be inside a Git repository with its full history. A shallow clone and a bare repository are refused.
- Git needs `user.name` and `user.email`. On some computers Git guesses them from your computer's name, and then the commits have a strange author.
- `--dry-run` does not look at the state of the notes in Git. It can say that a change would be written when the real one is refused.
- Factkeep writes one Git commit for each change. Your Git hooks run each time and can refuse it.
- While Factkeep commits, it holds Git's own lock, also while your hooks run. If it is killed then, Git says that `index.lock` exists, until the next command of Factkeep removes that lock. That command waits up to three seconds if something else uses Git there. After that it is refused and changes no file: try again.
- A note with changes that are not committed cannot be written, and no new fact can rest on it.
- Nothing can be written during a merge or a rebase, or when no branch is checked out. Reading still works.
- **Version numbers can shift.** Factkeep counts versions from the history in Git, and reads old notes with the settings of today. If you rewrite the history, for example with a squash or a rebase, or change `factkeep.toml`, `price/hosting@2` can become another version than before. Then a fact can point to the wrong version of its source.
- **Dates come from Git.** The recorded date is the date of the commit, and a person can set that to anything. If one commit has a date in the future, all commits after it get at least that date. Do not use `--as-of` on a vault as proof against someone who can change the repository.
- **A public date stays when you change a value by hand.** The commands clear it. In your editor, correct the date in the note as well, or `--public-by` shows the new value too early.
- **A new value clears the warning of a note with links.** If a note names its sources as links, such as `[[hosting]]`, Factkeep takes a new value as worked out from the newest versions. It cannot know whether you really looked at them. Other edits keep the warning.
- If the program is killed in the middle of a write, the next command of Factkeep puts the notes back as they were before, unless Git had already made the commit. A note that someone changed since then stays as it is: look at `git status`, and commit or undo it.
- On Windows, a copy of a server into Git that is killed while `git` is at work can leave that `git` running without the lock that the next copy waits for. The `git` may still make its commit, and the next copy may then say that someone else made a commit. Run the copy again: it goes on from what is there.
- On Windows, a change from the space checks the file just before it writes. A save that lands in the instant between that check and the write can be overwritten. Elsewhere the two files are exchanged in one step, and a save that came in between is put back. If your editor has no text that you saved there any more, save it again.
- `factkeep mv` does not rewrite links inside Markdown text.
- If you rename a file by hand, its key changes and its history starts again, unless the note has a `key` field or the vault [follows renames](existing-notes.md#notes-that-you-move-by-hand).
- Factkeep reads the usual front matter, not all of YAML. A field that it uses cannot hold text on several lines with `|` or `>`. It says so when it finds one. Your other fields can hold anything.
- An unknown word in `status` is reported only if the note also has a field that belongs to Factkeep. Else the note is taken for a page.

## SQLite

- **Close every program that uses the store before you copy its file.** While one is open, the newest facts can be in the file next to it, `facts.db-wal`. A copy of only `facts.db` misses them, and nothing warns you. [Save your facts](backup.md#one-file) shows the whole way.
- The program must be able to write in the folder, also when you only read.
- Keep the file on a disk of the computer itself. A network drive was not tested.
- **Make a copy before you update Factkeep.** A newer version can give the file a new format when it first opens it, and an older one then refuses the file. For a server, use [`factkeep server backup`](server.md#back-it-up).

## A folder in step

What [`factkeep folder`](folder.md) cannot do, or was not tested for:

- **A file does not say whether a person said yes to it.** That of an approved page gets [only approved text](folder.md#which-text-a-file-has). But a page that nobody ever approved gives its file the newest text, and what somebody typed into a file stays there. So before you sell, send or decide by a file alone, look at the page.
- **An older program does not know this.** Up to 0.2.0 it writes each new text into the file, also one that waits. Update it on each computer that keeps the folder in step, and update the server first: an older server does not take what the new program says about files with the approved text. The rounds are good all the same.
- **It does not find every key.** It knows the keys of some well-known services and lines such as `password: ...`. A password in the middle of a sentence, one that is a single plain word such as `password: teapotlid`, or one in a picture leaves the folder if the rule names that file.
- **It does not know every order.** It knows them by name and place, and by `@name` in `CLAUDE.md` or `AGENTS.md`. If such a file only says "read plan.md", then `plan.md` can still be written from its page. It also does not notice a block of code that a plugin of an editor runs.
- **No link comes in,** also not one that stays inside the folder.
- **A renamed file is a new page.** The old page goes to the trash with its history.
- An editor that writes into an open file at the moment in which a file is replaced can lose that one save. Editors that write a new file and rename it do not.
- A stopped program can leave a file that begins with `.factkeep-`. The next round on the same computer moves its text to the trash there. If another computer left it, or the record was lost, it is only named, and a person deletes it.
- **Harm below the limit is not stopped.** Someone who may write in the space can change up to 20 files of a part each day, or a tenth of a large part. The texts from before stay as versions in the space.
- A busy team can change more than a tenth of a part in one day. Then a person must agree, although nothing is wrong.
- The count of the last day belongs to the record. On a new computer, or after the record is lost, it begins at zero.
- The largest folder tried had 5,000 notes of about 2 KB. A computer that gets all of them for the first time needs between half a minute and two minutes, as fast as its disk is, and nothing is shown until then.
- To give a file only approved text costs a little time where many answers are new. Measured once on one Mac with 5,000 notes and a server on the same computer: a round that finds nothing new took 0.2 to 0.5 seconds, and 0.2 to 0.3 with version 0.2.0. The first round after the update took 0.6 seconds, and one after 5,000 answers at once 1.7 seconds instead of 0.8.
- Tried with invented folders, and with a copy of one real folder of about 5,000 files. **Nobody has looked at [an Obsidian vault in step](folder.md#an-obsidian-vault) in the Obsidian program yet.**
- **A dry round does not foresee a value that its kind refuses.** With `--dry-run`, such a file still counts as one that would be sent. The real round does not write its page. The file stays as it is on your computer, and the round names it and says which value does not fit.
- **A page knows only the last round.** A file that changed on the computer since then is not known in the space, so the page says when it was looked at. With more than 1,000 pages that are not in step, wait for a yes or have a text that nobody approved, no page of the folder says anything.
- **Two computers that keep one folder in step** tell in turn, and a page has the word of the one that told last. A file that waits on one of them can so be called the same by the other.
- **A page without text,** such as a picture or a table from a folder, does not say whether it is in step.
- **A picture inside a note is not shown in the app.** `![[teapot.png]]` stays as these words, and so does another note that is put into a page this way. A link to a heading that is not there opens the page at its top.

## The review app

- It has been used only in Chromium, on macOS. Safari, Firefox, a real phone and a screen reader were not tested.
- An agent that runs as you, without a sandbox, can read your seal key and forge an approval.
- A page in HTML can hide words with its own styles. The app does not notice.
- **An approval does not count in the handbook, in `policies` or another place that agents work by, if the artifact got it elsewhere.** After such a move it waits for you again. If it leaves the place, the approval still counts.
- **A change that a folder brought names no person.** The server knows only the program that brought it.
- In a folder of files, a comment is about a whole file, not about a place in it. A page in a folder is shown without the styles and pictures beside it.
- If the store moves to another folder or another computer, its approvals no longer count.
- A vault note with a wrong word in `status` is shown as removed. `factkeep check` names the mistake.

## Tasks and their folders

- **The computer must trust the certificate of the server.** Factkeep uses the certificates of the system. A small container often has none: install the package `ca-certificates` in it.
- **The key in the settings folder is not encrypted.** Every program that runs as you can read it, as with an SSH key.
- **A stranger can use up the codes.** At most 100 computers wait for a code at once, for the whole server, and anyone who reaches the server can ask. Then `factkeep login` without a key is refused for up to 10 minutes. Logging in with a key still works, and so does everything else.
- If the server starts again while a computer waits, its code works no more. Run `factkeep login` again.
- **A handbook that sets a tool to `no` is no lock.** Only Claude Code with [the plugin](commands.md#keep-an-agent-at-work-in-claude-code) refuses it, and an agent with a shell can find another way. A helper that an agent starts is held to the tools of the window, not to its own.
- **What you allow with `--allow-commands` is broad.** The agent can then send any file it can read to the server of the project, and write files where `factkeep pull` puts them, without asking you. It is only for Claude Code: Codex keeps asking in its own way.
- **An agent program may hide the code.** Some show an agent what a command printed only when it ends, or stop it after two minutes. The text of the page "Start" says so. If you see no code, run `factkeep login` in your own terminal.
- **Rights of files are not kept.** A script in an artifact is no longer executable after a pull. Empty folders are not sent.
- **A table loses its types when an agent edits it as CSV:** every changed table comes back with text in each cell. With `factkeep artifact edit`, only what changes can lose its type: a new cell is a number if its whole column holds numbers.
- **`factkeep artifact edit` changes words and cells,** and not the look of a file, its formulas or its charts. One call has at most 200 edits. A page in JSON goes in as a whole.
- **Only documents that somebody hands in are looked through for keys and passwords,** by the command line, a push over HTTP or MCP, or a folder in step. What a person types in the editor of the app is not, and neither is a document that comes in with the tool `write` or with `factkeep add`, `set` and `apply`.
- What an agent changes in its own folder `agent/` is not sent, and no message says so. A new file there stops the push.
- On Windows, Git takes no path of more than 260 letters unless you allow it. For long keys in a vault, run `git config core.longpaths true` in its repository.
- On Windows, a file that was stored just before a power cut can be lost, although a fact names it. There, the folder cannot be written through to the disk. Send the file again.
- A file can have at most 100 MB. A server can allow less.
- **A file of more than 100 MB does not come along with a task,** also if your server takes larger ones. The agent gets all other files, and the task names this one with its address and size.
- **What an agent says that it saw is only its word.** That stands [beside the boxes](tasks.md#an-example-from-two-sentences-to-the-yes) of a page of work. In one trial, an agent said that a line had 36 letters, and it had 50. Nothing counts it again. So look yourself before you say yes.
- **A task can be done twice.** If a computer stops, its claim ends and another one starts again. Do not let a task do something outside its folder that must not happen twice.
- **A program that waits can stay when its window is gone.** Only Claude Code from 2.1.214 on, on macOS and Linux, says which window it is. On Windows, in an older one or another agent program, or if the shell that started it ended at once, `factkeep start next --wait` and `factkeep folder sync --watch` go on until you stop them. A window that is opened again is then told that another program waits already. `inbox --wait` never looks for its window.
- **To keep a folder in step without a window,** start `factkeep folder sync NAME --watch` in a terminal of your own. If an agent starts it, it ends with the window of that agent, also behind `nohup`.
- `inbox --wait` looks once a second at a store without a server. With a server, the server answers at once.
- On a store without a server, the names of agents and people are only what they say, and so is the right to answer.
- `factkeep review` works on a store on your computer. A server has its own [web app](server.md#the-web-app). What was approved there does not count in `factkeep review` on a copy, because it has no seal of yours.
- The web app draws a chain of up to 60 tasks as a picture and shows a longer one as a list. The list has about 500 tasks before a task and 500 after it, and 200 others that those after it also wait for.
- **`factkeep review` does not count what you approved with `factkeep approve`.** The app trusts only decisions that it sealed itself, so the artifact still waits there. On a store without a server, use one of the two.
- `find --status proposed` also lists what is approved, with the name of who approved it, because an approval does not change the fact. `inbox` shows what still waits.
- Without a server, `approved by` is only what the writer said, as with every name. Over MCP, `proved` is then `false`. No MCP tool can write a decision, but an agent with a shell can.
- `get` with a fact and the key of its decision in one call, such as `factkeep get price sys/reviews/price/decision`, can show a refusal without its words. Ask for the fact alone.
- `history` does not show which older version was approved. On a server, the MCP tool `read` with a `version` does.

## Teams of agents

- **An agent can write without a task.** It needs a place for its own notes. All it writes is a proposal. Use a lock to keep others away from a key while a task works on it.
- **A lock is for one exact key,** not for the keys below it. The team, the command line and the MCP server respect it. A program that uses a store directly, or a person who edits a note by hand, does not.
- **Only a decision about one exact version approves it.** What a person pushes is not approved by that. An agent that was never approved can work, but it has no approved instructions. In a vault, a commit that names no agent belongs to the Git user, so a decision written that way counts as a person's. Let only the server commit there.
- A claim lasts at most 240 minutes. The clocks of two computers may differ by up to 5 minutes. If they differ more, a claim can end too early.
- A goal, a note, a question, an answer and a reason have at most 20,000 characters. A task has at most 100 inputs, 50 locks and 200 tasks before it. It can ask for 200 others. One agent can have 1,000 unfinished tasks that it asked for. A push has at most 1,000 facts and artifacts. A key has at most 500 characters, and at most 240 between two slashes, so that it can be the name of a file. A longer one that is there already can be read, but not changed.
- **An agent may choose the name of its instance.** An agent that asks for a task without naming its claim is counted by that name. If it invents a new one each time, the limit of 10 tasks that ask for each other does not stop it. Then only the limit of 1,000 unfinished tasks does. The same happens on the command line without a server if your own settings folder cannot be written.
- **Without a chosen name, all instances of an agent count as one.** So one of them can reach the limit of 10 because of what another one did in the last 24 hours. Give each run a name of its own to avoid that.
- **A tip does not show that it helps.** Its record counts what people decided about the results of tasks that used it. If a task used three, each gets the same outcome. An agent can also name one that it did not use, or leave out one that it did.
- **Tips are found by words, not by meaning.** A claim gives at most five: first those a person approved, then those that share the most words with the task. One that says the same in other words can be missed.
- **A claim gets slower with each use of the tips that fit it,** because the uses are counted again each time. With 20 tips, each used by 5,000 finished tasks, a claim took 46 ms in the median, and 58 ms or less in 99 of 100 cases. That was measured once on one Mac, over SQLite without a server. A claim that no tip fits took 6 ms.
- **A program keeps a list of all tasks in memory,** also of those that are over, and reads all of them when it is first asked for one after a start. With 100,000 finished tasks, each with a result, a server took about 440 MB, and that first answer took 1.1 seconds. That was measured on one Mac.

## Jobs and plans

- **Whether a plan is needed is not a rule of the server.** It is a sentence in your handbook, and an agent follows it or not. What holds is this: if you asked for a plan with the job, its agent writes no page before your yes.
- **What a yes to a plan holds:** where each step writes, what comes first, and who must not do it. What a plan says about cost, time or things that nobody does is only words.
- **Each page still waits for its own yes.** A yes to the plan is none to the pages.
- **The names of the lines are English:** `Writes:`, `After:`, `Needs:`, `Not by:` and `New agent:`. All else can be in any language. A line with another name gives no right, and the plan says so.
- **A step that names no place** may write at the page of the job and below.
- **A plan has at most 100 steps.**
- **An agent can ask for other work beside its plan,** as anywhere in the space, if it does not name its claim. Such a task does not show in the job.
- **Whether an agent fits a task** is its own judgement. The server looks at its rights only.
- **Every agent with a key can read the files of a job.** A plan does not hide them.
- **A store without a server has no jobs.** `factkeep job` and `factkeep plan` need one.

## Scripts of a team

- **A script has your rights on the computer of the runner.** It starts with a clean environment and an empty folder, but it can read your files, use the network, and also find your key in the settings folder. Read a version before you allow it. For more than that, run the runner in a container or as a user of its own.
- **What stands in `runner.toml` is no wall against an agent that has a shell as you.** It can change the file. Let no such agent work under the user of the runner.
- **A setting is taken out of an answer only as it is,** as JSON writes it, or line by line. If a script changes it first, for example into base64, it is kept.
- **A program that a script leaves behind** is ended if it stayed in the group of the script. One that made a group of its own is ended only at the time limit or when the runner stops, and not if the script had ended before. On Windows, nothing is found that was left by a script which had ended.
- If a runner stops, its question waits until its time limit and 2 minutes have passed. Then another runner answers it. So a script can run twice.
- **An agent that the runner starts has more than a script.** It gets the environment of the runner, without what begins with `FACTKEEP_`, because its program needs its own settings and login. So it can read what you can read, and also the logins in your settings folder.
- **It works with the login of that agent.** With it, it can read the whole workspace, propose, and take other tasks. It cannot approve. While it holds the question, it writes only at the place of the answer. An agent that another person started under the same name has the same rights.
- **An agent with a harness, such as DeepAgent, has less, and is still not safe against everything.** It runs on your Mac as you do, behind the wall of macOS, and one hole in that system is enough to get out. What it reads goes to its model, and whoever may write to an allowed host can send data there. It can use up its limit of the day. For work that nobody trusts, use a computer of its own.
- **An allowed host can still be a way to another one.** The proxy looks at the name with which a connection begins, and refuses another name and a hidden one. What is said after that is encrypted. If many sites share one service, a request inside can ask that service for another site.
- **What such an agent wrote into its folder for work stays there.** The next session reads it again, so a bad session can leave bad words behind. Its settings and programs in the home folder go at each start. To begin anew, delete the folder `work` of that agent below `boxes`.
- **If the server cannot be reached, a Stop cannot be heard.** The agent then ends by itself after an hour.
- **Memory and the number of programs are looked at once a second.** So such an agent can be far over its limit for a moment, if it is fast, and memory that macOS has compressed is not counted. Nothing holds the processors: the agent only comes after your own programs.
- **Other programs on the same Mac can reach the port of its proxy.** macOS chooses another port at each start, and the proxy answers only to a secret word that is new each time. The proxy stands behind a wall of its own: it reads no file of yours and starts no program. Such an agent can open no port of its own, so it cannot try a web page that it built.
- **Such an agent learns a little about your Mac.** It cannot read the arguments, the environment, the names or the open files of your other programs, and not the clipboard, the keychain, the open apps or the serial number. It can learn the name, the model and the hardware number (UUID) of the Mac, the names of its disks, your user number, and whether a program with a certain number runs.
- **The wall is `sandbox-exec`, which Apple calls deprecated.** The runner asks macOS in a way that Apple does not document which programs stand behind a wall. If a new macOS changes either, no such agent starts, or a Stop says that it is not proven.
- **admin that works by itself with DeepAgent sees no folder of yours,** moves no page, and cannot hand in the handbook of a new agent. For that, let it work in a window of your own. Another harness in the seat of admin can do the last two, if its plugin asks for it and you approve that.
- **An agent cannot move a page to where other mandates work,** or out from under one. It is refused, with the names of these mandates. What may count without your yes would change with the place, so a person moves such a page.
- **Another program that runs as you can read the key of the model.** It stands in `runner.toml` on that Mac, which only you can read. The agent behind its wall cannot.
- **DeepAgent works only on a Mac for now.** On Linux and Windows no such agent starts, and the runner says so.
- **At most 20 messages wait for one agent,** and a Stop always gets through. A message is given at most once: if the runner ends in between, the page says that it is not known whether it was read, and does not send it again by itself. A message is not a task, and an agent writes no message to another agent.
- **Calls that fail at the model use no tokens, but count.** After three failures in a row the next call waits, up to a minute; after 100 failed calls in one day the agent stops until the next day in UTC. A refused key or an account with no money stops the agent until a person lets it go on. DeepSeek may still charge for a call that failed.
- **The tokens of today that a page shows are held in the memory of the server.** After the server starts again it says that they are not known yet, until the runner tells them again. Five sessions in a row without a result stop the agent until a person lets it go on; an empty budget or a Stop of a person does not count.
- **A question or a fact can still mislead an agent.** They lie in files of their own, apart from the instructions, and are marked as text to read. That lowers the risk and does not remove it.
- **What an agent hands in is not cleaned of secrets.** So a tool with an agent cannot ask for settings in `env`. Let a script before it use them. The last words of an agent that failed stay on the computer of the runner.
- **A trigger asks in the name of the runner, with its rights.** What it asks looks in the history as if the runner had asked by itself. The event of the question says which trigger it was.
- **Without a runner nothing is asked.** When one starts again, it asks for the newest version of each fact that changed, and for the newest time of day that it missed. What happened before the bundle was last approved is not asked.
- **Events that come together are all asked, up to 100 a day or `per_day`, before a trigger can stop because they fail.** Set `per_day` low for a tool that costs money. The program of an agent has a limit of its own in `runner.toml`.
- **A trigger does not know everything that its tool changes.** It knows the work of tasks, and what an agent wrote within a day after such work. A script that changes facts with a key of its own, or work that a person copies by hand, looks like any other change. Then only the limits end the circle.
- **An event of the same name is never asked again,** also if it failed. Give the next try another name.
- **A question whose bundle was taken back waits.** Approve that version again, or drop the task.
- **`per_day` counts on one computer,** and for one settings folder. Two computers start an agent twice as often.
- **The page "Plugins" does not know whether a runner is on.** It shows which one took a question last, or asked one for a trigger. One that waits for its first question is not there yet.
- **That page shows the last five questions** of agents and people, and the last three of each trigger. The others are on the board. The numbers count the questions to all versions.
- **`factkeep plugin test` proves only what it tried.** It uses few requests, and it cannot see what a script does beside its answer: read the script. It starts no agent, and nobody has tried it on Windows or Linux.
- `query` is there on the command line and over MCP on a server, not in `factkeep serve --mcp`. The name of an event can be given only on the command line.

## Work that follows a page

- **A yes is found only in English:** "sign", "approve" or "say yes". If no step is a yes, the page says that nobody signs, and results go to their place without one.
- **A page has at most 20 steps,** and they go one after another.
- **Nobody can leave out a step in the app.** On the command line a person who may approve can, with [`factkeep playbook skip`](commands.md#playbook).
- **A result does not go to a place by which agents work,** such as the handbook, before a person signs it or puts it there.

## Dates

- `utc_offset` is a fixed number. It does not follow summer time.
- A fact without a public date counts as public from the day it was recorded. So `--public-by` can show less than was really public, but it should not show more.
- That depends on the public dates that you write. If you write one that is too early, Factkeep believes it.
- **The days of a rule are days in UTC.** `from` and `until` on a page change at midnight UTC for everyone, on the map and with a claimed task. In Hanoi, a rule with `until: 2026-05-31` still holds until 7 in the morning of 1 June. In New York, it ends at 8 in the evening of 31 May.

## Kinds of pages

- **A rule of a kind never sets off another rule.** What changes through the work on a task that a rule made starts no rule, also not a different one. So two rules cannot go in a circle, and a chain of steps needs a playbook.
- **A rule only makes a task or tells someone in Today.** It writes no value and sends nothing outside the space.
- **A check of a kind holds only the pages of that kind.** Whoever may write can give a page another kind, or its folder. Then the page openly is of another kind, and the check no longer asks it.
- **On a vault without a [server](server.md), everybody who can write its files can take an approved check away.** Only a server asks who may approve.
- **A list or a table does not show a cover that is a picture of your own.** Only the page itself does.

## Views

- **Everybody in the space can open a draft of a view.** A page shows the draft only to whoever asked for it and to whoever may approve. But it is a stored page, as every draft is.
- **A chart over time can say that its pages changed too often to somebody who may open only a few of their versions.** So it can tell them that a page they may read has versions which are hidden from them. It says nothing of pages, sources and kinds that they may not read.
- **A view is still written by an agent or a program.** The app shows a view, lets you turn the settings it offers, approve a version and switch it off. It has no form for `view.toml`; ask an agent to make or change one.
- **A view reads only this space.** It shows pages and numbers with the looks that Factkeep has, or with HTML whose scripts a person trusts. It cannot read another space or show data that is not in Factkeep, and a script cannot act on the space yet. [Trusted HTML](trusted-html.md).
- **A view only for you is seen by nobody else.** It lies on your desk, needs no yes, and is left out of another person's list, page, kind, history, search, answer, guide, try, files and MCP doors; to them it is as if it never was. Only a person who may write can keep one, with **Only for me** where the view or its draft stands; an agent is refused and makes a draft for all instead.
- **A view only for you does not keep its HTML.** Its copy holds only `view.toml` and `README.md`, and no HTML, CSS, JavaScript or other files. Its HTML look uses the view for all at the version number of the copy, which may be missing or a different for-all version from the one the copy came from, and the copy's own reads and `may_reach` do not reach that frame. [Trusted HTML](#trusted-html) has the rest.
- **A view only for you never stands in for the one for all.** A view inside another view, a rule, a mandate, a guide, a try, files that go out, and a past view always take the one for all. Yours stays on your desk.
- **A view only for you follows the switch of the view for all.** When the view for all is off, yours is off too and reads nothing; there is no separate switch for yours. A view that only you ever made cannot be put on top of a kind or added to a page, because that would name it to others. A copy made when there was no view for all does not get the "view for all changed" notice when one appears.
- **A view answers within two seconds.** A read gives at most 10,000 rows, and a sum over more is not shown. A view over time follows at most 500 pages, 5,000 versions (1,000 when asked public by a day) and 60 points. A view stands at most three deep, and holds at most 8 reads (24 with the views inside it) and 50 looks (with those inside it). When there are more, it says so and shows no part as the whole.

## Canvas

- A canvas is a `Body::Canvas` artifact, format 1. Its outline is read in parts: at most 100 elements at once, 50 unless `limit` says otherwise, and `after` goes on with the rest.
- A canvas page keeps its properties as the front matter of its canvas body. A property change writes a new canvas version; a board save carries the same front matter back. A canvas has no page text: its page read gives the properties and a null text, and it is changed through its editor and its properties, not by saving a page of text.
- A proposal holds at most 500 typed operations and is applied all or none. A base that moved is refused with both versions; it is never rebased.
- The canvas editor writes one version at an idle pause (1.2 seconds after the last change), on leaving, and on Save. It never writes a version for each move. There is no realtime room; a newer version refuses the save and nothing is overwritten.
- A handoff snapshot is a JSON file input with the selected element IDs and their data and only the linked facts the requester may read, at their versions. A selection is context, not a wall: an agent key reads its whole space, and a snapshot is readable by members of the space.
- Live work and Stop are shown only for an agent that a harness runs. Any other agent appears through its comments, tasks and proposals, and Factkeep does not claim to run it.
- There is no chat on a canvas: comments and threads are the record. On 2 January 2027 the owner asked that the canvas be designed as a page, so the canvas page has no proposal decision, plan handoff, task creation, Give work or Activity inspector.
- **A canvas of 2,000 elements is measured in Node, not in a browser.** On 1 January 2027 the canvas size test (`web/app/canvas/size.test.ts`) opened, checked, fitted and wrote the outline of a canvas with 2,000 elements in about 1 to 2.5 ms, moved all 2,000 in 4.5 to 11 ms, grouped 500 in 1.4 to 1.9 ms and drew the SVG in 17 to 36 ms (about 416 KiB of markup), with a pan and zoom redraw at 33 to 123 ms depending on the load of the machine. The test sets generous ceilings and runs without a browser: a pointer drag, touch and whether a pointer event is lost were not tried in a real browser.
- **The app's load budgets have almost no room, and the canvas adds no exception.** The first load may be at most 200,000 bytes packed and a later chunk at most 160,000; the PDF reader has its own limit of 530,000. On 2 January 2027, with the canvas page variant and page properties on the release/0.6 line, the build measured the first load at 199,746 bytes (254 spare) and the largest later chunk at 156,521 bytes (`page/editor/index`). The canvas loads later, with the page, canvas-properties and New page window parts, not in the first load; the largest later groups include `page/one` (115,915 bytes), `Today` (90,478 bytes), `page/canvas-properties` (43,100 bytes) and `new-page-window` (21,845 bytes). Going over a budget fails `cargo xtask app`; only the owner can change it, and no exception is recorded for the production canvas.

## Trusted HTML

- **A script is at its author's risk.** Factkeep does not check what it does, and nobody can. The question says `It can look like something else, such as a login. Never type a password in it.`
- **With an address in `may_reach`, what a script reads can leave.** The question says `It may call or load <address>. What it reads could be sent there.` for each address. `may_reach = ["anywhere"]` lets it call or load anywhere and send what it reads to anyone; the question says `It may call or load anywhere. It can send what it reads to anyone.`
- **`may_reach` limits calls and loads, not the frame's own address.** A script can make its frame go to an address that `may_reach` does not name, with what it reads in the address. Browsers allow that for a frame with scripts, and Factkeep cannot refuse it. The question always says `It can send what it reads by making this frame go to another address; browsers do not stop that.`
- **A page in HTML cannot name addresses; only a view can.** Without an address the question says `It may call or load no other address.` The frame is closed as far as browsers allow, but browsers have faults, and nobody can prove that nothing gets out.
- **No actions yet.** In 0.4 a script can only read the rows its view names through `factkeep.read` and `factkeep.on`; the `factkeep` object in the frame has no `do`. It cannot change a page or a fact, make a task, or ask Factkeep to act. It cannot get the login, a key, cookies, browser storage, the app, another view or another space, open new windows, submit forms, download, or use the camera.
- **Trust is for one exact version and one person or everybody.** Every file is part of the version; a changed file makes a new version that runs for nobody until trusted. An agent cannot give trust, by any door, and a mandate cannot cover it. **Take it back** in the line takes back the trust of the person who presses it: their trust for everybody when it still counts, else their own; if both count, it stands there again for their own. Your own trust taken back stops the scripts for you unless somebody else trusts that version for everybody. A trust for everybody stops when no person who may approve still gives it, also when the giver may no longer approve there.
- **A past view runs scripts only for a person who trusted that version themselves.** Another person's trust for everybody does not count as of a day or public by a day, and **Run it for everybody** is not offered in a past view.
- **Whoever runs the server can switch scripts off for all spaces or for one space.** Start it with `factkeep server run --no-scripts`, or with `--no-scripts-in SPACE`, which may be said more than once; `factkeep server new` takes the same options. Then no script runs there, also where trusted, until the server starts without the switch. The trust decisions stay. The line says `Scripts are switched off here.` and there is no **Run it**. Switching a view off stops its scripts too, and the line says the same.
- **An open frame's address is a ticket.** While the server remembers the frame (the last 1,000 open frames), anybody who has that ticket can read its named rows and files as the person who opened it, without a login; the frame's page itself still needs a signed-in person who may read that version. Do not pass it on.
- **A view only for me does not keep its HTML.** **Only for me** keeps only `view.toml` and `README.md` on your desk, and no HTML, CSS, JavaScript or other files. The HTML look of a personal copy uses the view for all at the version number of the personal copy: that version may be missing, so the HTML look is missing, or it may be a different for-all version from the one the copy came from, so it shows another HTML. Your copy's own reads count for its other looks and its table, not for its HTML frame; the frame's HTML, its reads and its `may_reach` are the for-all version's. So **Yours** marks your copy, and its HTML look is not yours. See [Views](views.md#a-view-only-for-you).
- **Trusted HTML was not tried in Firefox, Safari, on a real phone or with a screen reader.** The app was used only in Chromium on macOS. Keyboard use, screen readers and narrow screens are up to the author. A view that reads rows can still be shown as a table with **Show as a table**.
- **A script can be slow,** and can make the tab slow. **Stop** in its line ends it on your screen and the line says `Its scripts are stopped.` **Run it** in the line brings it back while the version is still trusted; **Stop** does not take trust away.
- **A finished HTML page or view is needed.** Factkeep runs no build step for React, TypeScript or another tool; build it yourself and hand in the result.

## Spaces as code

- **The folder says how a space is built, and never what is being done.** Tasks, plans, questions and answers are not in it, and a hand-in cannot change them. The text of a kind and the text that a new page of it begins with are part of how it is built.
- **A missing file or folder asks for nothing.** Deleting the folder of a kind, view or mandate changes nothing; a rule goes when its lines leave `rules.toml`. A hand-in never puts a kind into the trash; a person does that in the app.
- **Comments in the files stay in your folder.** The space keeps no remarks from files, so another folder that gets the space does not see them. A change in the app does not take them out of a folder that is there already.
- **A folder holds small text files.** At most 5,000 files, each of at most 1 MB. A link, a picture or a workbook is refused. A picture or workbook on the page of a kind stays in the space, and its bytes are never in the folder.
- **A folder remembers its space.** It cannot be used against another space, and it cannot lie inside a vault; use a folder beside it. The files hold no ids, so a copy of the files without `.factkeep/` can start another space or a plugin.
- **A yes is for what one person may approve.** Only a person may say yes, and only when they may approve all of it; an agent is refused, whatever its key allows. A mandate among the hand-in keeps its own yes. What a person may not read stands as "something here is closed to you", and they cannot say yes to a hand-in that changes it.
- **No Git server, branches or pull requests.** Git is a copy that you keep yourself. Commit the folder, review it in your own host, and hand it in after the merge.
- **The folder runs no code in 0.4, and changes no pages in bulk.** When a kind changes, `space check` names the pages that no longer fit, and an agent mends them as ordinary changes.

## Marketplace

- **The marketplace has only what comes with the program.** The server fetches nothing: there is no public list, no Git address, no update and no count of users. Adding one only brings its files in; nothing runs before a person's yes, and a plugin that is already there is refused.
- **A folder of your own has at most 200 files.** Hidden files and `node_modules` stay on your computer. It must hold `plugin.toml` or `AGENTS.md` at its top, and it comes in under the name of the folder. Nobody checked it except for what looks like a key or a password.
- **One question waits at a time.** "Look again now" sends the question that a plugin asks by itself, or else the last one; while one is open there is no second.
- **A page can show what a plugin asked and what an agent answered.** The last answer stands on the page of the agent, and "When it starts" names when a plugin asks by itself and why it stopped. After the server starts again, the tokens are not known until the runner tells them again.

## The graph

- **`GET /v1/graph` gives at most 2,000 things.** If a space has more, the answer has their number and no things, because a part would show things as not connected that are. Ask for one place then, with `in`. If a place fits but is tied to too much elsewhere, only what stands in the place is there, and `complete` is false.
- **A list can say less than the graph.** The graph marks everything that is out of date, through any number of steps. The lists, the map and the trust page mark only what directly rests on something that changed.

## Not tested

- **[Start](start.md) with more than one real agent.** One, Claude Code with Claude Sonnet, went from the pasted line to an approved result, in the tidy notes of an invented company. For the person a script answered at the server, so nobody pressed the buttons. An agent with a window of its own, a second day, a real company and private files were not tried. Nor is it shown that an agent obeys no text that was planted in a folder.
- **Linux and Windows.** We have used Factkeep only on macOS. The tests last ran on the other two on 26 December 2026. Spaces, folders in step, questions, Today, the journal and small edits came later and have never run there.
- **The web app of a server with a screen reader, in Safari, in Firefox and on a real phone.** It was tried only in Chrome, on a Mac.
- **Files that a real Excel, Word or PowerPoint saved.** Our files were made by hand or by another program. Office notes things for itself when it saves. So the app may name a change that only the saving made.
- **An agent program other than Claude Code** in the whole way, such as Codex.
- **The [server](server.md) as a service, in a container and behind Caddy.** We ran the server itself, and tried it behind a small TLS proxy of our own. Nobody has yet run the files for systemd, Docker and Caddy, and the one for launchd was only checked, not installed.
- Git older than 2.54. Our full tests ran with 2.56. Factkeep needs at least 2.25.
- Signed commits, submodules, sparse checkouts and repositories with SHA-256 names.
- Notes that people have kept for years. Our tests use invented notes, up to 3,300 of them.
- A real power cut, a full disk, a read-only file and a damaged SQLite file. For a power cut we killed the program and cut the file short instead.
- Facts of many kilobytes, and SQLite files that are larger than the memory.

If something here stops you, or something else does, please open an issue. For a security problem, follow [SECURITY.md](../SECURITY.md).
