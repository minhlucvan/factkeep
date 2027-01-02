# Changelog

What changed for people who use Factkeep. The format is [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html). Before 1.0, a minor version may change the store contract.

## [0.5.0] - 2027-01-01

### Added

- **Open Factkeep and write.** The desktop app is free and needs no account, sign-in or key. On a Mac the app makes your space and opens **Home**: no folder, name, key, terminal, agent, assistant, account or checklist stands in the way. Home offers **Write a page**, lists your pages, and shows what waits for you only when something does. The side list of a personal space is Home, Today, Graph, your pages and **Company** (Handbook, Policies and Mandates), with Team hidden; the page tree is called **Pages**.
- **A personal page is yours, not a draft.** In a space with one person and no assistant, a page you write no longer says “Draft, only you wrote here” or asks you to approve it. Approvals stay where an agent or a team asks for them.
- **A simpler first day in the browser.** The one-time link that `factkeep server new` prints signs the browser in as **You** in **My space** and opens **Home**. There is no Make your space form and no ready page; no key is shown or asked for. A browser that is not signed in gets a page with nothing to fill in that asks for the sign-in link the owner sent; the desktop app needs no sign-in at all. **Invite a person** shows a sign-in link to send privately, and the space menu no longer offers a key to add a person; a key that an agent or a computer uses stays a machine key. **You** and **My space** can be changed in **Settings**; renaming keeps you signed in, and history keeps the old author.
- **One agent page and one-click setup.** Admin and every agent share one page: **With** (Built-in, Claude Code, Claude Cowork, Codex, Another), its model, one main button, the same tabs and its handbook on the page; pressing the button is the yes, and a changed handbook asks for a new yes. A built-in agent starts at once — a DeepSeek key is asked for only when Vault has none, sealed and never shown again — and the Factkeep app prepares the runner with defaults, 5 million tokens a day, with no computer, command, code, download or limit question. Claude Code or Cowork opens with the prompt on the desktop app; the browser shows the prompt with **Copy prompt**. **New agent** is a small form with one-click presets (researcher, writer, builder); the three-step setup page, the Mac chooser and the pasted code leave the normal flow, and `factkeep runner setup` stays for the advanced path.
- **A three-minute tour on Home.** A new space shows **Get started** with **Take the 3-minute tour**: six steps — write a page, find anything, look back, bring in notes, ask a helper, make it yours — each with a real screen picture, a short text and a **Try it** action, ending at **Write your first page** or **Back to Home**. An everyday space keeps the tour as a quiet link below its pages. It asks for no account, sign-in, key, folder or assistant, adds no page and sends no request; a reader sees the steps without the write or create actions.
- **Bring in notes from a folder.** New spaces show **Bring in notes** in Get started; an everyday Home keeps a quiet link below its pages, and Settings → Space has it too. Choose a folder, review the Markdown note names first, and press **Bring in N notes**. Names that may hold a private secret or other people's information start unticked. The notes become ordinary pages under a folder named after the source, keeping subfolders, titles and Markdown text. No agent, key, rule or approval is involved; the chosen folder is not changed and later edits there do not come across. A taken source name gets a number.
- **Create a space in one form.** **Create a space** opens one dialog over Home (from Get started, the everyday link, Settings → Space, the space menu or Bring in notes): a name, a prompt already filled with the default “Set up this space: a home page, the pages that matter here, and a plan first. Ask me before inventing names, prices or facts.”, folders and files of any kind, and how it is made. **From a script or process** makes a plain space with starter pages and the files copied in, no task. **With AI** makes the space first and the **Set up this space** task with the prompt and files, handed and plan-first: **Built-in** starts on it at once (a DeepSeek key only if none is saved); **Claude** gets a prompt dialog with **Copy prompt** and its task waits in To do. No key is shown to a person, and none is in the prompt or task.
- **Keep one vault for every key and value an agent needs.** Settings → **Access** → **Vault** keeps model providers (DeepSeek, Anthropic, OpenAI, OpenRouter, or another compatible address), services (GitHub, Stripe, Slack, Notion, Postgres), general secrets and plain values. A secret is sealed at rest and never shown again; it is in no response, log, refusal or backup of the server folder. Only someone who looks after the space changes it, and an agent cannot read it at all.
- **A small model router and model routes.** Settings → **Access** → **Models** has one **Default model** (DeepSeek `deepseek-flash` unless you choose a route) and the provider connections and routes: one door (Anthropic or OpenAI) with one to eight models tried in order, falling back when one fails or reaches its limit. Model calls go to `/router/anthropic/v1/messages` or `/router/openai/v1/chat/completions`; the provider key is added there and never reaches the agent. The page counts today's tokens and calls by route and agent.
- **Access belongs to the agent, not to a profile.** There are no named profiles: no Profiles page, Default profile, assignment or Profile field. What an agent may use — its model (the default or a route), its **Services & secrets** (in its environment or only to its tools) and its **Hosts** — lives on the agent's page under **Settings → Model & access**, and only a manager changes it. Existing spaces move each agent's old profile's route, grants and hosts onto the agent without widening anything; profile tokens stop and agent tokens take their place. The provider key never reaches an agent, a tools-only secret never reaches its environment, a model provider's host is never granted, and the Vault is never readable by an agent.
- **Open Claude Code or Codex with an agent's access.** `factkeep launch <agent> -- claude` (or `-- codex`) starts the program with the agent's model variables pointing at the router, an agent token in place of a provider key, and the agent's environment; a window agent's page has **Open Claude Code**. A window agent runs outside the wall and has no daily limit.
- **`factkeep runner setup` asks a few questions and writes no key on the Mac.** It resolves the agent's model and grants from the server and asks for privacy, the download and the daily limit; in the desktop app, **Start** on an agent's page prepares the runner non-interactively with defaults (5 million tokens a day) and asks nothing; the terminal command keeps its questions as the advanced path.

- **A new space opens with a Company, starter pages and a page of your own.** Every new space comes with a **Handbook** of three starter pages — **About the company**, **Products and services** and **How we work here** — that ask what to fill in and invent nothing, and with **Start here**, a page of your own that asks what you want to write down first. A personal space keeps the **Company** group at the side (Handbook, Policies, Mandates) while Team stays hidden; Home lists Start here under **Your pages** and the handbook under **Company** before **Get started** until you write another page. A space with no page of its own that was made before this version, or made with `factkeep server workspace add`, gets the same starter pages once, the first time a person opens it in the app; a space that already has a page of its own is left as it is. The starter pages are ordinary pages: change or remove them like any other, and a page you remove does not come back.
- **The desktop app updates itself.** A newer release is offered shortly after the window opens, once a day while the app runs, and under **Check for Updates…**; **Update** downloads the release for this Mac's processor and checks the signed manifest, its size and SHA-256, the app's code signature and version before replacing the bundle; **Restart Now** stops the server cleanly (asking first if an agent is at work) and opens the new version, and **Later** keeps the old one running until the next start. Data and pages stay; the previous app is kept at `updates/previous/Factkeep.app` until the new version has started. The app is still not notarized by Apple.
- **A release carries `latest.json` and `latest.json.sig`.** `cargo xtask release-manifest` makes the manifest from the two desktop zips and `notes.md` and signs it with the update key; `cargo xtask update-key` makes that keypair once and keeps the private key outside the repository, for the `FACTKEEP_UPDATE_KEY` secret of the release environment. `cargo xtask check` holds the committed public key and refuses a private key in the repository.

- **The README shows 0.5 in motion.** Two new films: a new space opens on Home with its Company starter pages and Start here, a page of your own; Start here and a Company starter page are opened, a line is added and a first page written; Settings → Access saves a provider key and a service token, names a route, gives a profile its route and the GitHub grant, and opens Claude Code with the profile's command.

### Changed

- **Home is the landing page.** Signing in and starting the app lead to Home; **Today** stays the desk for approvals, the week and the news, at `/today`.
- **The app starts its server before the window opens,** so a first start lands on Home and a later start stays signed in.
- **Known services reach an agent as environment variables or only to its tools.** Factkeep does not add their headers to the agent's calls itself in this version; a model provider's key is added by the router.

### Not in this version yet

- A built-in model or hosted assistant, choosing another assistant for a brand-new space, keeping a folder in step from the app, a seeded demo space, the phone pairings, a normal cloud account with a guest try-first web version and account-based assistant setup are still to come after 0.5.0. The desktop is already free and account-free.


## [0.4.0] - 2026-12-31

### Added

- **An agent of your own in the seat of admin can do more behind its wall,** if its plugin asks for it and you approve that: hand in the handbook of a new agent with its files, try a mandate before it hands one in, and move a page that nobody approved. The agent and the mandate wait for your yes. A server of 0.3.0 refuses a plugin that asks for this.
- **A marketplace.** The agents and plugins that come with the program stand on one page, each with what it reads, writes and costs. An agent or a plugin of your own comes in from a folder. Nothing works before your yes. [DeepAgent](docs/deepagent.md#another-agent).
- **A new agent begins as an empty page:** a name, its program and what it takes care of. An agent has an icon and a cover like each page, and shows the mark of its program. A program of 0.3.0 cannot read the icon, the cover and the program of an agent, and says "update Factkeep". [People and agents](docs/people.md#bring-somebody-in).
- **One page for each agent, however it runs:** what it does now, what it asks you, its tasks, its journal and its settings. Its handbook and its skills are pages, and you write in them as in each other one. What you change there waits for a yes. [People and agents](docs/people.md#the-page-of-an-agent).
- **Write to an agent that works in a window.** The message waits until its window opens, and the page says when it was read. The answer stands in the outbox. Also `factkeep agent hear` and `agent answer`. [People and agents](docs/people.md#the-page-of-an-agent).
- **Bring an agent back.** When its window is gone, one line in a new window goes on with its work, and the old window writes nothing more. What that did not hand in stays on its computer. [People and agents](docs/people.md#bring-an-agent-back).
- **The page of admin shows what it found,** with a button to look again now, and the time of its round each morning.
- **Use the app without a mouse.** `?` shows the keys that work where you are. `J` and `K` go through a list, `Y` says yes, `Z` takes back, `G` and then a letter goes to a place, and `H` hands work to the team from any page. `.` does your last change again on the next page, and a macro does several. [The keys](docs/keys.md).
- **Select whole parts of a page** with `X` or the handle beside them, to carry, delete or change them.
- **Ask an agent for other words** for the parts that you selected. The answer stands below them, and the page changes only when you take it. [How it works](docs/keys.md#change-a-part-of-a-page).
- **The search finds tasks** by their title.
- `factkeep keys`, and `/keys` on a server, list for agents what one can do in the app with keys, and the address that does the same.

- **Factkeep as a program on your Mac.** Open it like any other: the server is inside, and you need no terminal, no address and no key. Agents go on when you close the window. A download for Apple silicon and Intel Macs comes with the release; it is not signed by Apple, so macOS blocks it when a browser downloaded it, until you allow it in System Settings. [The desktop app](docs/desktop.md).
- **Views that anybody can make, and that agents can build.** A view is a page under **Views** with a file that says what it reads, works out and shows: numbers, tables, boards, cards, lists, calendars, bars, lines, progress and text, put together in columns. A new version waits for a person's yes; until then only whoever asked and those who may approve see the draft, with real data. One switch turns a view off everywhere, and a missing property never closes the page. [Views](docs/views.md).
- **A view stands on any page, or on top of a kind.** Put an approved view on a page with `/` or **Add to this page**, with what only that page sets; or write `top_of` so it stands above every page of a kind. What it shows always follows the rights of whoever looks. Values that are worked out and checks of a kind also stand on the page of the kind, and a check waits in Today for its yes. [Views](docs/views.md).
- **A view only for you.** Whoever may write can keep a change of a view on their own desk, with **Only for me** where the view or its draft stands. It needs no yes, stands with **Yours** wherever the view is, and nobody else sees it or learns that it exists. A personal copy holds only `view.toml` and `README.md`; an HTML look still uses the view for all at the copy's version number. Your copy lies over the one for all; when that changes you choose **Take it** or **Keep mine**, and switching the one for all off switches yours off too. Past views and views used in other views, rules, mandates and files always take the one for all. [Views](docs/views.md#a-view-only-for-you).
- **How a space is built is one folder.** `factkeep space get FOLDER` writes kinds, rules, texts, views and mandates as files that name properties as people read them. `space check` says in plain words what the folder would change, `space try` tries it on a copy in memory without making a task, and `space hand-in` hands it all in as one change. A person reads it in Today and says yes once, with the word for what they read; an agent never says yes. A change can be taken back as a whole, and pages keep what people wrote. [Spaces as code](docs/space-code.md).
- **HTML and JavaScript that a person trusts can run.** A page or view in HTML shows without scripts until a person runs that exact version, for themselves or, if they may approve, for everybody. Trust has a history, can be taken back with **Take it back**, and no agent or mandate can give it. **Stop** ends a frame on your screen and **Run it** brings it back while the version is still trusted. A trusted script runs apart from the app, gets no login, reads only the rows its view names with the rights of whoever looks, and may call or load only the addresses in `may_reach` (including `anywhere`, with a warning). A script can still make its own frame go to another address, with what it reads in the address; browsers do not stop that, and the question says so. A view can bring its HTML, CSS, JavaScript and libraries in its folder and read its rows with `factkeep.read` and `factkeep.on`; actions are not yet. Whoever runs the server can switch scripts off for all spaces with `--no-scripts`, or for one with `--no-scripts-in SPACE`. [Trusted HTML](docs/trusted-html.md).

### Changed

- **The demo space has views.** It now has a trusted HTML view that draws the varieties with its own local library, and a low-stock table that Ana also keeps only for herself. [The demo space](crates/example/README.md#the-demo-space).

- **The README shows the new views in motion.** Two new films: a view waits for a yes and is kept as a copy only for you; a view in HTML shows without scripts, asks what it may call or load, runs, and can be stopped. [See it at a glance](README.md#see-it-at-a-glance) and [Run HTML you trust](README.md#run-html-you-trust).

- A page is there faster: the app asks for it as soon as the pointer or the keyboard rests on its link.

- **An agent can no longer move a page to where other mandates work,** because there more could count without your yes. It gets a 403 with the names of these mandates. People move pages as before.

### Fixed

- Text that somebody else just changed on an open page got the look of a link for a moment.

## [0.3.0] - 2026-12-30

Each piece of work is a page now: write what you want, hand it over, and answer what the agent asks. Files open in the app. **Make a copy of your server before you update:** there is no way back without one. [Update](docs/server.md#update-it) says how. The first start after the update takes longer, because the server builds its index anew.

### Added

- **Work is a page, and you hand over the page.** Write a title and a few words, and press **Hand over**. Agents take what fits them, ask on the page if something is missing, and hand in a result that waits for your yes. What must be true stands there as boxes, and the agent says for each what it saw. [Tasks](docs/tasks.md) has an example.
- **A page to follow.** Work can follow a page of your handbook, in the version that you approved. Its boxes come along, and the agent can read the pages inside it. [Work that comes again](docs/repeated-work.md).
- **A plan first.** With **Hand over, plan first** the agent writes a plan, as a page. You change it or say what should be different. Nothing begins before your yes, and then its steps are tasks.
- **Put files in by hand,** onto a page. Excel, Word, PowerPoint, PDF, CSV, text and HTML files open in the app, and what an agent changed in them is marked. [Files on a page](docs/pages.md#put-a-file-in) says what is not shown.
- **A task brings the files that it needs,** and an agent hands in whole files.
- **Values that are worked out, and checks of several values,** for the pages of a kind. The app shows them, and only a request to the server makes one yet. [Kinds](docs/kinds.md#values-that-are-worked-out-and-checks).
- **An approved page that an agent throws away stays** until a person says yes. [How it works](docs/history.md#when-an-agent-throws-a-page-away).
- **admin can work by itself on a Mac:** it looks through the space each morning and suggests repairs. What it reads goes to DeepSeek, with a key of yours. [DeepAgent](docs/deepagent.md).
- **Search finds words in Excel, Word, PowerPoint and text files,** and opens the file where they stand.
- Excel, Word and PowerPoint files can come in from a folder in step: hand in its rule with `factkeep folder suggest --office`, and a person says yes to it. The page of the rule says so before the yes. Each file is looked through for keys, and one with macros stays in the folder. They go one way: a change of the page never reaches the file. **Update the server and every computer that keeps the folder in step first.** An older program does nothing in a folder with such a rule, and says that it must be updated.

- Read a document in parts, and change one cell or a few words of it, also in an Excel, Word or PowerPoint file and in one file of a folder: `factkeep artifact read` and `factkeep artifact edit`. Over HTTP it is `POST /v1/ask/document`, and `edits` in a push. Over MCP it is `part` in `read`, and `edits` in `push`.
- Over MCP, an agent hands in a document without a task: `push` without `held`. A new document says what it rests on. It waits for a yes, as with `factkeep artifact put`.

### Changed

- `factkeep init --skills --allow-commands` lets Claude Code run `factkeep artifact read` without asking too, because it only shows a document. Run it again to add this.
- **A document in which something new looks like a key or a password is refused** when it comes in by the command line or a push. What nobody can look into, such as a PDF, comes in and is named in the answer.
- **A file in a folder in step gets only approved text,** once its page was approved. A change that waits or was refused stays in the page, and the file keeps the approved text until a yes. What you type into a file yourself stays there. Pages that nobody ever approved work as before. [Which text a file has](docs/folder.md#which-text-a-file-has) says it all. **Update the server first, and then the program on each computer that keeps a folder in step:** an older one goes on writing text that waits. The first round after the update puts approved text back where the program had written another one, and asks a person first if that are many files.
- A push that is refused because somebody was faster says what they changed, line by line or cell by cell, for up to three pages.
- `factkeep artifact edit` refuses new words that look like a key or a password. What stood on the page before does not stop an edit of other words.
- `factkeep folder status`, each round and the page say which files have the approved text while a newer one waits, and which have a text that nobody approved.
- On a Mac only `⌘` begins the keys `⌘K`, `⌘\` and `⌘,`. With Control, these belong to the system again, such as Control K to cut the rest of a line. Elsewhere it is Ctrl, as before.
- The keys work on keyboards without Latin letters, by their place.

### Fixed

- **A kind that gets another address keeps the yes to its rules.** In 0.2 such a move stopped every rule of the kind, its tasks were not made, and nobody was told. After the update these rules go on by themselves, only with what happens from then on. **If you moved a kind with 0.2, look at its pages:** whatever its rules should have caught since the move, such as a stock that fell, has no task. If a kind is moved to a place outside of Kinds, its rules rest, and the page says so.
- While a round asks whether many files may go, the pages of the files that are gone are not called in step any more.
- The app no longer goes blank when someone opens many pages quickly in Safari, which refuses more than 100 changes of its history in 10 seconds.
- `?` shows the keys to know also while the side list is hidden.
- AltGr with the key for `\` writes this sign, and does not hide the side list.
- A key that is held down opens and closes nothing again and again.
- After the first value of a new property, the keyboard stays on that value. An empty copy of the row could take it for a moment.

## [0.2.0] - 2026-12-29

The app looks new, and people can do most of their work in it. **Make a copy of your server before you update:** there is no way back without one. [Update](docs/server.md#update-it) says how.

### Added

Write:

- Begin a page in one window: say what you need and an agent suggests the pages, or take an empty page or a kind. The agent writes nothing before you choose, and hands in drafts. Also `factkeep brief`.
- Put parts into a page: tasks, a list of other pages, the pages inside, and tabs.
- Move a page with all that lies inside it, in the browser, and undo it. Links go on working.
- Open a page beside another one, or in a tab of the app.
- Use an image of the space as the cover of a page.

Say what a page has:

- Kinds of pages. A kind says which properties its pages have and what may stand there, and a value that does not fit is not taken. One sentence is enough to make a kind, and sets for an agency, a software team and a shop are ready.
- See who wrote a value, when and from what, and what stood there before. Take or refuse one proposed value alone.
- Links between kinds that fill both ends: a supplier lists the varieties that name it.
- A sentence on a kind can become a rule that makes a task or tells someone. An agent writes the rule, and it counts only after your yes.

Talk and give work:

- Comments have replies, and can be resolved and opened again. Name a person, who sees it in Today, or an agent, which answers there. Also `factkeep thread`.
- Tasks for people, not only for agents. A task has a day and a page, can be changed while an agent works on it, and can have a page of its own.

Decide:

- Go through what waits, one thing after the other: what stands there now, what would stand there, why, and what it touches. Answer with one key.
- Take your own yes or no back, as long as nothing followed from it. Also `factkeep take-back`.
- Look at yesterday and at the next six days, and put a thing off until a day that you choose.

DeepAgent, only on a Mac, and only if you turn it on:

- An agent that starts by itself when somebody writes to it, behind a wall of macOS, with a limit of tokens for each day. It uses the DeepSeek Harness, and its key costs money.
- Write to it, read its answers, and stop it from the browser. Also `factkeep agent say`, `talk`, `work`, `stop`, `go-on` and `off`.
- `factkeep runner check` tries the walls and starts no agent.

To read:

- [A guide](docs/README.md) with one page for each thing that you do, each with a picture and with what can go wrong.

### Changed

For who comes from 0.1:

- **Your data goes forward only.** The new program changes the folder of the server as soon as it opens it, and 0.1 then refuses that folder. Stop the server and copy its folder first.
- **Places in the app have other names.** Old addresses still lead to them:

| In 0.1 | Now |
| --- | --- |
| Board | **Today** |
| Artifacts | The pages in the side list |
| All pages | **Settings**, below **Space** |
| People and agents | **Members** |
| Policies and mandates | **Policies** and **Mandates**, one below the other |
| New | **New page**, and **New task** in Today and in Tasks |
| Logins and keys, Tips, Plugins, Activity | **Settings**, the wheel at the foot of the side list |

- **A page for all agents now waits in Today** each time an agent writes or changes it: the handbook, a policy, and `how-we-work`.
- **The trash takes the pages inside along** when you throw a page away in the side list. The menu on the page itself still takes only that page.
- **An agent hears of your no** for a week in its inbox, with the reason, also if there was no task.

### Not proven

- **DeepAgent with the real harness and the real model.** A small program of ours played both. Four tests of Stop and of the limits did not run, so do not trust the button alone: [what was not tried](docs/deepagent.md#what-was-not-tried).
- **The new app with real agents.** Programs without a model stood in for them.
- **Another browser or system.** The app was used only in Chromium on macOS: not in Safari or Firefox, not on a real phone, and not with a screen reader. The server on Linux and in a container has not been tried.
- [Limits](docs/limits.md) has the whole list, and what does not work yet.

## [0.1.0] - 2026-12-28

The first release.

### Added

- Facts with a history. A correction adds a version, and nothing is overwritten or deleted.
- Facts that rest on other facts. Factkeep finds the ones that went stale because a fact below them changed.
- Views of the past: what was recorded and public at a given time, and nothing later.
- Evidence and review: where a fact came from, and which facts are due for another look.
- Facts as plain files. A project can name Markdown pages, CSV tables and JSON that follow its facts and say which values not to trust.
- Names of its own that Factkeep keeps free for later: a value with one single name starting with `_`, the key `sys` and all keys below it.
- A store contract, a store in memory, and one shared test suite that every store must pass.
- A skill that teaches an agent the daily commands, and a package for Claude Code with the skill and the MCP server.
- A team wiki to copy and change, with a prompt that sets it up on notes a team already has.
- A store in a folder of Markdown notes, a vault. Git keeps its history, and people read and edit the notes as before. It works on a folder that you already have, and changes only the parts of a note that belong to a fact.
- A store in one SQLite file.
- The `factkeep` command. It adds, changes and moves facts, finds and explains them, shows their history, and lists what is stale or due. A batch is written all or nothing. `--json` gives every answer as JSON. `factkeep --help` lists all commands.
- An MCP server over one store: `factkeep serve --mcp`, with the tools `find`, `get`, `explain`, `history`, `check` and `write`. It can show one fixed past, and then it cannot write.
- Artifacts: documents, tables, pages, data and files that agents make, each resting on exact versions of facts. A person approves or refuses one version, with a command or in the browser with `factkeep review`.
- Commands for a team of agents: log in with a key, look into the inbox, pull a task as a folder of plain files, push what changed, and give tasks to others. They work on a server and on a store of your own.
- `factkeep folder` keeps a folder of notes on a computer and the pages of a server in step, in both directions. A person approves what may come in, keys stay in the folder, and no page can change the orders of agents there.
- People write pages in the browser: words, lists, tables, boxes and links, beside others in the same page. What someone else changed in the same part meanwhile stands beside it, and the person chooses.
- The yes on the page itself, with what it covers and what changed, also for the handbook of an agent and the rule of a folder.
- A trash for pages. What is in it is in no list and no search, keeps all its versions, and can come back. Today and the journal say what was moved there.
- A map of a space, as the tool `map` and as `GET /v1/map`: its places, how much of each a person approved, and the rules that hold there today. A claimed task names the rules that hold for it.
- A page for the policies of a space, and `GET /v1/trust`: which ones hold now, later or no longer, which wait for your yes, and what always needs a person. One can filter and sort them there, and begin a new one. The page of a policy says which version holds while a newer one waits, after a no, and in the trash. When an agent is refused for such a rule, it hears the same words.
- Mandates: a person approves a kind of change ahead of time, for one place, with checks and until a day. What a mandate accepted is never called approved, and it can be paused and taken back. It stops when the person who gave it may no longer approve. For that, `keys.db` of a server gets a new format when this version opens it, and an older program refuses the folder then: save a copy with the program that you have now, and only then install the new one. A mandate is a folder with `mandate.toml` and `README.md`, and one inside another can only be stricter.
- The top place `policies` counts as much as `handbook`: what a person approved there is a rule, and an agent cannot move it. If an agent puts it in the trash, it holds until a person agrees. If your space has pages there already: one that was approved elsewhere and then moved there needs a new yes, and each page has to name its type itself, because a type from the folder no longer reaches it.
- Every command works on a server too, with `--store https://...` or after `factkeep login`.
- Two kinds of login: a computer logs in with the key of a person, which is not kept and never decides there, and an agent logs in with `factkeep login --as agents/NAME` and needs no key.
- A start with one pasted text: the page "Start" of a server, `factkeep start` with orders for an agent, `factkeep init --skills`, and `factkeep login` with a code instead of a key. In Claude Code, one yes lets the agent work without asking before each command.
- One share of a server for each person, however often they log in.
- A second skill, `factkeep-team`, and a kit with a loop that starts one agent program for each task.
- A server for teams: agents and people share facts, files and tasks with nothing but a key, over MCP or HTTP. Each team has a workspace of its own. A key has a name and a role, and an agent can only propose.
- Copies of a server: `factkeep edge` keeps one part of a server in a Git folder or a SQLite file, with every version, and can push the one in Git. It goes one way, and never forces.
- A vault takes back a write that was cut short, when the program is killed in the middle of it.
- Tasks for agents: tasks that wait for others, many at once, keys that a task locks, questions to a person, and a history of all of it. Each agent can have instructions of its own, and only a version that a person approved counts.
- Scopes for tasks: a task can name the part of the workspace it belongs to. Its agent writes only there, and gets the rules that apply there with the task.
- A web app on the server, for people: Today with what needs a yes, the pages of a space, tasks as a table or a board, people and agents, a journal of who did what, and the trash.
- Several spaces on one server, each with its own people, agents and keys. A browser can be signed in to more than one.
- Pages with properties. A place with pages below it can be seen as a table, a board, cards, a list or a calendar.
- A question to an agent below a page. A person can put the answer into the page, or make work of it.
- Work that follows a page: the steps stand in the text, agents do them one after another, and a person signs the result.
- Playbooks, on the command line and over MCP: work in steps that a person approved.
- Suggestions, on the command line: better words for a page, which an agent tries first and a person decides about.
- Agents on trial: each of their next results waits for a yes, and then a person says whether they stay.
- Small edits: `factkeep artifact edit` changes some words of a page without sending all of it.
- A manual for agents without a shell, as the tool `manual`, with every field, an example and what each error means.

### Changed

- The id of a page has another form, such as `F1042-K9F2A7QX3M`, and no longer depends on what else came with the same commit. Only a space made by a build of 28 December 2026 or earlier has the other form. Its pages, versions, comments, decisions and tasks stay as they are. What hung on such an id is no longer found: favourites, what you have seen, the steps read from a page with the work that follows them, suggestions, and how far a mandate is, so its count begins again at zero. A copy of a server from that time may have to begin again. For anything but a try, make a new space.

### Fixed

- `factkeep find` showed the words of an approval if the fact above it had been refused. Now a list never shows them. `factkeep get` does, as before.

### Known limits

- Without a server, a store has no accounts: whoever can read it can read every fact, and names are only what the writer says. Use one store, or one workspace on a server, for each customer.
- Everyone in a space can read all of it, also every agent with a key. No page can be closed. Use another space for what is private.
- A page that is moved or goes to the trash leaves the pages below it where they are, unless `factkeep mv` gets `--all`. In the browser, no page can be moved.
- In the web app of the server, people cannot upload a file or the folder of an agent. It was tried in one browser on macOS. Nobody has tried it in Safari, on a real phone or with a screen reader.
- Office files and PDFs are stored and downloaded, and not opened.
- The program has been used only on macOS. The files that run the server on Linux and in a container have not been tried.
- Evidence is kept but not compared with its source.