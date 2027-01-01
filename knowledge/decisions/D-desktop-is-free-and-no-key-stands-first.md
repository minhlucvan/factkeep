---
id: D-desktop-is-free-and-no-key-stands-first
type: decision
date: 2027-01-01
status: proposed
title: The desktop is free and account-free; cloud accounts replace keys
---

# The desktop is free and account-free; cloud accounts replace keys

## Decision

The owner set this direction on 1 January 2027: “sign and key become a real wall… a normal login or no login at all to let user try first then decide to login or create account on cloud version, the desktop should be free.”

- **The desktop app is free and needs no account, sign-in or key.** It opens a local space on the Mac. Writing, pages, history and local features work with no account and no network. Nothing in the desktop first day asks for a key, a sign-in code, a model key or a terminal.
- **Try before signing in.** The free desktop is the try-first path. On the web and cloud a visitor gets a guest space with no account, and is asked to keep it with a normal account only when they choose sync, sharing, the phone app or hosted agents.
- **Accounts belong to the cloud version.** A person signs in normally: email with a one-time link or passcode and a passkey, and optionally Sign in with Apple or Google. An account owns cloud spaces, sync across devices, invitations and hosted agents. The cloud may be paid; the desktop stays free.
- **No long key for people.** The `fk_…` key is no longer shown in the first day or in normal account flows. It becomes an internal token for self-hosted servers, the command line and agents, and lives under Advanced and recovery. Another device pairs by a normal sign-in or a QR, not a pasted key. Since 2 January 2027 (C7) a person never sees, types or copies a key to get in: invitations and other sign-ins are sign-in links; the only key anyone types is the model provider’s key (DeepSeek) for built-in AI, with a link to where to get one.
- **Assistants use the account or a one-press local setup.** No pasted sign-in code, terminal and model key on the default path. Hosted models come with the cloud account; a local runner is set up by the app; a model key is optional and under Advanced. Until that is built, assistant setup stays out of the first day.
- **Self-hosted servers stay supported.** `factkeep server new` remains for technical users; its first day shows no key either. Another browser signs in with a sign-in link the owner sends (C7/C8); there is no account screen until accounts and cloud exist. `factkeep server key add` remains for machines, agents and the technical owner.
- **The first-day rules.** No sign-in, key, account prompt, assistant entry or terminal. The key panel and the Add an assistant entry are gone from the first day. The free desktop opens Home with Write a page.

## Why

- A key is a credential, not a feature. Asking a new person to keep a secret, type a code or paste a terminal command before their first page makes a developer tool out of a notes app.
- A free, account-free desktop lowers the barrier. The cloud account is where sync, the phone, collaboration, hosted AI and payment naturally live.
- Normal accounts are recoverable. A lost key means a lost login, a support call, or a workflow only a self-hoster can repair.
- Keys and codes remain where they are useful — the command line, agents, self-hosted servers — without becoming the face of the product.

## What would reverse it

- The cloud cannot be run safely or affordably, or a security or legal constraint requires local accounts on the desktop.
- The desktop needs ongoing revenue to be sustained, so a paid desktop or a required account becomes necessary.
- Guest spaces on the web cannot be limited against abuse.

## Amendments, 2 January 2027 — C1, C7 and C8

The owner read the 0.5 onboarding walk and left comments C1–C8 ([the comment log](../../docs/plans/onboarding-ux-comments.md), [the approved plan](../../docs/plans/onboarding-fix-plan.md)).

- **C1 — the first screen is Home, with no form.** The one-time link that `factkeep server new` prints signs the browser in as “You” in “My space” and lands on Home. The Make your space form and the “… is ready” page go. Home stays as it is (Welcome, Write a page, Start here, Company starters, Get started). Both names can be changed in Settings later.
- **C7 — no keys for people.** No sign-in screen asks for a key. Invitations and other sign-ins are sign-in links (`/sign-in#<secret>`, sent privately by the space’s owner); a key that an agent or a computer uses stays a machine key. The only key anyone types is the model provider’s key (DeepSeek) for built-in AI, in the one-click setup, with a link to where to get one. Keys stay internal tokens for machines, agents and the technical owner (`factkeep server key add`, `factkeep login`).
- **C8 — no cloud yet, no account screen in this fix.** There is no cloud version and the desktop needs no login. The email one-time link/passcode and passkey wait for accounts and cloud (`docs/plans/accounts-and-cloud.md`, `try-first-and-sign-in-normally`). A browser that is not signed in gets a fieldless page: “You are not signed in on this browser. Factkeep has no accounts yet. Open the sign-in link … sent you, or ask … for a link.”
- **Later the desktop has an optional login, and a login screen still exists (addendum 2).** The owner: “tuỳ user có login không, nhưng vẫn có màn login”. The local desktop stays free and account-free; those who choose to log in will use a normal account (email link/passcode, passkey), never a key; the first screen stays Home. Not built in this fix.
- **Temporary, until accounts:** a self-hosted owner sends sign-in links; a person never types a key. `factkeep login` on the terminal stays a technical command; the open point is whether it should show a sign-in link/code rather than a key.

These amendments do not reverse the decision above; they make its “no key for people” and “free desktop” concrete for 0.5.
