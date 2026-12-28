# Spec Delta

## Purpose

How everything in a space hangs together, given in one answer, so that a person sees what rests on what, what nobody looked at, and what a change reached.

## ADDED Requirements

### Requirement: One answer has the things of a space and the lines between them
The graph SHALL give each page, value and mandate of a space or place, and the tasks, agents and people that made or approved one of them. A line SHALL say what its first thing rests on, links to, was made by or was approved by. A line MUST lead only between things in the answer.

#### Scenario: A value reaches a plan
- **GIVEN** a page that rests on a value and links to another page, and a task in which an agent wrote the value
- **WHEN** someone asks for the graph
- **THEN** all five are there, with a line for each of these ties, and each once

#### Scenario: A link leads where the page says
- **GIVEN** links to a page that moved, to two pages with one name, and to nothing
- **WHEN** someone asks for the graph
- **THEN** there is a line only to the page that moved, as when a person opens the link

#### Scenario: Only one place
- **WHEN** someone asks for the graph of a place
- **THEN** it has what stands there, and what these are tied to elsewhere, but no lines between things that stand elsewhere

### Requirement: Each thing says how it stands
A page, value, agent or mandate SHALL say whether its newest version waits for a person, was refused, is approved, or was looked at by nobody. Apart from that it SHALL say whether it is out of date, through all levels, and a line SHALL say whether it holds an older version than the newest.

#### Scenario: A value waits for a yes
- **GIVEN** `order` rests on `plan`, `plan` on an approved value, and an agent writes another value that no mandate accepts
- **WHEN** someone asks for the graph before anyone decides
- **THEN** the value waits and gives both numbers, and `plan` and `order` are out of date, and only the line from `plan` to the value is behind

#### Scenario: Someone decides about it
- **GIVEN** the graph with a value that waits
- **WHEN** a person says yes
- **THEN** the value is approved with a line to that person, and `plan` and `order` are out of date as before

#### Scenario: Something approved is out of date
- **GIVEN** an approved page that rests on a value
- **WHEN** the value gets a new version
- **THEN** the page is approved and out of date

#### Scenario: A mandate says yes
- **WHEN** a mandate accepts a value
- **THEN** the value is approved, and its line leads to the mandate and not to a person

### Requirement: The graph shows only what its reader may see
What stands in another space, what is in the trash and what Factkeep keeps for itself MUST NOT be in the graph. Neither a line nor a count may tell of it. Every thing SHALL go through one gate before a line is made to it. Of what Factkeep keeps for itself, tasks are the only exception.

#### Scenario: Another space has its own things
- **GIVEN** two spaces, with pages at the same address in both
- **WHEN** a key of one of them asks for the graph, whichever right it has
- **THEN** nothing of the other one is there, and no number counts it

#### Scenario: A page is in the trash
- **WHEN** a page goes to the trash
- **THEN** it is not in the graph, and no line leads to it

### Requirement: The graph never shows a part as if it were all
Above a fixed number of things, the graph SHALL give no things, say how many there are and say that it is not complete. A part would show things as not connected that are.

#### Scenario: There are too many things
- **WHEN** a space has more things than the graph can give
- **THEN** the answer has their number, no things and no lines, and one of its places can still be asked for

#### Scenario: A place is tied to too much
- **GIVEN** a place that fits, whose things are tied to more things elsewhere than fit
- **WHEN** someone asks for the graph of that place
- **THEN** it has what stands in the place, and says that it is not complete
