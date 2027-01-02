# Onboarding, simpler

**The first screen, the tour, Create a space, the agent page, Access and one-click setup — a plan and mockups from the owner's comments C1–C8, 2 January 2027**

The owner read the 0.5 onboarding walk ([onboarding-ux.md](onboarding-ux.md)) and left eight comments ([onboarding-ux-comments.md](onboarding-ux-comments.md), C1–C8). This plan turns them into one direction: **open, write, and get an AI helper in one click.** The screens are mocked in [mockups/onboarding-fix/](mockups/onboarding-fix/README.md). Nothing is built yet; the owner reads the mockups and settles the open choices, then the work goes through OpenSpec and the team.

## The target in one picture

```text
First open  ──►  Home (a space named “My space”; no form)  ──►  write a page
                    │
                    ├─ Get started: take the tour · bring in notes · create a space
                    │
                    └─ an agent  ──►  its page: read the handbook, click once
                                        ├─ Built-in  → starts; asks a DeepSeek key only if none is saved
                                        └─ Claude    → opens Claude Code or Cowork with the prompt

Create a space  ──►  one form: name · prompt (a default in it) · files · how to make it
                      how: from a script/process that exists  or  with AI
                      AI: Built-in (key if missing) or Claude (opens/copies the prompt)
                      → the task is made and handed to the AI

Access  ──►  Vault (keys) + Models (the model). No profiles.
             What an agent may use (model, services, hosts) lives on the agent.
```

Eight sentences for the eight comments:

- **C1 — the first screen:** no Make your space form and no “is ready” page. The first link signs the browser in and opens Home of “My space”; another browser sees a small sign-in. Home stays as it is today.
- **C2 — the tour:** a guide to the real features, with a picture and a text beside every step and a Try it action; more value, less explanation.
- **C3 — Create a space:** one form like the current card: name, a prompt field already filled with a default prompt, folders and files below, then how to make it — a script or process that exists, or AI (built-in, or local Claude).
- **C4 — agents:** one page and one flow for admin and for every agent: the same With, Model, tabs, Settings and primary button; admin’s own words stay, its separate UI goes.
- **C5 — Access:** drop the profile concept. Vault and Models stay; what an agent may use moves onto the agent’s own Settings; “In a window” becomes one button on the agent.
- **C6 — setup:** one click. Built-in: starts at once, asks a DeepSeek key only if none is saved. Claude: opens Claude Code or Cowork with the prompt. No Mac chooser, no terminal, no code, no questions; the full flow is redesigned.
- **C7 — no keys for people:** the sign-in never asks for a key. Invitations are links; the only key anyone types is the model provider’s key (DeepSeek) for built-in AI, and that screen links to where to get one.
- **C8 — no account screen now:** there is no cloud yet and the desktop needs no login. No email or passkey sign-in in this fix; the link enters Home, and a browser not signed in is told to open or ask for the link the owner sent.

## What was already there

This plan builds on work already done or planned; none of it is thrown away, but some wording and screens change:

- **The desktop already opens without setup** — it makes “My space” and shows Home ([open-without-setup](../../knowledge/changes/archive/2027-01-02-open-without-setup/proposal.md), 16 of 17 tasks). C1 makes the browser speak the same way.
- **The three-minute tour exists** — five text steps at `/tour` ([add-a-three-minute-tour](../../knowledge/changes/archive/2027-01-02-add-a-three-minute-tour/proposal.md)). C2 rebuilds its content and presentation.
- **Create a space with AI exists** — `/create-space`, Start with AI, the real task “Set up this space”, plan first ([create-a-space-with-an-assistant](../../knowledge/changes/archive/2027-01-02-create-a-space-with-an-assistant/proposal.md)). C3 changes the form and the hand-over; the task and plan flow stay.
- **Vault, Models, Profiles and the router exist** ([secrets-models-and-profiles](secrets-models-and-profiles.md); main specs `vault`, `model-router`, `agent-profiles`, `command-line`). C5 removes one layer.
- **Built-in agents, the DeepSeek Harness runner and the window texts exist or are being built** ([offer-built-in-agents](../../knowledge/changes/offer-built-in-agents/proposal.md), [run-dsh-agents](../../knowledge/changes/run-dsh-agents/proposal.md), [open-in-a-window](../../knowledge/changes/open-in-a-window/proposal.md), [run-another-harness](../../knowledge/changes/run-another-harness/proposal.md)). C6 changes how a person turns them on, not what runs underneath.
- **Where these promises live:** many 0.5 behaviours exist only in open changes (`first-day` in `open-without-setup`, `built-in-agents` in `offer-built-in-agents` 7/16, `agents-as-pages` in `make-agents-ordinary-pages` 0/10) or in Complete-but-unarchived ones (`create-a-space`, `tour`, `company-starters`); `knowledge/specs` is written only by `cargo xtask archive`. The stages below respect that.
- **An agent page as a page like the others is planned** ([make-agents-ordinary-pages](../../knowledge/changes/make-agents-ordinary-pages/proposal.md), 0 of 10 tasks) and the agent page exists; C4 finishes the job and makes admin use the same page.

## 1. The first screen — C1, C7, C8

**Mockup:** [01-entry-and-tour.html](mockups/onboarding-fix/01-entry-and-tour.html) (screens *Home first*, *Sign in*, *Before*).

**What changes:**

- The **Make your space** form (your name, what is it called) and the **“… is ready”** page go from the first day.
- The first-space link (`/begin#code`, as printed by `factkeep server new`) **signs that browser in and opens Home** of a space named **“My space”**; the person is **“You”** (the desktop uses the computer’s name, as it already does). Both names are changed later in Settings → Space → Name and Settings → You → your name (today shown read-only; the Edit controls are new).
- **Home stays as it is today** (the owner’s addendum to C1): Welcome to Factkeep, **Write a page**, **Your pages** with **Start here**, **Company** with the three starters, and **Get started** with the tour, Bring in notes and Create a space.
- A browser that is **not** signed in (another computer or browser) gets a **fallback page with no fields** — there are no accounts yet (C8): “Open the sign-in link <owner> sent you, or ask <owner> for a link” (a self-hosted owner sends a link). No email, passkey or key field; no make-space form and no “where do I get a key?” (C7, C8).
- **No keys for people (C7).** A person never sees, types or copies a key to get in: no “paste your key” screen, no `fk_…` string to keep, no “where do I get a key”. The first `/begin#code` link is a link, not a typed key; invitations are links or emails; the space menu’s “Add one with a key” goes. The one key that stays is the model provider’s key (DeepSeek) for built-in AI (C6): it is a shop’s key, not a Factkeep sign-in, and its dialog links to where to get one and says it is saved once and never shown again. Keys that machines or agents use to talk to the server stay under the hood. Existing signed-in browsers stay signed in. This replaces the earlier self-hosted “key under Advanced” of accounts-and-cloud.md. **No account sign-in in this fix (C8):** email one-time link/passcode and passkey wait for the accounts and cloud plan ([accounts-and-cloud.md](accounts-and-cloud.md), `try-first-and-sign-in-normally`); today the desktop needs no login and the browser enters by link. Later, with the accounts and cloud plan, the desktop has an **optional login** — a person may log in or not, and a **login screen still exists** for those who do — with a normal account (email link/passcode, passkey), never a key (C8 addendum 2; the local desktop stays free and account-free).
- **What `/begin#code` means now:** “enter this space on this browser”, one time and for ten minutes; no form, no ready page. The desktop app never shows a screen at all.

**Proposed vs open:** the space name “My space” and the name “You” (proposed; the owner’s C1 left “what the first space is called” open); a browser that is not signed in gets a link-only fallback page — no account sign-in in this fix (C8). **Open:** what that page says exactly and how the owner sends a sign-in link for another browser; whether “no key concept” also reaches the command line (`factkeep login`) or only the screens a person sees (proposed: a person never types a key anywhere the app shows them).

## 2. The tour — C2

**Mockup:** [01-entry-and-tour.html](mockups/onboarding-fix/01-entry-and-tour.html) (screens *Tour*, *Try it*).

**What changes:**

- `/tour` becomes a **guide with pictures and text** to the things a person can really do here. Six short steps, each with **(a) a real screen picture** (a capture of this app), **(b) two or three sentences** on what the person can do and why it is worth it, **(c) a Try it action** that opens the real thing:
  1. **Write a page** — type, it saves; Try it: Write a page.
  2. **Find anything** — Search ⌘K finds words and jumps; Try it: open Search.
  3. **Look back** — the history beside a page; Try it: open a page’s History.
  4. **Bring in notes** — a folder of Markdown comes in as a copy; Try it: Bring in notes.
  5. **Ask a helper** — hand over a task, a helper works, its result waits for your yes; the helper starts in one click (C6); Try it: open Today / a helper’s page.
  6. **Make it yours** — a space of your own, made by a script/process or with AI (C3); Try it: Create a space.
- Entry stays **Get started** on Home; an everyday Home keeps a quiet link. The ending is a real action (**Write your first page** or **Back to Home**); a reader sees every step and no write action. The tour is still a guide: it adds no page and asks for no setup.
- **Pictures stay true:** the pictures are real captures of the app (kept beside the tour and refreshed by the change that changes the screen); a test checks each step has a picture, a text, and an action. Close mockups are allowed only where the real screen cannot be captured.

**What goes:** the five text steps with EXAMPLE boxes and the “a quick look around” that teaches principles only. **Open:** six steps at about three minutes (proposed); links that open the real action, not a forced overlay (proposed); no seeded demo space (proposed; the tour stays a guide).

## 3. Create a space — C3

**Mockup:** [02-create-space-and-agent-ui.html](mockups/onboarding-fix/02-create-space-and-agent-ui.html) (screens *Create a space — states*).

**The form, top to bottom** (proposed: the same card look as today’s Create a space, shown as a modal over Home, opened from the same places — Get started, Settings → Space, the space menu’s New space, Bring in notes; it can stay a page if the owner prefers):

1. **Name of the new space** (as now; placeholder Tea shop).
2. **What should this space be?** — one prompt field, **already filled with a default prompt**, editable. Proposed default: “Set up this space: a home page, the pages that matter here, and a plan first. Ask me before inventing names, prices or facts.” An empty field means the default.
3. **Files and folders** — Add a folder… / Add files…; the chosen files and what stays out, as now. Any kind of file.
4. **How to make it?** — two choices:
   - **From a script or a process that already exists.** Today this is the plain way: the starter pages and the files copied in. Proposed: a small list of available ways, with **Plain space — starter pages and files copied in** as its first item; a script, or a playbook (our name for a process with steps) from the folder or marketplace, can appear in this list later. **Open:** exactly what the owner means by “script hoặc process có sẵn”.
   - **With AI.** Then choose **Built-in** (works by itself; DeepSeek · deepseek-flash; needs a DeepSeek key only if none is saved) or **Claude** (Claude Code or Cowork; works in its window; no key needed from Factkeep).
5. One button: **Create space**. There is no Start with AI checkbox, no “Assistant: admin” line, and the prompt is not hidden behind a choice.

**What happens on Create:**

- **Script/process:** the space is made with the starter pages and the files copied in, and opens (as now).
- **AI:** the space is made first; the files are kept as the task’s inputs; the task **Set up this space** is created with the prompt and the files, **and handed to the AI**. Plan first stays: the AI writes a plan, the person approves it, then it builds the space.
  - **Built-in:** handed over at once. If no DeepSeek key is saved, the form asks for it once (one small field or dialog, Save key; never shown again); if a key is saved, one click is enough. The built-in agent starts by itself (C6) and the browser goes to the task or the new space.
  - **Claude:** the task is created and waits (State To do). On the desktop Factkeep **opens Claude Code or Cowork with the prompt**; in a browser it shows the prompt with **Copy prompt**. The prompt includes the space, the task, the person’s prompt, and how to join and take it. No key is shown; what Claude reads goes to its maker.
- **The hidden Set up goes away:** with C6, admin starts in one click and its key is asked here only if missing — so the space made with AI no longer hides its own set-up (N20).

**Open:** modal or page; the default prompt wording; whether the built-in key is asked inline in the form or in a small dialog after Create; whether Claude is the only local AI or Claude Code / Cowork / Codex; where scripts or recipes come from in “script/process”. **Proposed:** modal; the default prompt above; key dialog only if missing; Claude Code + Claude Cowork as the local choices; plain process as the only built-in script for now.

## 4. One agent page for every agent — C4

**Mockup:** [02-create-space-and-agent-ui.html](mockups/onboarding-fix/02-create-space-and-agent-ui.html) (screens *Agent page — Before*, *After: admin and researcher*, *Add an agent*).

**What changes:**

- **One page template for all agents** — admin, researcher, writer, builder, an agent of one’s own: icon and cover, name, one state line, **With** (Built-in / Claude Code / Cowork / Codex / Another), **Model** (the default model or a route — **no Profile row**, C5), **one primary action** (Start or Open Claude Code, C6), the same tabs **Overview, Inbox, Outbox, Tasks, Journal, Settings** for everyone (admin too), its handbook and its yes on the page, Its pages.
- **Admin is an agent like any other.** Its page uses the same template. Its own words stay where every agent’s own words stand: “Helps the people of this space to begin, and keeps it in order.”, its round (“Each morning at 06:00 UTC”), its handbook. There is no separate “Not started yet/no With/Start it” UI and no “Set up admin” that lives only on All pages; admin’s one-click Start is on its page like everyone’s. Members lists it the same way. **The source of the old difference:** admin is seeded as a window agent (no program) and becomes the built-in DeepSeek Harness agent at its first yes (`offered::begin` renews it from the kit); one page keeps the version-checked, approver-only, all-or-nothing yes and the calm personal frame.
- **Adding an agent** is one small form: **Name**, **What should it take care of?**, **With** (Built-in / Claude Code / Cowork / Codex), with the presets **researcher, writer, builder** as one-click adds. The editor page “New agent — Writing. Esc when done”, with Profile and a separate handbook run, goes. Admin is already in every space and is not added a second time.
- **The yes is the click.** The handbook is on the same page, under the title row (and the words beside the button say what it reads and where that goes); the primary button (“Start researcher”, “Start admin”, “Open Claude Code”) is the person’s yes and starts it. When the handbook later changes, the button asks for the new yes with one click before it runs. Only someone who may approve or manage can say it; for anyone else the button says so. (No separate Your yes page for an agent added now.)
- **The “Set up <space>” list** keeps the space-level steps (what comes in, the pages, meeting the agents) and points at the agent’s own page for admin’s Start; it no longer carries a second way to set admin up. The Today “Set up this space” link stays for the team space.

**Open:** whether **New agent** should offer the built-in admin (proposed: no, it is already there); whether Built-in is a **With** choice (proposed: yes) and where Cowork/Codex sit in that menu; whether the click-yes replaces the handbook page entirely (proposed: yes for agents added now; an existing change of the handbook still asks again); what happens to the marketplace, “One that I already have” and “Let admin write its handbook” (proposed: kept as ways into the same agent form/page; admin’s preparation becomes an ordinary task, not a separate UI).

## 5. Access without profiles — C5

**Mockup:** [03-access-and-one-click-setup.html](mockups/onboarding-fix/03-access-and-one-click-setup.html) (screens *Access — before*, *after*, *Where things live*, *Agent settings*).

**What changes:**

- **The profile concept goes.** No Profiles page, no Default profile, no profile assignment, no Profile row on an agent, no Profile field in the add-agent form, no “Open Claude Code with Researcher” (it becomes the agent’s own button).
- **Settings → Access has two pages:** **Vault** (provider keys — DeepSeek, Anthropic, OpenAI, OpenRouter, another; services — GitHub, Stripe, Slack, Notion, Postgres, another; secrets and values; as now) and **Models** (the model the space uses). Proposed: one **Default model** — DeepSeek · deepseek-flash — with an optional “Another model” or fallback; named routes stay under the hood or behind that optional line.
- **What a profile held moves onto the agent:** the agent page → **Settings → Model & access**: **Model** (the default model or another), **Services & secrets** (e.g. GitHub `GITHUB_TOKEN`; Environment or Tools only), **Hosts** (e.g. `api.github.com`). One place per agent, no named bundle to create and assign.
- **The window way is one button on the agent** (C6): its dialog lists the environment names and the command for **that agent** — `factkeep launch researcher -- claude` — with no profile name; `ANTHROPIC_BASE_URL`, `ANTHROPIC_AUTH_TOKEN` and the same warning about running outside the wall.
- **Under the hood the router stays:** the provider key never reaches the agent; Factkeep’s router adds it to the call; the window launch carries a key for the agent, not the provider’s. The rules stay: a tools-only secret never reaches the agent; reserved environment names are refused; a host of a model provider is not granted; only managers change access; a change applies at the agent’s next start; the Vault is never readable by an agent.
- **Existing spaces migrate:** each agent gets its old profile’s route, grants and hosts copied into its own Settings (the members of Default get Default’s); named profiles disappear. No rule is lost, and no agent loses access it had.

**Open:** whether Models stays a page of routes or becomes one “model” picker (proposed: one default model, fallbacks optional); whether an agent can pick its own model (proposed: yes, from the same list; default for all); whether the router/route word is shown at all in the simple case (proposed: not on the first screen; a small “Another model” opens it); where services/secrets are granted (proposed: on the agent’s Settings, not in a profile). **This plan does not change** what may be kept in Vault or the security rules.

## 6. One-click agents — C6 (the full setup flow)

**Mockup:** [03-access-and-one-click-setup.html](mockups/onboarding-fix/03-access-and-one-click-setup.html) (screens *One-click agent*, *Key dialog*, *Starting*, *Claude prompt*, *Flow*).

**The flow, for every agent:**

1. **The agent exists** — admin in every space, or a new agent from the small form / a preset / the marketplace.
2. **Its page** shows its handbook and one primary button in the title row: **Start** for a built-in agent, **Open Claude Code** (or **Open Cowork**) for a Claude agent. The words beside it say plainly what happens: “Starting researcher lets it read all pages of this space. What it reads is sent to DeepSeek.” / “… to Claude’s maker.”
3. **Built-in — one click.**
   - A DeepSeek key is saved in Vault → click Start → a short **Starting…** state → **Works by itself**. Nothing else is asked: no computer, no command, no code, no download question, no daily-limit question, no profile, no second yes.
   - No key saved yet → the same click opens one small dialog, **“Add your DeepSeek key once”**: one password field (with a link to where to get one), **Save and start**. A button for “Not now” leaves the agent as it was with a plain “Needs a DeepSeek key” line and a Start button. The key is kept sealed in Vault and never shown again.
   - **Under the hood** Factkeep prepares the built-in runner (the DeepSeek Harness) and starts it on this Mac: a progress line while it gets ready; one default daily limit (proposed: the 5 million tokens a day of the earlier design, about 0.40 USD at the trial prices), changed in Settings, not asked; auto-start at login stays. If the agent cannot run by itself here (a server that is not this Mac, or not a Mac), the page says so in one plain sentence and offers **Open Claude Code** instead.
4. **Claude — one click.**
   - Click **Open Claude Code** (or **Open Cowork**) → on the desktop Factkeep opens the program with the prompt (or puts the prompt on the clipboard and brings the program forward); in a browser a small dialog shows the prompt with **Copy prompt** and says to paste it there.
   - The prompt tells the program to join the space and take the work: the task **Set up this space** when the agent was added by Create a space (with the person’s prompt and the files), or the waiting work when it is an existing agent. No key from Factkeep; the person’s Claude covers it; what it reads goes to Claude’s maker; it works while the window is open.
5. **States:** starting; needs a key (cancelled); Claude not installed or not opened (what to do); built-in not possible here (offer Claude); running. Every error says what is wrong and what to do next.

**What is removed from the setup:** the three-step **Set up researcher / Set up admin** page; **Choose the Mac**; the `factkeep runner setup …` command and its six-letter code; **Answer there** (privacy, download, key, daily limit); the **admin in your own window** and **in your own window** join texts (`factkeep login`, `factkeep start admin`) as a setup screen; **In a window** as a separate concept; the profile assignment; and the “Set up admin” that was only on All pages (or hidden, N20).

**What stays under the hood:** the runner, the DeepSeek Harness, the macOS wall, the daily limit and auto-start at login — prepared by Factkeep instead of by a terminal; the person’s yes before an agent starts; the one plain sentence about what is sent to the model; the option of Claude/Cowork; and the terminal commands for anyone who wants them (`factkeep runner setup`, `factkeep launch`, docs) as the advanced way.

**Where one-click applies (proposed):** the **desktop app**, and a **server running on this Mac** (the app can prepare its own runner and open Claude programs). A server on another computer or a non-Mac: the built-in agent cannot run there, so its page says so and offers Claude. A hosted/cloud runner comes with the cloud plan.

**Open:** what “cowork” is exactly (proposed: **Claude Cowork**, beside Claude Code; Codex and Another under With); whether the click includes the handbook yes (proposed: yes); the default daily limit (proposed: 5 million tokens a day, editable); whether any computer/“Runs on this Mac” is shown (proposed: only in Overview/Settings, not in the flow); whether `factkeep runner setup` stays as an advanced command (proposed: yes).

**The big engineering move:** the runner setup (npm download of the DeepSeek Harness, Node, the LaunchAgent, keys) moves from a terminal command into Factkeep. The desktop app (and a local server) must be able to prepare and start the runner without a prompt; the key comes from Vault; privacy and the limit are defaults and a settings row; failures are plain sentences. This is the riskiest part and should be built behind one switch so the Claude path and the old terminal command can carry the first release if it slips.

## Decisions for the owner

| # | Question | Proposed default | If you want otherwise |
| --- | --- | --- | --- |
| D1 | First space name and no name form (C1) | “My space” and “You”; rename in Settings; `/begin#code` enters and opens Home | name from the server/computer; another default |
| D2 | First screen when not signed in (C1, C7, C8) | no account screen yet: the link enters Home; a browser not signed in gets a link-only page (“Open the link the owner sent you / Ask <owner> for a link”); no key, no email, no passkey | a normal account now; straight in always; nothing |
| D3 | Tour (C2) | six steps with a real picture, a short text and Try it; about 3 minutes; links, not a forced walk | more or fewer steps; a guided walk; keep the text-only version |
| D4 | Create a space shape (C3) | a modal over Home with the current card look, same fields; or keep it a page | page instead of modal; other entry points |
| D5 | Default prompt (C3) | “Set up this space: a home page, the pages that matter here, and a plan first. Ask me before inventing names, prices or facts.” | the owner’s own words |
| D6 | Script or process (C3) | Plain space (starter pages + files) as the one built-in way; a script or a playbook later | a specific script or playbook; more ways now |
| D7 | Local AI (C3, C6) | Claude Code and Claude Cowork; Codex/Another under With | Claude Code only; more programs |
| D8 | Profiles (C5) | gone; Access = Vault + Models; model, services and hosts on the agent’s Settings; one default model | keep a lighter profile; drop Models too; one model for all |
| D9 | One-click built-in (C6) | the click starts it; a DeepSeek key only if none is saved; Factkeep prepares the runner; no Mac/terminal/code/limit questions | keep a computer choice; ask the limit; keep the terminal as the way |
| D10 | One click and the handbook yes (C4, C6) | the click is the yes (handbook on the page); a changed handbook asks for a new yes | keep a separate yes page |
| D11 | Default daily limit (C6) | 5 million tokens a day (about 0.40 USD at the trial prices), editable in Settings | another number; no limit; ask the first time |
| D12 | Claude prompt (C3, C6) | desktop opens the program with the prompt; browser shows Copy prompt; the prompt joins the space and takes the task | copy only; open only; a different prompt |
| D13 | Implementation order | 0) C1 (revise open-without-setup) · 1) C5 · 2) C4 + C6 · 3) C3 · 4) C2 | another order; all in one pass |

## Stages and OpenSpec changes (proposed)

The order below follows who owns each promise today. Capabilities that live only in an open change stay with that change (updated in place); a capability only in a Complete-but-unarchived change is archived first, then `## MODIFIED`; the main specs are modified directly. One scenario, one home — the old double-owned scenarios (`spaces` still says a key is shown and admin is started; `web-pages` still asks for the code-typed first step) are reconciled on the way.

| Stage | Change | Capabilities | Scope | Comments |
| --- | --- | --- | --- | --- |
| 0 | revise **`open-without-setup`** in place (+ reconcile `spaces` in `bring-a-team-into-a-space`) | `first-day` (open delta), `spaces` (open delta) | Drop the Make your space form: the first screen is sign-in or straight in; the first space (“My space”) opens Home; Start here, Company starters and Get started stay; `/begin#code` leads in. Finish the one open task (4.5, the old walks). | C1 |
| 1 | **`simplify-agent-access`** | `agent-profiles`, `model-router`, `vault` (MODIFIED main specs); `built-in-agents` (in `offer-built-in-agents`); `agent-page` (in `give-an-agent-its-page`) if access moves onto the agent | One simple access model: no separate Profiles layer; Vault and Models stay; route + grants + hosts on the agent (or a per-space default with an agent override); migrate existing profiles, Default, assignments and tokens without losing or widening anything; keep every access rule. | C5 |
| 2 | **`one-agent-page-one-click-setup`** | update `built-in-agents` (`offer-built-in-agents`), `agents-as-pages` (`make-agents-ordinary-pages`), `agent-page` (`give-an-agent-its-page`), `marketplace` (`add-from-a-marketplace`), `agent-onboarding` (`bring-a-team-into-a-space`), `web-pages` (`build-the-app-on-a-client`), `agent-sessions`/`agent-wall` (`run-dsh-agents`); `agent-runner`/`first-steps` (`start-with-one-line`) only if the join page changes; `desktop-app` (`open-in-a-window`) only if the desktop starts the runner | Every agent — admin, presets, custom, marketplace — has one page, one form/flow and one setup action; Set up lives on the agent’s page; one click starts an approved agent; built-in needs the DeepSeek key only when missing; Claude/Cowork opens the program or copies the prompt; the three-step Mac page goes; what runs the built-in agent and where the privacy, the download and the limit are told is specified. | C4 + C6 |
| 3 | **`create-a-space-in-one-form`** | archive `create-a-space-with-an-assistant` first, then MODIFIED `create-a-space`; C6 owns the “key if missing” line (pointed to, not copied) | One form with name, prompt with a default, folders/files, how it is made: script/process or AI (built-in or Claude); AI creates the task and hands it over; Claude copies the prompt; Start with AI goes. | C3 |
| 4 | **`teach-real-features-in-the-tour`** | archive `add-a-three-minute-tour` first, then MODIFIED `tour`; the Get started entry stays | `/tour` rebuilt as a value-first guide to real tasks with a picture beside each text, Try it actions, no side effects, the read-only case and a clear ending. | C2 |

**Why this order:** C5 is the pivotal decision — it changes where keys, models and grants live, so it comes before anything that shows an agent’s access; C4 + C6 share the same capabilities, tests and walks and are one agent story; C3 depends on C6’s key-if-missing and Claude prompt and on C5’s access; C2’s pictures must show the final screens, so it is last; C1 is independent and small, so it can go first and be shown to the owner quickly. `create-a-space-with-an-assistant`, `add-a-three-minute-tour` and `start-a-space-with-a-company` are Complete but not archived; nothing under `knowledge/specs` is written except by `cargo xtask archive`.

**Ownership rules (before writing any delta):** (1) a main spec exists in `knowledge/specs` → new change uses `## MODIFIED`; (2) the capability exists only in an open change → update that change in place; (3) it exists only in a Complete, unarchived change → archive that change first, then `## MODIFIED`; (4) one scenario text, one home. `xtask/src/scenarios.rs` pairs each scenario with a test. The exact deltas are fixed when each change is opened; these mockups are the design source.

**Existing contradictions to reconcile on the way:** `spaces` (`bring-a-team-into-a-space`) still says the key is shown and the page says how to start admin (the 0.5 ready page shows no key); `web-pages` (`build-the-app-on-a-client`) still requires the code-typed first step; `first-steps` (“a computer joins”) overlaps `spaces`; `agent-profiles` “The agent page shows its profile” overlaps `agent-page`/`agents-as-pages`; `create-a-space` “Start with AI…” overlaps `built-in-agents`; `tour` “Helpers ask first” overlaps `agent-onboarding`/`built-in-agents`. Pick one owner per scenario; retire a scenario only with a stated reason.
## Tests, docs and films to keep true

- **Guards (never weakened):** provider key never reaches an agent; a tools-only secret stays out of the agent; reserved environment names refused; a host of a model provider not granted; a person says yes before an agent starts; a used profile/agent keeps what it had; the Vault is never readable by an agent; no agent approves its own work; the protected rules in `AGENTS.md`.
- **Web tests:** `web/app/create-space`, `web/app/access` (vault, models, profiles → removed/moved), `web/app/agents` (new-agent, set-up, setup, front, its-settings, state), `web/app/welcome`, `web/app/tour`, `web/app/people`, `web/app/frame` (personal frame), `web/app/today`.
- **Server and CLI tests and walks:** `/begin`, sign-in and ready page; `create-space`, the task and its hand-over; profiles/access and the router; runner setup and launch previews; the agent pages; the walks (`first-day`, `agents`, `harness`, `set up`, `frame`, `admin_starts_where_the_step…`), the files `crates/cli/tests/server/…`, `crates/server/src/…`, `crates/contract` shapes where the API changes.
- **Films and pictures:** `docs/film/` stories and stills for the first day, access and the tour; `docs/pictures/…`; the review's own screenshots `docs/plans/onboarding-ux/` after the new UI is built, and `onboarding-ux.md`/`.html` refreshed to match.
- **Docs:** `README.md` (What is new), `CHANGELOG.md`, `docs/start.md`, `docs/desktop.md`, `docs/people.md`, `docs/your-agent.md`, `docs/agents-that-run.md`, `docs/deepagent.md`, `docs/settings.md`, `docs/commands.md`, `docs/tasks.md` where the hand-over changes; a decision note for the choices that outlive the change (no profiles; one-click setup; the first screen).
- **Films and pictures that do not exist yet:** no film covers the `/begin` Make your space form (the `first-day` film makes a space from the space menu) and none covers `/tour`; C1 has no form film to re-record for the form itself, and C2 needs new pictures — taken after the screens are final.
- **Gates:** each change: red test → implementation → green; `pnpm --dir web test` and types; `cargo xtask app` (first load under 200,000 bytes); `cargo xtask check`; `cargo xtask verify`; then archive the change and update the specs and the index.

## Risks, in order

1. **One-click built-in needs the runner prepared without a terminal.** The real runner needs a Mac that stays on, Node, the DeepSeek Harness (740 MB from npm), a LaunchAgent, the `/v1/join` handshake, the wall, and consent for what is sent and how much a day. “No Mac chooser, no terminal, no code” needs an answer for who runs the runner (the desktop app or the local server prepares it) and must not silently drop the disclosure, the download consent, the daily limit, the no-key state or the wall checks: the click carries the consent, the page states in plain words what is read and where it goes, the limit is a default in Settings, and the wall tries stay. If this slips, the Claude path and the advanced command carry the release while the built-in one-click lands behind a switch.
2. **Removing profiles is a data and security migration, not a UI cleanup.** Stored access settings, router tokens, runner resolution, the launch environment, the vault’s “used entry” refusal and every existing space’s Default/profiles/assignments move. The provider key must still never reach an agent; a tools-only secret must stay out of the environment; reserved env names refused; a provider host never granted; a change applies at the next start; a removed access ends its token. A lower-risk path is to collapse the UI first and keep profile records hidden underneath; a hard removal needs a migration scenario for every profile and assignment.
3. **Admin has two identities.** It is seeded as a window agent (`crates/server/src/seed/agent.toml`: `window = true`, no program) and becomes the built-in DeepSeek Harness agent at its first yes (`kits/space-admin/admin/agent.toml`: `window = false; runs = "plugins/dsh"`; `offered::begin` renews it). That swap is the real source of the C4 “With / Set up” difference. One page for admin must keep the version-checked, approver-only, all-or-nothing yes, the handbook and round approval, and the calm personal frame, while showing the same fields as any agent and moving Set up onto its page (N20/N21).
4. **The spec ownership is tangled before we start.** Many 0.5 promises live only in open changes (`first-day`, `built-in-agents` 7/16, `agents-as-pages` 0/10, `agent-page` 2/13, `marketplace` 1/9, `agent-onboarding` 29/34, `web-pages` 15/30) or in Complete-but-unarchived ones (`tour`, `create-a-space`, `company-starters`). Stale deltas already contradict the app (`spaces` says a key is shown; `web-pages` requires the code-typed step; `open-without-setup` task 4.5 is open). The stage table’s rules — update open owners in place, archive complete ones first, one scenario per home — are the guard.
5. **C1 shares `/begin#code` with the desktop first start** (`desktop/src/line.rs` posts `/begin`; `desktop/tests/packed.rs` parses `/begin#`). The link stays one-use and ten minutes, the code stays in the fragment, and no key may appear in a page, log or on disk (`spaces.rs` scans them). The fallback for another browser must not let a stranger into someone else’s space; sign-in tests move from keys to links now (accounts later), and key rules for machines and agents stay.
6. **Unifying admin and the agents touches the old walk tests.** `walk/frame.rs::admin_starts_where_the_steps_are`, `walk/harness.rs`, `walk/market.rs`, `starting.rs`, `set_up.rs`, `offered.rs` and the `hire`/`access` films set admin up from the old three steps; they move to the one-click/agent-page way without weakening what they prove. `web-pages` still names the code-on-page first step; it is reconciled, not deleted without a reason.
7. **Consent and honesty in one click.** The click covers the handbook yes, the download of the model program, and sending the pages to the provider. The page must say that plainly, the choice of Claude must say its maker instead of DeepSeek, and a changed handbook must still ask for a new yes. Only someone who may approve or manage may say it. A no must change nothing; no key, no run.
8. **Claude/Cowork opening is platform work.** On the desktop the app can open Claude Code with the prompt; Cowork may not take a prompt by argument (clipboard + bring it forward); a browser can only copy. `factkeep launch <agent> -- claude` replaces `factkeep launch <profile> -- claude`; the window still runs outside the wall, carries only an access token (never a provider key), scrubs inherited model keys and refuses an agent login, and says the wall is not there.
9. **The tour’s pictures can go stale.** Each picture is a real capture of the final screen, refreshed by the change that changes that screen; a test checks the picture exists, and the tour keeps adding no page, sending no request and asking nothing. The embedded app’s first-load budget and CSP stay.
## Not in this plan

- A cloud account, hosted models, billing, sync, or a hosted runner (see [accounts-and-cloud.md](accounts-and-cloud.md)); the normal account (email one-time link/passcode, passkey) is the `try-first-and-sign-in-normally` change and is not built in this fix (C8). Until it lands, the desktop needs no login and the browser enters by link; no screen asks a person for a key. Later the desktop has an optional login with a normal account and a login screen for those who choose it (C8 addendum 2), not a key; the local desktop stays account-free.
- A seeded demo space or a recorded fake tour; the tour stays a guide.
- A new marketplace, new scripts/recipes engine, or new playbooks: C3 may show the place where scripts/recipes appear, but building them is a separate change.
- Mobile, plugins, or changing what agents may do; the security rules of Access stay exactly as they are.
- Any code in this round: this plan and the mockups are for the owner to read; the OpenSpec changes come after the decisions above.

## Next steps

1. The owner opens the three mockups in [mockups/onboarding-fix/](mockups/onboarding-fix/README.md) and marks the choices in the Decisions table (D1–D13).
2. The team revises `open-without-setup` for C1 and opens the other changes in the order above (`simplify-agent-access`, `one-agent-page-one-click-setup`, `create-a-space-in-one-form`, `teach-real-features-in-the-tour`) with the proposal, specs, design and tasks; `openspec validate --strict`; the owner says go for each.
3. Build in the same order, red → green, with the tests, walks, films, docs and `cargo xtask verify`; update the review's screenshots after each stage.