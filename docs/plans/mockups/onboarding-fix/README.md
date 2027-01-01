# Mockups: the onboarding fix (C1–C8)

Static HTML mockups for the owner's comments on the 0.5 onboarding walk. They go with the plan [onboarding-fix-plan.md](../../onboarding-fix-plan.md) and the comments [onboarding-ux-comments.md](../../onboarding-ux-comments.md). Nothing here is app code; the screens are proposals for the owner to react to.

Open [index.html](index.html) for the hub, or open a file directly (they are self-contained dark HTML and open from `file://`):

| File | Comments | What it shows |
| --- | --- | --- |
| [01-entry-and-tour.html](01-entry-and-tour.html) | C1, C2, C7, C8 | The first screen without the Make your space form: the link lands on Home of “My space”; no cloud yet and the desktop needs no login, so a browser not signed in gets a link-only page (open or ask for the owner’s link) — no key, no account screen; before/after. The tour rebuilt as a guide to real features: a picture, a short text and a Try it action on every step. |
| [02-create-space-and-agent-ui.html](02-create-space-and-agent-ui.html) | C3, C4 | Create a space as one form: name, a prompt already filled with a default prompt, files below, how to make it — a script/process or AI (Built-in or Claude); AI makes the task and hands it over. One agent page for admin and every agent: the same With, Model, tabs, Settings and one-click button. |
| [03-access-and-one-click-setup.html](03-access-and-one-click-setup.html) | C5, C6 | Profiles gone: Access keeps Vault and Models; model, services and hosts move onto the agent’s Settings; Open Claude Code without a profile. Setup in one click: Built-in starts at once, asking a DeepSeek key only if none is saved; Claude opens Claude Code or Cowork with the prompt; no three-step Mac page, no terminal, no code, no questions; the flow diagram and the states. |

## What to look at, comment on

- **C1 — the first screen:** Home of “My space” directly (no form, no “is ready” page); a fieldless link-only page when the browser is not signed in (open or ask for the link the owner sent; no account yet). Defaults proposed: space “My space”, person “You”, rename in Settings, `/begin#code` enters and opens Home.
- **C7, C8 — no keys, no account screen:** a person never sees, types or copies a key to get in; invitations are links. There is no cloud yet and the desktop needs no login: the link enters Home, and a browser not signed in is told to open or ask for a link the owner sends; email/passkey sign-in waits for accounts; later the desktop has an optional login — a login screen exists for those who choose it, with a normal account, never a key; the local desktop stays account-free. The only key anyone types is the model provider’s key (DeepSeek) for built-in AI, with a link where to get one.
- **C2 — the tour:** six steps (Write a page · Find anything · Look back · Bring in notes · Ask a helper · Make it yours), each with a real picture, 2–3 sentences and **Try it**; about three minutes; links to the real action, not a forced walk.
- **C3 — Create a space:** one form: Name → prompt with a default → Files and folders → How to make it (From a script or process · With AI → Built-in or Claude) → Create space. AI: the space is made, the task Set up this space is made and handed; Built-in asks a DeepSeek key only if none is saved; Claude opens/copies the prompt. Open: the default prompt text; the “script or process” list; modal or page.
- **C4 — agents:** one page for admin and every agent (icon/cover, name, state, With, Model — no Profile, one primary action, the same tabs, handbook and yes on the page). Admin’s round and words stay, its separate page and the “Set up admin” on All pages go; adding an agent is a small form with the presets.
- **C5 — Access:** Vault + Models only; no profile, no assignment, no Profile row; the old profile’s model, services and hosts live in the agent’s Settings; Open Claude Code with the agent’s own command (`factkeep launch <agent> -- claude`). The security rules stay.
- **C6 — one-click setup:** the click is the yes: Built-in starts at once (key only if none is saved; Factkeep prepares the runner; no Mac/terminal/code/limit questions; a default limit in Settings); Claude opens Claude Code or Cowork with the prompt (desktop) or shows Copy prompt (browser). States: starting, needs a key, Claude not installed, not possible here.

## Deep links and screens

- **01-entry-and-tour.html** — `#home` (first screen), `#signin` (a link-only page: open or ask for the link the owner sent — no fields), `#tour` (six steps), `#before`; on Home toggle *First day / After your first page* and the callouts; in the tour, the step index, Back/Next, Skip and **Try it**; keys ←/→ move between steps.
- **02-create-space-and-agent-ui.html** — `#c3` (six states: plain, AI · Built-in with key, AI · Built-in no key, AI · Claude prompt, plain done, AI · Built-in handed), `#before`, `#after`, `#admin`, `#researcher`, `#add-agent`, `#notes`; `#c3/<state>` and `#researcher/<variant>` also work.
- **03-access-and-one-click-setup.html** — eight screens via `#s=<name>`: `Access before`, `Access after`, `Where things live`, `Agent page`, `Key dialog`, `Starting`, `Claude prompt`, `Flow diagram` (the tab bar also switches).

## How the mockups are built

Each file is one self-contained HTML (inline CSS and JS, no network), in the dark palette of the 0.5 review ([onboarding-ux.html](../../onboarding-ux.html)). Every screen has a small **Annotations** area that marks what is *Proposed* and what is *Open for the owner*, tied to C1–C6. Real walk screenshots may be linked from `../../onboarding-ux/` for the before state; the new screens are drawn.

## Decisions

The choices to settle are **D1–D13** in [onboarding-fix-plan.md](../../onboarding-fix-plan.md#decisions-for-the-owner). The mockups use the proposed defaults. After the owner settles them, the work goes into the stages in the plan's order: C1 (revise `open-without-setup`), then C5, then C4+C6, then C3, then C2.

Mockups only: no app code changed. All names and keys are invented.