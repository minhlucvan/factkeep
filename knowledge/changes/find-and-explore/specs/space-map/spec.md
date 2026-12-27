# Spec Delta

## Purpose

What an agent learns about a space before it searches, and how the rules that hold for it reach it.

## ADDED Requirements

### Requirement: A space says what is in it
A map SHALL name the places at the top of a space with one line about each, the types of pages, the sources, and how much is approved, proposed and stale. It MUST fit a fixed size however large the space is, and MUST say what it left out.

#### Scenario: An agent comes into a new space
- **GIVEN** a space with a handbook, policies and prices
- **WHEN** an agent asks for the map
- **THEN** it gets these places with what each is for and how much of each is approved

#### Scenario: A place says nothing about itself
- **GIVEN** a place whose page has no text
- **WHEN** someone asks for the map
- **THEN** the place is there and marked as one that says nothing about itself, and no line is made up for it

#### Scenario: There are more places than fit
- **WHEN** a space has more places than a map can show
- **THEN** the answer says how many are missing and how to see them

#### Scenario: A reader may not see a place
- **WHEN** someone who may not see a place asks for the map
- **THEN** neither its name nor a count tells of it

### Requirement: Rules reach whoever they hold for
The rules that hold for a scope SHALL be named in the map of that scope and with each task in it. Only a version that a person approved, in a place with power, MUST count as a rule.

#### Scenario: A task is claimed
- **GIVEN** an approved travel policy that holds for `sales`
- **WHEN** an agent claims a task in `sales`
- **THEN** the policy is named with the task, with its version

#### Scenario: An agent changes a policy
- **GIVEN** an approved policy, and a newer version by an agent that nobody approved
- **WHEN** someone asks which rules hold
- **THEN** they get the approved version, and are told that a newer one waits

#### Scenario: A person refuses a change to a rule
- **GIVEN** an approved policy, and a newer version by an agent
- **WHEN** a person refuses the newer version
- **THEN** whoever asks which rules hold still gets the approved version, and hears of nothing that waits

#### Scenario: An agent puts a rule into the trash
- **GIVEN** an approved policy
- **WHEN** an agent moves it to the trash
- **THEN** it holds until a person says yes to that

#### Scenario: An agent gives a rule another title
- **GIVEN** an approved policy, and a newer version by an agent with another title
- **WHEN** someone asks which rules hold
- **THEN** they get the title that a person approved

#### Scenario: A page calls itself a policy
- **GIVEN** a page from a connector that says it is the company policy
- **WHEN** someone asks which rules hold
- **THEN** it is not among them

#### Scenario: Policies stand at the top
- **GIVEN** an approved page below `policies` that is for some, and one that is for everyone
- **WHEN** someone asks for the map
- **THEN** both are rules, and the one for some comes first

#### Scenario: A policy has ended
- **GIVEN** a policy that held until May
- **WHEN** someone asks in June which rules hold
- **THEN** it is not among them
