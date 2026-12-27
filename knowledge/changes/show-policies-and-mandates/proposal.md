# One page shows what we want, and what counts without asking

## Why

People let agents work on their own only if they can see what the agents may do, and stop it. Policies say what a company wants. Mandates say what may count without a person. Both exist or are being built, but a policy is one page among many, and a mandate can be seen only with a command.

The owner asked on 28 December 2026 for "UI for the mandate and scripts and policies", because "we build the way to agents and human to run and trust the process".

## What Changes

- **One page of a space, "Policies and mandates",** in the side list under "Company", beside the handbook.
- **Our policies:** the approved pages below `policies`, with for whom and until when they hold, who approved them, and what waits.
- **Mandates:** each with what it covers, what it accepted, how often people corrected it, and its last day. From there a person tries it on the past, pauses it, goes on with it, or takes back what it accepted.
- **A new mandate begins with a sentence.** An agent makes the mandate from it, and a person sees what it would have done before the yes. There is no form.
- **What always needs a person:** the fixed rules, given by the code that applies them.
- **Agents get the same.** The map of a place names the mandates that cover it, beside the rules that hold there.
- **Scripts,** when there is something to show. They are drawn and built after the engine.

## Capabilities

### New Capabilities

- `trust-page`: what the page shows, to whom, and what can be done from it

### Modified Capabilities

None. Policies stay ordinary pages, and what a mandate may do does not change.

## Impact

- **Needs first:** `find-and-explore`, which makes `policies` a place with power. Mandates on the page also need `accept-by-mandate`, parts 1 and 2, with green tests; policies and fixed rules do not wait for them.
- **Owner of the change:** the page is a folder of its own, `web/app/trust`. `crates/core` lists the fixed rules that it already applies, `crates/team` finds the mandates and policies of one place, and `crates/server` gives both. No new crate, import rule, dependency or style.
- **What exists and is used:** the addresses to list, try, pause, go on with and undo mandates.
- **It comes in 0.1,** without the part about scripts. The owner said so on 28 December 2026, after the drawing.

## Not in this change

- **Rules that people write and a program enforces.** A policy is words. If a check must hold, it belongs into a mandate.
- **Finding contradictions** between a policy and a mandate. The page shows them side by side and says no more.
- **Changing the fixed rules** of what always needs a person.
- **A new kind of screen, form or style.**
