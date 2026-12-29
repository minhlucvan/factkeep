# A kind does something, in the words of a person

## Why

"When Stock falls below 100 g, make a task: order again." The owner wants to say this on the page of a kind, with a switch, and not in a form. A program alone cannot understand free words, and an agent may misread them. The lead decided on 29 December 2026: an agent makes a rule of the sentence, the rule is shown in plain words, and it counts only after a yes.

## What Changes

- **A sentence stands on the kind with a switch.** Without a rule it is a note, and the screen says so.
- **An agent that is asked makes a rule of it:** what it waits for, and what it does. The rule is shown in plain words beside the sentence.
- **It counts after the yes of a person,** and only as long as it is exactly what they read.
- **It makes a task or tells someone.** Nothing else, and it changes no page.

## Capabilities

### New Capabilities

- `kind-actions`: sentences, rules, the yes, and what a rule does

### Modified Capabilities

None. Triggers of plugins stay as they are.

## Impact

- **Owner of the change:** `crates/core` decides which rules fire, `crates/team` asks and writes, beside the triggers of plugins.
- One new action, `kind.approve_rule`. The rest is `kind.change`.
