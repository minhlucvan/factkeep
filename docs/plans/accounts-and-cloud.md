# No login until you want one

**Accounts, cloud and a free desktop — a staged plan, 1 January 2027**

Direction from the owner on 1 January 2027: “sign and key become a real wall… a normal login or no login at all to let user try first then decide to login or create account on cloud version, the desktop should be free.” The decision is recorded in [D-desktop-is-free-and-no-key-stands-first](../../knowledge/decisions/D-desktop-is-free-and-no-key-stands-first.md).

**Addendum, 2 January 2027 (C7 on the onboarding review):** no key concept for people. No screen asks a person for a key or where to get one; sign-in is an email one-time link or passcode, a passkey, or — on a self-hosted server before accounts — a sign-in link the owner sends; invitations are links. The only key a person types is the model provider’s key for built-in AI, with a link where to get one. This replaces “a key made for it, under Advanced” below.

**Addendum, 2 January 2027 (C8):** there is no cloud yet and the desktop needs no login; the onboarding fix does not build an account sign-in now. Today: the desktop opens directly; the browser first day enters by the link; a browser that is not signed in is told to open or ask for a sign-in link. The email one-time link/passcode and passkey are built with this plan (`try-first-and-sign-in-normally`). The owner added on the same day: “nhưng sau này desktop sẽ cần đăng nhập”, and then settled the question: “tuỳ user có login không, nhưng vẫn có màn login”. So when this plan lands the desktop has an **optional login** — a person may log in or not, and a **login screen still exists** for those who do — with the same normal account (email link/passcode, passkey), never a key; the local desktop stays free and account-free.

## The model

| Surface | Account | How a person gets in | What it holds | Price |
| --- | --- | --- | --- | --- |
| **Desktop app** | None | Open it. No sign-in, key or code ever for local use | Spaces on this Mac; files and local sync | Free |
| **Cloud trial on the web** | None at first | Arrive in a guest space; write and try. A normal account is asked only to keep it, sync it, share it or use hosted agents | A guest space, kept for a limited time | Free trial, then an account |
| **Factkeep Cloud account** | One account | Email one-time link or passcode, and a passkey; Sign in with Apple or Google as optional shortcuts | Cloud spaces, Mac ↔ iPhone sync, people, hosted agents, billing | Paid or free tier — to set |
| **Self-hosted server** (`factkeep server new`) | No account layer at first | Technical owner makes a space; another browser opens a sign-in link the owner sends (no key for a person; C7) | The team's own server | Self-managed |

**Rules that do not bend:**

- The desktop is free and works with no account and no network account. Signing out leaves the local workspace usable. Nothing local is gated behind sign-in.
- People never see a long `fk_…` key as part of using the product. Keys become internal tokens for the command line, agents and self-hosted servers; recovery is by the account, a passkey or the operating system's keychain.
- A visitor can try before creating an account. The guest space is a real, editable space, not a video or a slideshow; claiming it moves its pages and history into the new account, so nothing written is lost.
- No assistant setup on the default path asks for a pasted terminal command, an eight-letter sign-in code or a model API key. A hosted assistant comes with the cloud account; a local assistant is one press on a computer that runs it; bring-your-own model keys live under Advanced.
- The same first-day rule holds on every surface: no sign-in, key, account prompt, assistant entry, folder chooser or checklist before the first page. The free desktop is the reference.

## Target journeys

**1. First open on the Mac (already built).** The app creates My space and opens Home with no account, sign-in or key. Write a page, close, reopen: the page is there, still no account. This is the reference experience for every other surface.

**2. Try on the web, keep it later.** The visitor opens the web version and is placed in a guest space with a welcome page and a sample note. Nothing asks for an account. When they write something, a quiet line offers “Keep this space” and explains that an account keeps it on this and other devices. Creating an account claims the guest space; ignoring the line keeps using the guest space until it expires. The exact expiry (7 or 30 days) and whether expired guest spaces can be recovered is an owner decision.

**3. A normal account.** Email with a one-time link or passcode is the base; a passkey is offered at the same time and becomes the usual way back. Sign in with Apple and Google are optional shortcuts. There is no password to invent, no key to store. Account settings show which Macs and phones are signed in, with “Sign out” on each; recovery is by email or passkey.

**4. iPhone.** The phone gets the same normal sign-in, or scans a QR from the Mac app to pair. Pairing opens the spaces; no server address, no key. The hosted-cloud versus local-relay choice is still open (see below).

**5. Sharing.** Invite a person by email or link. They sign in normally or create an account, and land in the space. No “Add one with a key” in the normal flow. A self-hosted server invites with a sign-in link until it gains accounts (no key for a person; C7).

**6. Assistants.** Signed in to the cloud account, Add an assistant is one sheet: choose the template, say yes once, and it runs on hosted models billed to the account. Offline or on the free desktop, an assistant is optional: the app installs and starts the bundled runner on that Mac, with the model key in the system keychain under Advanced. The existing terminal/code flow stays at most under Advanced. Today's assistant setup is out of the first day and out of Home.

## What changes, and in what order

### Already done on `release/0.5` (no cloud needed)

- The desktop is free, account-free and key-free: server and first space are made before the window opens, and the app opens Home.
- Home shows only Home, Write a page and Your pages. No sign-in, key, account or assistant entry.
- The browser first space signs the browser in and shows one **Open** button with no key panel and no admin prompt. The key is no longer printed on the ready page; it may be obtained for another device under Advanced with `factkeep server key add`.
- The ready page no longer tells a person to save a key; the desktop needs none. A teammate signing in on another browser of a self-hosted server opens a sign-in link the owner sends (until accounts exist there).
- A self-hosted browser whose session has ended signs in again with a link the owner sends (no key; C7); it is no longer part of the first day. The desktop never shows it: its window signs in with a machine code the person never sees.

### Next change: `try-first-and-sign-in-normally`

**Server and identity (new work, the security-sensitive part):**

- Add accounts to the server store: email identity, verified email, passkey credentials, optional OAuth identities, sessions. Use established libraries and algorithms; no home-grown crypto. The existing roles, scopes, keys and spaces stay the authority for what a person may do.
- Add a guest session: a space with no person account and a short-lived identity, rate-limited and limited in size; claim turns it into an account-owned space without copying or losing history.
- Normal sign-in endpoints and pages: email one-time link/passcode with rate limits and no account enumeration; passkey registration and login (WebAuthn); optional Apple/Google OIDC; sign-out and device list.
- Invites become account-aware: email address or link; landing and accepting after sign-in; a self-hosted server invites with a sign-in link, never a key for a person (C7).
- Keep keys as internal tokens for CLI and agents. Never show or ask a person for one (C7). A self-hosted owner mints a sign-in link under Settings → Advanced, never a key for a person.

**Web and desktop:**

- Guest-first start on the cloud web app: no account form at all until the visitor writes; then a non-blocking “Keep this space” offer. The first screen follows the same Home rules as the desktop (Welcome, Write a page, no folder/key/agent/account).
- Normal sign-in page: “Continue with email” and passkey/Sign in with Apple; no key field. On the desktop, a “Sync with Factkeep” entry in Settings starts the same flow and leaves the local space untouched if the person cancels.
- Signing in attaches spaces; cloud spaces show; local spaces stay local unless the person chooses to sync. Signing out returns to the free local workspace.
- QR pairing for the phone; no key typing.

**Assistants and phone:**

- Move Add an assistant back into Home only once it uses the account/one-press flow and never shows a sign-in code, terminal prompt or model key. Until then it stays under Settings and out of the first day.
- Hosted cloud assistants use the account; the free desktop stays account-free and can add a local runner on that Mac, with the key in the system keychain. Model usage and privacy are stated once, plainly.
- The iPhone app uses the account or a QR pairing; hosted-cloud versus local-relay transport is the owner decision below.

### Service work (the cloud version itself)

- Hosted Factkeep servers and accounts, email delivery for sign-in links, TLS and backups, billing and limits, abuse controls, privacy notices and data export/delete. This is where a paid cloud plan lives; the desktop remains free.
- These are product and operations decisions as much as code. Nothing in this plan should add a non-working login or account button to the app before the service exists.

## Decisions for the owner

| # | Decision | Recommendation |
| --- | --- | --- |
| A1 | What methods does a normal account offer? | Email one-time link and passkeys first; Sign in with Apple/Google next. No passwords in the first release |
| A2 | Price of the cloud account | Free trial through the guest space; paid cloud plan (with a small free tier if wanted). Desktop free forever |
| A3 | Guest life and claim | 30 days of guest life; email prompt only after the first written page; claim keeps everything; expired guests cannot be recovered in the first version |
| A4 | Does self-hosted keep keys? | No for people (C7): a sign-in link the owner sends, or a normal account when accounts arrive; keys stay internal tokens only. First day shows no key either way |
| A5 | Hosted-cloud or local-relay for iPhone | Hosted cloud for “works anywhere”; local relay only as a later convenience. Decide before promising phone parity |
| A6 | Assistant on the free desktop | Optional, one press on this Mac with the bundled runner and keychain-stored model key; or sign in to cloud for hosted models. No pasted code/API key in the normal path |

## Tests and gates for the accounts change

- A new desktop install: no account, sign-in, key, assistant or folder appears; writing works offline; signing out changes nothing locally.
- Web guest: arrive with no account; write; account prompt appears only then; claim with a new account keeps the page and its history; refuse claim and the space still works until it expires.
- Sign-in: email link and passcode; passkey; wrong/expired links refused without saying whether an email has an account; rate limits hold; sign-out ends the session; devices can be listed and ended.
- Invites: open link while signed out, sign in/create account, accept; a stranger without the invite gets nothing; self-hosted key invites still work.
- Keys: no `fk_…` string appears in any normal flow, email or page a person sees; keys remain for the CLI, agents and self-hosted servers.
- Privacy: guest or trial data is not sent to an account until claimed; data export and account delete work.
- The existing trust rules, roles, scopes and checks stay in force; nothing in this plan weakens them.

## Risks

- **Sign-in becomes the new wall.** Keep the guest path real; never put an account form before the first page; use passkeys/one-time links rather than passwords.
- **Abuse of guest spaces.** Rate limits, size limits, expiry and CAPTCHA only at the first suspicious step; no silent content reading.
- **Security of accounts.** Established libraries, no hand-made crypto, independent review before charging money; keep the local desktop's zero-account path as the safest default.
- **Keys in the wrong place.** No keys in normal UI or email; keys are internal; self-hosted docs keep the key path under Advanced.
- **Confusion between free desktop and paid cloud.** One quiet sentence in Settings: “This Mac is yours. Sign in only to sync, share or use hosted assistants.”

## Not in this change

- The account layer, email delivery and hosted cloud itself. This plan records the model and the immediate first-day removals; the changes above are separate, owner-gated work.
- Password login, social login beyond optional OAuth shortcuts, team billing and enterprise SSO.
- Storing local spaces on the cloud without asking; the desktop's local spaces are not uploaded until a person chooses.
