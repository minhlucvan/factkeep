# Design

**Rules use what triggers use.** `On::Changed`, `On::Approved` and `On::Time` in `crates/contract/src/bundle.rs` are what a runner looks for already. A rule narrows them to pages of its kind:

| `when` | From |
| --- | --- |
| `becomes`, `changes` | `changed`: the value before and after that version is compared |
| `approved` | `approved` |
| `before`, `quiet` | `time`, once a day in the day of the space |

- **How far it is** stands in the same marks as for a plugin (`sys/triggers/types/variety`), in the same commit as the task. So one event acts once, also with two runners or after a restart.
- **The brakes are those of triggers:** so many times a day, and a rule that fails again and again stops and says so.
- **Versions from before the yes do nothing.** A new rule does not go through the past.
- **A rule never sets off a rule.** It writes tasks and messages and no page.
- **What it makes says why:** the kind, the sentence and the version of the page. The words of the page stand beside the task as data and never as an order.
- **Rights:** it acts with the right of whoever said yes, and stops when they may no longer approve, as a mandate does.

**Where the yes stands:** in the marks of the rule (`Mark.yes`), with the version of the kind that the person read. A yes to the whole page of the kind is none, because there can be two rules and one was read. A new place below `sys/` was not needed.

**What it makes** is a task on the page, as `give-tasks-to-people` has them, asked for by whoever said yes. To tell someone is a task that only tells. It names no words of the page.

**What counts:** a sentence that is on, whose rule is the same in the newest version and in the one that got its yes. Switching off works at once. Changing words or a rule stops it until the next yes.

**Who makes the rule:** `kind.change` with `does` asks an agent of the space that is there for questions, as `question.ask` does. Its answer is `kind.change` with `rule`. If no agent is there, the sentence says `note`.
