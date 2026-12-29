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

#### Scenario: Two rules wait
- **GIVEN** two sentences whose rules both wait
- **WHEN** a person says yes to one of them
- **THEN** only that one counts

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
- **THEN** the person in Contact is told once. If nobody stands there, whoever said yes is told

#### Scenario: A day is near already
- **GIVEN** the same rule
- **WHEN** somebody writes a next visit that is in three days
- **THEN** the person is told at once, and not again when something else on the page changes

#### Scenario: Nobody wrote for a while
- **GIVEN** a rule for pages in which nobody wrote for 30 days
- **WHEN** 30 days are over
- **THEN** it acts once, and again only after somebody wrote and 30 more days

#### Scenario: A person approves a page
- **GIVEN** a rule for approved pages
- **WHEN** a person approves a page of the kind
- **THEN** it acts once, and not for pages that were approved before

#### Scenario: It is switched off for a while
- **WHEN** a sentence is switched off, its case comes, and it is switched on again
- **THEN** nothing happens for what came meanwhile

#### Scenario: A kind with Factkeep
- **GIVEN** a sentence that somebody added to Project
- **WHEN** its case comes
- **THEN** it acts as for any other kind

### Requirement: A rule comes to an end
A rule MUST NOT act on what the work on its own tasks changes. It SHALL stop after five of its tasks in a row were dropped, after 100 tasks on one day, and where tasks led to each other ten deep, and SHALL tell whoever said yes, once.

#### Scenario: A value goes back and forth
- **WHEN** a person writes a value ten times back and forth, and the work on one of the tasks does the same
- **THEN** there are ten tasks for what the person wrote, and none for the work

#### Scenario: Two rules feed each other
- **GIVEN** two rules, each of which waits for what the work on the task of the other one writes
- **WHEN** somebody does the task of the first one
- **THEN** no other rule is set off by that work, nor by any task below it. What a person writes afterwards counts again

#### Scenario: Words that nobody approved
- **GIVEN** a rule with a yes, and somebody who then gives the kind a name that holds an order for agents
- **WHEN** the rule makes a task
- **THEN** the words of the rule stand first, and the name of the kind and its sentence stand below them in one quoted line

#### Scenario: The agent was stopped
- **GIVEN** a rule that makes tasks for an agent with a harness
- **WHEN** a person stopped that agent, and the rule makes a task for it
- **THEN** the task waits, and the agent is still stopped until a person lets it go on

#### Scenario: A rule that goes wrong
- **WHEN** five of its tasks in a row were dropped
- **THEN** it makes no more, whoever said yes hears why, and a new yes begins anew

### Requirement: A rule has no more right than its person
A rule SHALL stop when whoever approved it may no longer approve, and MUST NOT change a page.

#### Scenario: The person left
- **WHEN** they lose the right to approve
- **THEN** the rule does nothing more, and the kind says why

#### Scenario: A closed page
- **WHEN** the case comes on a page that whoever said yes may not read
- **THEN** nothing happens. If only the person whom it names may not read it, whoever said yes is told instead

### Requirement: A yes belongs to the kind and not to its address
A yes to a rule SHALL go along when a person gives its kind another address. A new kind at the address that was left MUST NOT have it. If a move left a yes behind, the rule SHALL go on with what happens from then on, and MUST NOT act on the time in which it was silent. A move MUST NOT make a yes more than it was: person, date and approved version stay.

#### Scenario: A kind gets another address
- **GIVEN** an approved rule for a stock below 100
- **WHEN** a person gives the kind another address, and a stock falls to 90
- **THEN** the rule makes its task, once

#### Scenario: A new kind stands at the old address
- **WHEN** somebody makes a kind with the same sentence and the same rule at the address that was left
- **THEN** that rule does nothing until a person says yes to it, and that yes changes nothing for the kind that went away

#### Scenario: A move by a version that took no yes along
- **GIVEN** a kind that was moved with 0.2, and a stock that has fallen since
- **WHEN** the newer version starts, and later another stock falls
- **THEN** it makes a task for the second one and none for the first

#### Scenario: A version that waits is moved
- **GIVEN** a rule that was approved and then changed, and nobody approved the change
- **WHEN** a person moves the kind
- **THEN** the changed rule still waits, and the yes names the same person, date and version as before

#### Scenario: An agent moves a kind
- **WHEN** an agent gives a kind another address
- **THEN** it is refused, and nothing moves

#### Scenario: A kind goes where no kind can be
- **WHEN** a person moves a kind with an approved rule to `notes/variety`
- **THEN** the rule does nothing, the page says that its rules rest and why, and they go on when it comes back
