## ADDED Requirements

### Requirement: An agent suggests pages before it writes

A person SHALL say what they need, where, and which agent shall do it. The agent SHALL answer with the pages that it would write, and SHALL write no page with that task.

#### Scenario: A brief gets its pages

- **WHEN** Ana asks an agent with a few words and a place, and the agent suggests three pages
- **THEN** the brief waits for Ana with these three, and no page exists

#### Scenario: No place yet

- **WHEN** Ana asks without a place
- **THEN** the brief gets a free address at the top from its first words, where nothing stands or stood, nor below it, and the answer names it

#### Scenario: The agent is off

- **GIVEN** an agent that the server has not heard of for two days
- **WHEN** Ana asks it
- **THEN** the answer says so and since when, and the brief waits for the agent

#### Scenario: The agent writes already

- **WHEN** the agent hands in a page with the task that only suggests
- **THEN** it is refused, and says to suggest the pages

#### Scenario: A page outside the place

- **WHEN** the agent suggests a page outside the place, one where something stands, or the same one twice
- **THEN** it is refused with the page

#### Scenario: The words change

- **WHEN** Ana says the brief in other words
- **THEN** the agent is asked again, and the pages from before are gone from it

#### Scenario: The person comes back later

- **GIVEN** a brief whose pages were suggested while Ana was away, one that is dropped, and one of Tom
- **WHEN** Ana asks for their briefs, or looks at Today
- **THEN** the first is there, and neither of the others

### Requirement: The person chooses what is written

Only the person who asked SHALL let the agent write, with the list as they want it. All SHALL come as drafts at the place or below it, under one task that names them.

#### Scenario: The person changes the list

- **GIVEN** three suggested pages
- **WHEN** Ana takes one away, renames one, adds one and lets the agent write
- **THEN** one task names the three pages that Ana chose, and Ana has a task to read them that comes after it

#### Scenario: The drafts come

- **WHEN** the agent has written the pages
- **THEN** each one waits for a yes with its place, and none stands there before

#### Scenario: The agent writes elsewhere

- **WHEN** the agent hands in a page that is not below the place
- **THEN** it is refused, and nothing is stored

#### Scenario: Someone else lets it write

- **WHEN** another person or an agent sends the list
- **THEN** it is refused

#### Scenario: A brief is dropped

- **GIVEN** a brief whose pages are being written
- **WHEN** Ana drops it
- **THEN** both tasks are dropped, and drafts that exist go nowhere

#### Scenario: A closed place

- **WHEN** a person asks for pages at a place that is closed to them, or reads the brief of someone at such a place
- **THEN** the answer is the same as for a place that does not exist

#### Scenario: Any agent does it

- **WHEN** an agent does all its parts over MCP, and another one over the command line
- **THEN** both briefs end with the same drafts
