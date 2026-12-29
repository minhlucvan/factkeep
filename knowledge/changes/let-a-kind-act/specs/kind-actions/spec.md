# Spec Delta

## ADDED Requirements

### Requirement: A sentence is a note until it has a rule
A person SHALL be able to write what a kind does in their own words. Without a rule nothing MUST happen, and every answer SHALL say that it is a note.

#### Scenario: No agent is there
- **WHEN** a person writes a sentence in a space without an agent
- **THEN** it stands there as a note, and nothing happens when its case comes

### Requirement: A rule counts only after a yes
A rule MUST do nothing until a person who may approve said yes to exactly this rule. A change of it SHALL stop it until the next yes.

#### Scenario: A rule that nobody approved
- **WHEN** an agent writes a rule, switches a sentence on, or changes a rule that a person approved
- **THEN** nothing happens until a person says yes

#### Scenario: A rule in plain words
- **WHEN** an agent writes the rule: Stock under 100, make the task "Order again"
- **THEN** people read "When Stock falls below 100 g: make the task “Order again”, open to everybody." before their yes

#### Scenario: A rule that cannot be
- **WHEN** a rule names nothing that the kind has, a value that cannot be compared, or somebody who is no person and no agent
- **THEN** it is refused with what is wrong

#### Scenario: What a rule names changes
- **GIVEN** an approved rule that names Stock
- **WHEN** somebody gives Stock another word in the pages or another type, changes or takes off one of its choices, or takes it off
- **THEN** the rule does nothing until the next yes. Another name for people, and one more choice, stop nothing

#### Scenario: The rule changed while a person read it
- **WHEN** a person says yes to a version that is not the newest
- **THEN** it is refused, and they see the new rule

### Requirement: A rule acts once
For each case a rule SHALL act once, also with two runners and after a restart. It MUST NOT act for what happened before its yes.

#### Scenario: The stock falls
- **GIVEN** an approved rule: when Stock falls below 100, make a task
- **WHEN** Stock goes from 120 to 90, to 80, to 150 and to 95
- **THEN** there are two tasks, each on that page and with the sentence as its reason

#### Scenario: A day comes
- **GIVEN** a rule for a week before the next visit
- **WHEN** that day comes, and the runner looks three times
- **THEN** the person in Contact is told once

### Requirement: A rule has no more right than its person
A rule SHALL stop when whoever approved it may no longer approve, and MUST NOT change a page.

#### Scenario: The person left
- **WHEN** they lose the right to approve
- **THEN** the rule does nothing more, and the kind says why
