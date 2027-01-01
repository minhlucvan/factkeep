# The onboarding path of 0.5

**The steps a new person walks through, from a first open to a working team — for the owner to read and comment, 2 January 2027**

This is not a promise and not a guide yet. It writes down what the 0.5 program does today, step by step and as a tree, so that the owner can name what to fix. Every step has an id (`S1.3`, `S2.4`…); a comment can be "S1.3: …".

The same path with the screenshots taken on the walk, the notes beside each step and a comment box under every step is in [onboarding-ux.html](onboarding-ux.html) (its screenshots are in `onboarding-ux/`).

**How it was written.** On 1–2 January 2027 I made a fresh `factkeep server new /tmp/fk-walk/team` on a Mac, opened the link it printed in a new Chrome window (dark look), made the space **Larkmoor Seeds** as **Ana Lee**, and walked the first day with the mouse and keyboard. Steps marked **seen** were looked at on that program; steps marked **code** were read from the app, specs and tests in `web/app`, `crates/` and `knowledge/`, and were not walked in this session. The counting of what is "seen" is exact; the labels in the code steps are quoted from the code.

The walk's own rough places are collected at the end, numbered `N1`–`N12`, each next to the step it belongs to; they are my notes, for the owner to keep or throw away.

## The map

```text
A person arrives
├─ A. Desktop app, first run                 (code — docs/desktop.md, first-day spec)
│   └─ makes "My space" → Home; no account, key, terminal or folder
├─ B. Browser first day: factkeep server new → the link with /begin#code   (seen)
│   └─ S1.1 Make your space ──► S1.2 "Larkmoor Seeds is ready" ──► S1.3 Home
└─ C. A blank space made before 0.5, or with `factkeep server workspace add`  (code — company-starters spec)
    └─ the first time a person opens it in the app: the three Company pages + Start here, once

Home of a new space (no page of the person's own beyond Start here)          (seen)
├─ Welcome to Factkeep · "Write anything here. It saves as you go, and every version is kept."
├─ [Write a page] ──► S1.7 first page of one's own
├─ YOUR PAGES: Start here ──► S1.4
├─ COMPANY: "Every person and helper in this space reads these; fill them in as you go."
│   ├─ About the company ──► S1.5
│   ├─ How we work here
│   └─ Products and services
└─ GET STARTED
    ├─ Take the 3-minute tour ──► S1.6 (5 steps)
    ├─ Bring in notes ──► S2.9
    └─ Create a space ──► S2.10 (S2.11 with AI)

Side list (personal space)                                                      (seen)
├─ Larkmoor Seeds (space menu) ──► S2.8
├─ Search ⌘K ──► S2.4
├─ New page
├─ Home · Today (S2.2) · Graph (S2.3)
├─ Pages: Start here, Spring seed list, …
├─ Company: Handbook, Policies, Mandates, Kinds, [Views, Skills]
├─ Trash
└─ Ana Lee ──► S2.7 (Settings: Look / Your account / Your computers · Space / Members / Agents / Plugins / Safety · Access: Vault / Models / Profiles)

The first page written
└─ Home changes (seen): "Good morning, Ana Lee" · "Pick up where you left off, or start something new."
   ├─ YOUR PAGES: Start here, Spring seed list
   └─ the Company section is gone from Home; Company stays at the side
      └─ "Create a space · Bring in notes from a folder · Take the 3-minute tour"

Working with agents and AI                                                      (mostly code)
├─ a new agent (Claude Code, Codex, another program) ──► S3.1
├─ the built-in admin, in every space ──► S3.2
├─ a task, hand work over, a plan first, a yes ──► S3.3
├─ Create a space → Start with AI → "Set up this space" for admin ──► S2.11
├─ Settings → Access → Vault, Models, Profiles ──► S3.4
├─ an agent's Profile and "In a window" → Open Claude Code ──► S3.5
└─ the command line: factkeep launch, factkeep start, factkeep mcp, plugins ──► S3.6
```

## 1. The first day

### S1.1 Make your space — seen

The link from `factkeep server new` opens `/begin#code`. The page says **Make your space**, with an icon of two people.

- **Your name** — placeholder "Ana Lee"; autofocus.
- **What is it called?** — placeholder "Larkmoor Seeds".
- Two plain lines: "**Closed to others.** Only people and agents that you let in can see it" and "**Your own pages.** Write now; bring in a folder later if you want".
- One button: **Make the space**.

No key, no terminal, no folder, no agent, no account, no code. Pressing Enter in the second field sends the form. (N1, N2, N11)

### S1.2 "Larkmoor Seeds is ready" — seen

After the form, the same tab shows a flag and **"Larkmoor Seeds is ready"**, "You are signed in on this browser. Open your space and start writing.", and one button: **Open Larkmoor Seeds**. The address is `/begin`; no key is shown. Pressing the button opens Home.

### S1.3 Home of a new space — seen

The first screen of the space, at `/s/<address>/home`. The window's title is "Home · Factkeep"; the side list is on the left, the page in the middle; top right says "Saved".

- **Side list:** Larkmoor Seeds ▸ · Search (⌘K) · New page · Home (selected) · Today · Graph · **Pages** (Start here) · **Company** (Handbook, Policies, Mandates, Kinds) · Trash · **Ana Lee** (avatar "A").
- **Home:** a home sign, "Home" (small), **Welcome to Factkeep** (big), "Write anything here. It saves as you go, and every version is kept.", a solid blue **Write a page** button.
- **YOUR PAGES**: a row, **Start here**.
- **COMPANY**: "Every person and helper in this space reads these; fill them in as you go.", then **About the company**, **How we work here**, **Products and services** — each with a small sign and a title.
- **GET STARTED**: "New here? Take a quick look around. Nothing changes until you choose.", then a card **Take the 3-minute tour** with "A quick walkthrough: write a page, keep its history, and see how helpers ask first."; below the fold, **Bring in notes** and **Create a space** (code shows them; the first card peeks at the bottom edge of a 921-pixel window — N3).

This is the state after the 0.5 seed change: a new space has the three Company pages and **Start here**, a page of the person's own. Until the person writes another page, Home shows Your pages (Start here), the Company section and Get started.

### S1.4 Start here, the page of your own — seen

Open **Start here** (from Your pages or the side list). The page is at `/pages/start-here`.

- Small sign and title **Start here**; under it a green dot and "Approved by Ana Lee, just now" (N4).
- An "Add a comment" line with the avatar "A".
- The text: "This page is yours. It is here so that a space on its first day has something of your own to write in. Change it, or throw it away and write another."
- **What do you want to write down?** — "Say in a few plain words what you want to keep, plan or share. A line is enough to begin."
- **What happens to it?** — "The page saves as you write, and every version stays. Add a table, a picture or a link to another page whenever it helps."
- **To fill in** — three questions: "What is this space for, in your own words?", "What do you want to write down first?", "Who do you want to work on it with?"
- "+ Add to this page" at the end.

Click into the text and type. The header changes to "Start here  Writing. Esc when done"; top right says "Saved". After the change the page says: "You changed this after your yes: **the text**. just now.  **Yes, take it**  **See what changed**" (N5). **See what changed** opens a Before/Now panel with the added words underlined in green. **Yes, take it** shows a toast "You said yes." and the page is "Approved by Ana Lee, just now" again. The header still says "Writing. Esc when done" after Escape and after Yes, until the page is left (N6).

### S1.5 A Company starter page — code (seen in the film `first-day`)

**About the company** (`handbook/about`), **How we work here** (`handbook/how-we-work`) and **Products and services** (`handbook/offer`) are ordinary pages in the same editor, each approved in the maker's name on the day the space is made. They hold short headings and questions under **To fill in**; no price, date, client name or number is in them. They are read by every person and agent in the space; only people change them. Changing one asks "Yes, take it" as in S1.4.

### S1.6 The 3-minute tour — seen

From Get started on Home, **Take the 3-minute tour** opens `/tour`. The page is **A three-minute tour**, with a row of five progress bars, "STEP 1 OF 5 · ABOUT 3 MINUTES" and a **Skip tour** link. Each step has a heading, a sentence, up to three points with signs, an EXAMPLE box, and **Back** / **Next** at the bottom.

1. **Welcome to Factkeep** — "A calm place for notes, and for the people and helpers around them. Start with a page; everything else is optional." Points: Write anything · Keep the story · Helpers ask first.
2. **Write anything** — "A page is a title and some words. Make one from Home or with New page, and it saves as you type." Points: Start blank · Folders are optional · Search from anywhere. Example: "Tea notes".
3. **Every page keeps its story** — "Every save is a version. Open History beside a page to see what changed, who did it, and when." Points: History sits beside the page · Look back without losing now. Example: a History panel.
4. **Helpers ask first** — "Assistants are optional. Add one when you want a hand; it suggests, and you stay in charge." Points: Suggestions wait in Today · You decide · Only a person approves. Example: "Waiting for you · Spring tea price" with "Yes, this one" / "No, and say why".
5. **Make it yours** — "That's the whole idea. Start with one space; add people, helpers or a folder only when you want them." Points: Home · Search · Pages; then "The desktop app is free, and needs no sign-in to write." and "Take this tour again from Home whenever you like." Buttons: **Back**, **Back to Home**, **Write your first page**.

### S1.7 The first page of one's own — seen

From Home, **Write a page** opens a new page at `/pages/untitled-<4 random>`: "Untitled" as the heading, a title field focused (placeholder "Untitled"), and "Write, or type / for blocks". Type the title ("Spring seed list"), press Enter, type the text. The header says "Writing. Esc when done"; top right "Saved"; the side list gains **Spring seed list** and the tab title becomes "Spring seed list · Factkeep". There is no "Draft" line and no approve button on this page — in a space with one person and no assistant, a page the person writes is theirs (the 0.5 rule). "+ Add to this page" is at the end.

### S1.8 Home after the first page — seen

Home now says **Good morning, Ana Lee** and "Pick up where you left off, or start something new." (N7), with **Write a page**, **YOUR PAGES** (Start here, Spring seed list), and under it one quiet line: "Create a space · Bring in notes from a folder · Take the 3-minute tour". The **Company** section is gone from Home; Company stays in the side list, and Start here is still in Your pages (the starter page never left). The side list has no Team rows (Members, Tasks, Journal) — a personal space is one person, the built-in admin and no folder.

## 2. An ordinary day

### S2.1 Home — seen

The same as S1.8. **Write a page** is the first action; the pages follow; only links that matter to the person stay quiet below. When something waits, Home adds "N things wait for you." with an **Open Today** button above the welcome (spec `first-day`; seen in the film and tests, not in this walk).

### S2.2 Today — seen

`/today`: a sun sign, **Good morning, Ana Lee**, "Saturday 2 January" (the program's clock), a week strip Fri 1 → Fri 8 with Sat 2 boxed, and **"Nothing waits for you"** / "Your agents ask when they need you." In a space with agents or work, this is where waits, the person's tasks, questions, mentions and briefs appear (docs/today.md).

### S2.3 Graph — seen

`/graph`: top row **Graph** · **Map** · **Trace**; chips **Everything 5** · **Waits for you 0** · **Out of date 0** · **Not approved yet 1** · **Not connected 5**; "Search in the graph"; zoom controls at the bottom right; a note "5 things, 0 lines". The left panel **Show** has Lines (Rests on, Links to, Made by, Approved by), Also show (Measured values, Tasks, People and agents), Colour by **Place**, and a legend: Handbook 3, Other 2, "A green ring: approved". The five things are About the company, How we work here, Products and services, Start here and Spring seed list. (N8)

### S2.4 Search and the command palette — partly seen

The side list's **Search** (shown with ⌘K) opens a dialog **"Find a page, do something, or ask"** with a search field. Before typing, it lists **Anywhere**: Side list (S L), Show or hide the keys (?), New page (A P), New task (A T), Hand work to the team (H), Invite a person, New agent, Settings (⌘,), Connect a plugin, Go to Today (G T), Go to Home (G H), then Go to the pages (G P), Go to the tasks (G K), Go to the agents (G A), Go to the members (G M), Go to the journal (G J) (the last four were in the page tree). Typing a page's words finds the page; the keyboard shortcuts are shown as two letters. Pressing ⌘K on the Graph page in this walk did not open the dialog; the side list's Search did (N9). "or ask" is in the title: asking is only possible when a model and profile answer (S3).

### S2.5 A page's history and its menu — code

Beside a page: a star (favourite), comments, history/version panel (open "the panel beside a page and choose History", the tour's step 3), a split view, and a "…" menu with the page's actions (copy, move, trash, and so on). Every save is a version; bringing an old version back adds a new one and never overwrites (docs/history.md, tour step 3). The **Trash** in the side list holds removed pages; a page thrown away stays there (seen in the tests; not in this walk).

### S2.6 Trash, favourites, folders, comments, numbers — code

The side list's **Trash** lists removed pages; a star keeps a page at hand; folders group pages; comments sit on words; a table or a view of numbers is made from a page's fields (docs/pages.md, docs/views.md, docs/comments.md). Not walked here.

### S2.7 Settings — code

The settings dialog is reachable from the palette (Settings ⌘,), from the space menu ("Settings of this space") and from the person's menu at the foot of the side list. It has three groups:

- **You:** Look · Your account · Your computers.
- **<the space's name>:** Space · Members · Agents · Plugins · Safety.
- **Access:** Vault · Models · Profiles.

In a personal space the Team rows stay out of the side list, while settings still has Members and Agents.

### S2.8 The space menu — code

The name at the top of the side list opens: **Your spaces** (each space, to switch; role in small words) · **Settings of this space** · **Invite a person** (a manager) · **New space** (a manager) · **Add one with a key** (leads to `/sign-in`).

### S2.9 Bring in notes — code

**Bring in notes** (Get started on a new Home; a quiet link on an everyday Home; and Settings → Space) opens `/bring-in`. Choose a folder of Markdown notes, review the names that will come in (names that may hold a secret are left out and counted), and press **Bring in N notes**. Notes come in as a copy; the folder is not changed (docs/start.md, docs/existing-notes.md). Not walked here.

### S2.10 Create a space — code

**Create a space** opens `/create-space`: **Name of the new space**; **Files and folders** with **Add a folder…** and **Add files…** ("Any kind of file: notes, PDFs, pictures, spreadsheets. Nothing yet."); a checkbox **Start with AI**; and **Create space** / **Back to Home**. On its own it makes a new space with the starter pages (S1.3) and copies the files in; the new space opens from "Open <name>".

### S2.11 Create a space with AI — code (and the film `first-day`'s neighbour)

Ticking **Start with AI** shows: "**Assistant: admin** — the built-in assistant of the new space.", a textarea **What should the space be for?**, and the hint "After you press **Create space and task**, the new space opens with the task **Set up this space**. Hand it over to admin there. Admin writes a plan first; you approve the plan, and then it builds the space." The button becomes **Create space and task**.

What it makes: the space first (with the starter pages), the chosen files kept as a hidden handout, and a real task whose own page is **Set up this space** — plan first, not handed over, with the files as its inputs. Its text has **What I want** (the person's words, or "Arrange these files into a clear, calm space of their own."), **Files I brought**, and **How to do it, for the assistant** ("Plan first. Write a plan that says what the space will hold: … Do not write any page yet. After I approve the plan, build the space in this space: …"). The browser goes straight to that task's page.

On a task's page the person has **Hand over** (and, in the menu, **Hand over, plan first**); before handing over, a change by someone else says "… changed this page while you had it open. Read what is new before you hand it over." with **I read it**. After the hand-over the task waits for the assistant's plan; the plan waits in Today for the person's yes (S3.3).

### S2.12 The next day — code

Open the space again: Home, no setup. Today shows the week and what waits; a task or an agent's question waits as **"N things wait for you"** on Home and in Today; a page's history beside it holds every version. The tour can be taken again from the quiet link on Home.

## 3. Agents and AI

### S3.1 A new agent — code

The palette's **New agent** (or Members → New agent) opens a small form: a name, what it does ("about"), and a program with **Claude Code** chosen by default (the menu offers Claude Code, Codex, "Another program"). Creating it opens its agent page. An agent has its own page at `/agents/<name>`: **Give work**, **Start it**, **Bring it back**, **Take it back**, its properties (With — its program, Profile, Model key), and tabs Overview, Inbox, Outbox, Tasks, Journal, Settings. A person says yes to an agent's handbook before it comes in (docs/people.md, docs/your-agent.md).

### S3.2 The built-in admin — code

Every space has **admin** from its first day (`agents/admin`), with its handbook and a folder of its own. In a personal space it is the only assistant, and the Team rows stay hidden; its page is reachable from members/agents or the palette. Its seed sets `place = "writes"` and `window = true` and no program; "In a window" is shown only when an agent has a program and a profile whose route has a saved key (S3.5).

### S3.3 A task, a hand-over, a yes — code

**New task** (A T) or **Hand work to the team** (H) from the palette, a task's page from a page or the tasks list, and the board list the work. A task's own page is a real page; its person hands it over with **Hand over** or **Hand over, plan first**. An agent that works claims it, asks a question when it needs one, and hands in; the result waits in Today for a person's yes. Until then the desk shows the read-only result and **Yes, take it** / **No, and say why**; the agent never approves its own work (tour step 4, docs/tasks.md).

### S3.4 Access: Vault, Models, Profiles — code

**Settings → Access** has three parts:

- **Vault** — "Services" with **+ Add a service** (DeepSeek, Anthropic, OpenAI, OpenRouter or another compatible address for models; GitHub, Stripe, Slack, Notion, Postgres or another for services; also other secrets and values), each saved once and never read back; "The router adds this key to model calls; no agent ever sees it." for a provider key.
- **Models** — **Routes** with **+ New route**: a Name, a **Door** (Anthropic Messages or OpenAI), and one to eight models added in order; "A route tries its models in order. It uses one door, and every model in it speaks that door."; and **Providers**; "Provider keys never reach an agent. A route falls back when a model fails or runs out. Today: …".
- **Profiles** — "A profile is one model route, the services it may use, and the hosts it may reach. Give one to each agent once." **New profile**: Name, a line about it, a **Model** route. Its page has **Model**, **Services & secrets** with **+ Add** ("Give something to Coder": choose a service/secret/value, **How the agent gets it**: Environment or tools, **Give it**; e.g. GitHub → `GITHUB_TOKEN`), and **Hosts** (the host the grant may reach, e.g. `api.github.com`).

The walk's screenshots of this are the film `access` and its still, `docs/pictures/access.`* (the flow: a DeepSeek key and a GitHub token in Vault, a route "Smart" naming `deepseek-flash`, a profile "Coder" with the route and the GitHub grant, then the agent's page). DeepSeek is reached through the Anthropic Messages door in these recipes, so a Claude Code window can use a DeepSeek key through the router.

### S3.5 An agent's profile and "In a window" — code

An agent's page shows **Profile** (the name of its profile and its route) and **Model key** ("Saved. The router adds it to model calls; the agent never sees it.", or "A provider in its route has no key yet. Add it in Vault."). A manager can change the profile from the profile row. When the agent's program is Claude Code (or Codex), its profile has a route on that door, and the provider's key is saved, the page has **In a window**: **Open Claude Code** (or **Open Codex**) opens a dialog **Open Claude Code with Coder**: "A new terminal window starts with these settings. Nothing is typed, and no provider key is shown.", the environment names it would get (for example `ANTHROPIC_BASE_URL`, `ANTHROPIC_AUTH_TOKEN`, `GITHUB_TOKEN`), a warning, and "The command carries no secret: `factkeep launch coder -- claude`", with **Open Claude Code**, **Copy command** and **Cancel**. That pass copies the command for a terminal on this Mac (the dialog says so after Copy).

### S3.6 The command line and plugins — code

`factkeep launch <profile> -- claude` (or `-- codex`) starts the program with the router and a profile token; `factkeep start admin` (or an agent's name) starts an agent on the command line; `factkeep mcp` and **Connect a plugin** join a program; `factkeep runner setup` asks three questions when a profile answers and runs agents on a Mac; a runner asks the server for its agent's profile at each start (docs/agents-that-run.md, docs/commands.md). Not walked here.

## My notes while walking (for the owner to confirm or reject)

These are the places I would look at first; none is a decision.

- **N1 (S1.1).** The form's placeholders are "Ana Lee" and "Larkmoor Seeds" — the invented names of the film. A new person may think they are examples to keep or real defaults. Consider neutral examples or a first line that says "you can change this later".
- **N2 (S1.1).** Nothing on the form says the space can be renamed, that another person can be invited, or that AI comes later. That is on purpose (no setup), but the two bullets are the only words on what this is.
- **N3 (S1.3).** On a 921-pixel window **Get started** is at the very bottom; on a shorter laptop it is below the fold. The two paths a new person is meant to find first (tour and bring in notes) sit under Your pages and Company.
- **N4 (S1.4, S1.5).** Start here and the three Company pages arrive "Approved by Ana Lee, just now" — they are the person's first view of an approved page, and they wrote none of it. The approval line is true (the seed approves in the maker's name), but a new person reads it as "I approved this" (or "who is Ana Lee?").
- **N5 (S1.4).** On the very first edit of Start here the page says "You changed this after your yes: the text. just now. Yes, take it / See what changed". The person never gave a yes to Start here; the message and the "Yes, take it" button (the same as for a team's approval) teach that editing one's own page asks for an approval. The first page the person writes (S1.7) has no such line — the two pages behave differently in the first five minutes.
- **N6 (S1.4).** After pressing Escape and after **Yes, take it**, the header still says "Writing. Esc when done" until the page is left. It is not clear whether the person is still writing or not.
- **N7 (S1.8).** At 00:20 (after midnight) Home and Today say **"Good morning, Ana Lee"**. The greeting counts any hour before 12 as morning; it should say evening/night after midnight (or its own words for that).
- **N8 (S2.3).** On a two-page space the Graph says "Not approved yet 1" (Spring seed list — a page in a personal space that never needs a yes) and "Not connected 5" (every node). For a new person the first look at the graph is a set of numbers that mostly say something is missing.
- **N9 (S2.4).** ⌘K on the Graph page did not open the palette in my walk; the side list's Search did open it. The palette is also the only place where New task, Hand work to the team, Invite a person, New agent, Connect a plugin and "ask" live, so a shortcut that does not answer on every page is a gap. In a personal space the palette still lists Go to the agents / members / journal, and titles the dialog "…or ask" although no model answers yet.
- **N10 (S1.3, S2.2).** The new side list has **Kinds** under Company from the first minute (with Handbook, Policies, Mandates). "Kinds" is a word from the manual; a new person has no way to guess it. Policies and Mandates are empty rooms on the first day.
- **N11 (S1.1).** After "Make the space", Chrome offered "Save password?" in this walk. It is the browser's, not Factkeep's; still, the sign-in form of a space with no password may be inviting it (autocomplete on the fields).
- **N12 (S1.3, S2.1).** The address bar shows `/s/f5e01fd352af7ae6/home` — a random 16-hex address a new person sees at once. It is the space's address (the design); saying so in a word would help.

## Not walked, not tested here

- The desktop app's first run (A), the ready page on a Mac, and the self-update (docs/desktop.md) — not walked in this session; the browser first day was.
- Bring in notes (S2.9), Create a space and Create a space with AI (S2.10–S2.11), Settings and the space menu (S2.7–S2.8), the history beside a page (S2.5), and the whole of S3 — read from the app, the specs and the tests; not clicked through in this session.
- No change was made for this document. The program, the spec and the tests are as the 0.5 tree had them; the walk's space is a throwaway server in `/tmp/fk-walk/team`.
