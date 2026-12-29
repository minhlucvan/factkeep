# Spec Delta

## ADDED Requirements

### Requirement: A kind can have values that are worked out
A property SHALL be able to have a formula of other properties of the same page, or a count, sum, average, smallest or largest of a property of pages that lead to it. Nobody MUST be able to write such a value by hand.

#### Scenario: A formula
- **GIVEN** Good is Stock times Germination, divided by 100
- **WHEN** Stock is 200 and Germination is 90
- **THEN** Good is 180 in the page, in each table, in a view and for an agent that asks

#### Scenario: Over a relation
- **GIVEN** three batches that lead to one Variety
- **WHEN** a fourth is added
- **THEN** their sum on the Variety is the new one at the next look, and the page of the Variety has no new version

#### Scenario: Written by hand
- **WHEN** a person or an agent writes a value for Good
- **THEN** it is refused, and the answer says what it is worked out from

#### Scenario: Something is missing
- **WHEN** Germination is empty
- **THEN** Good is empty and says that Germination is missing, and it is never zero

### Requirement: A formula always ends and never goes in a circle
A formula MUST have only the signs and words that the guide names. A circle SHALL be refused when it is written.

#### Scenario: A circle
- **WHEN** Good would use Left, and Left uses Good
- **THEN** it is refused, and the answer names both

#### Scenario: Divided by zero
- **WHEN** a formula divides by zero
- **THEN** the value is empty and says why

### Requirement: Rules can wait for a worked-out value
A rule of a kind and a mandate SHALL be able to use a worked-out value, with the rights of whoever approved the rule or gave the mandate.

#### Scenario: Below a limit
- **GIVEN** an approved rule: when Good falls below 100 g, make a task
- **WHEN** a new Germination takes Good from 120 to 90
- **THEN** the task is made once, and says which change caused it
