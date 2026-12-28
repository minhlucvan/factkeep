# Spec Delta

## Purpose

How the steps of a kind of work are read from the page where people wrote it, who approves them, and when they are older than its text.

## ADDED Requirements

### Requirement: Steps are read from the words of a page
Steps SHALL be read from a page by a fixed rule, and each step MUST name the whole sentence that it was read from. The same page, linked pages and members MUST give the same steps. What the rule did not understand SHALL be said and MUST NOT be filled in.

#### Scenario: A page with roles and a numbered list
- **GIVEN** a page with "Tester: checker", "Owner: Ana", and the numbered sentences "The tester tries it on a phone, and goes through What we check.", where the last three words are a link, and "The owner reads all of it and signs it."
- **WHEN** a person reads the steps
- **THEN** the first is for `agents/checker` and uses "What we check", the second is a yes by `people/ana`, and each has its whole sentence

#### Scenario: A sentence says where the result goes
- **WHEN** a sentence says "puts it into" with a link to News, and links to another page before that
- **THEN** News is the place of the result, and the other one is the page to use

#### Scenario: The roles stand on another page
- **GIVEN** a page with steps that links to "Who does what", where "Tester: checker" stands
- **WHEN** the steps are read
- **THEN** the step of the tester is for `agents/checker`, and the steps say that they were read from both pages

#### Scenario: A page without a numbered list
- **GIVEN** a page with three sentences, of which two name a member
- **WHEN** the steps are read
- **THEN** there are two steps, in the order of the text

#### Scenario: Nobody can know who is meant
- **WHEN** a sentence names nobody, a name that two members have, or someone who has left
- **THEN** the step is for nobody, and the answer says why

#### Scenario: A step for one that only sees
- **GIVEN** a sentence that names an agent which may only read
- **WHEN** the steps are read, and a person says yes to them
- **THEN** the reading says which step that agent cannot do, and the yes is refused with what to change

#### Scenario: A person with two names
- **GIVEN** the person Ana Berg
- **WHEN** a sentence or a role names "Ana Berg", or "Ana" and nobody else has that name
- **THEN** the step is for that person, and with a second Ana the first name alone is for nobody, and the answer names both

#### Scenario: An agent should sign
- **WHEN** the sentence says that an agent approves something
- **THEN** it is an ordinary step and no yes, and the answer says that only a person gives one

#### Scenario: Nobody signs
- **WHEN** no sentence of a page is a yes by a person, or its word for that is of a language that the rule does not know
- **THEN** the reading and the question for the yes both say that nobody signs, and that results go to their place without a yes

#### Scenario: There is no step, or there are too many
- **WHEN** a page has no words outside code and live parts, or its lists have 21 items
- **THEN** nothing is written, and the refusal says what to change in the text

#### Scenario: What a person reads has no address
- **WHEN** steps are read, and an agent should sign, a name is that of two members, a role is for nobody, or a result would go to a place by which agents work
- **THEN** each of these sentences names agents, people and pages as people call them, without an address and without a sign of code

#### Scenario: Random pages
- **WHEN** steps are read from random Markdown with lists in lists, links, code and names
- **THEN** no reading stops the program, each sentence is one of the page, and nothing from code is a step

### Requirement: Reading changes no work
Reading steps SHALL need the right to write, and SHALL make a proposal at most. A try MUST write nothing. Only a decision by a person with the right to approve SHALL make steps count, and it MUST be about the exact version that was shown.

#### Scenario: Someone tries it
- **WHEN** a person reads the steps as a try
- **THEN** they get the steps and what was not understood, and neither the store nor Today has anything new

#### Scenario: Steps wait for a yes
- **WHEN** an agent reads the steps of a page
- **THEN** they stand there as a proposal, Today asks each person who may approve, and no work can follow them yet

#### Scenario: A person says yes
- **WHEN** a person who may approve says yes to the version they saw
- **THEN** new work follows these steps, and the page itself has no new version and no new yes

#### Scenario: Other steps were read meanwhile
- **GIVEN** a person who looks at version 1 of the steps
- **WHEN** someone reads version 2, and the person says yes to version 1
- **THEN** version 1 counts, and version 2 still waits

#### Scenario: Someone who may not approve
- **WHEN** an agent of any role, or a person who may only write, says yes
- **THEN** it is refused, also by a push, by a commit of the store and with the command line, and no steps count

#### Scenario: Someone writes steps by hand
- **WHEN** anyone writes below `sys/steps` with a push or a commit of the store
- **THEN** it is refused, and says to read them from the page

#### Scenario: Nothing new was read
- **WHEN** steps are read twice from the same words
- **THEN** there is one version, and the second answer says that nothing changed

#### Scenario: A yes to the page
- **GIVEN** a page whose steps wait
- **WHEN** a person approves the page
- **THEN** the steps still wait

#### Scenario: Someone uses the key of another space
- **WHEN** someone with a key of another space asks for the steps, the work or its page, or tries to change one of them
- **THEN** nothing is found, nothing is changed, and the lists have nothing of it

### Requirement: A changed text says that the steps are older
If the words of the page, or of a page that its steps were read from or use, are not those of the last decision, the page SHALL say that its steps are older. New work MUST follow the approved steps until a person approves others.

#### Scenario: The text changes
- **GIVEN** a page with approved steps
- **WHEN** someone changes a sentence, and then a person starts work
- **THEN** the page says that the steps are older, and the work has the approved steps

#### Scenario: The list of checks changes
- **GIVEN** approved steps, one of which uses "What we check"
- **WHEN** a line is added to that page
- **THEN** the page with the steps says that they are older

#### Scenario: Only a property changes
- **WHEN** a property, a sign or the place of the page changes
- **THEN** the steps are not older, and work can start as before

#### Scenario: A person says no
- **GIVEN** approved steps, a changed text, and steps read from it
- **WHEN** a person says no to them
- **THEN** the approved steps still count, and the page is quiet until its words change again

#### Scenario: A no without words
- **GIVEN** steps that wait
- **WHEN** a person who may approve says no to them and gives no reason
- **THEN** they no longer wait, and a result of an agent still needs the reason

#### Scenario: The text changes before the yes
- **GIVEN** steps that wait
- **WHEN** the text changes, and a person says yes to the steps as they were shown
- **THEN** they count, and the page says that they are older than the text
