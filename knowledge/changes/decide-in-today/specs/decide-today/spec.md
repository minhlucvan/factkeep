## ADDED Requirements

### Requirement: What waits shows what a yes changes

For each thing that waits, a person who may approve SHALL get what a yes changes, compared with the version that counts now, why it was made, and which pages rest on it.

#### Scenario: A changed page waits

- **GIVEN** an approved page in which an agent changed a value and a sentence, and that another page rests on
- **WHEN** the person looks at it in Today
- **THEN** they get both with what stood before and what would stand there, the words of the agent, and the other page

#### Scenario: A new page waits

- **GIVEN** a draft that a task gave
- **WHEN** the person looks at it
- **THEN** it says that nothing stood there before

#### Scenario: Something closed rests on it

- **GIVEN** a page that rests on it and that is closed to this person
- **WHEN** the person looks at it
- **THEN** that page is neither named nor counted

#### Scenario: Someone who may not approve

- **WHEN** a person who may not approve asks for it
- **THEN** it is refused

### Requirement: A decision can be taken back

Whoever said yes or no SHALL take back the newest decision while nothing has followed from it. What was said SHALL stay in the history.

#### Scenario: A yes is taken back

- **GIVEN** a page with a yes to version 7 and one to version 9
- **WHEN** the person takes back the last one
- **THEN** version 9 waits again and version 7 is the approved one

#### Scenario: A no is taken back

- **GIVEN** a no that opened a task again, and that nobody has claimed since
- **WHEN** the person takes it back
- **THEN** the page waits again and the task is done again

#### Scenario: A page that came with its yes

- **GIVEN** a page that a yes to a draft made
- **WHEN** the person takes back the decision about the page itself
- **THEN** it is refused, and names the draft whose decision they can take back

#### Scenario: Yes again

- **GIVEN** a yes that put a draft in its place and that was taken back
- **WHEN** the person says yes to the draft again
- **THEN** the same page comes out of the trash, approved

#### Scenario: Something has followed

- **GIVEN** a no whose task an agent has claimed again
- **WHEN** the person takes it back
- **THEN** it is refused with that agent, and nothing changed

#### Scenario: Someone else takes it back

- **WHEN** another person or an agent takes back the decision
- **THEN** it is refused

#### Scenario: A placed draft is taken back

- **GIVEN** a yes that put a draft in its place, and nobody changed the page since
- **WHEN** the person takes it back
- **THEN** the page is in the trash and the draft waits again

#### Scenario: The view of an earlier day

- **GIVEN** a yes that was taken back a day later
- **WHEN** someone looks as of the first day
- **THEN** the yes counts there

### Requirement: One rule says what waits for a yes

Every count of what waits for a yes SHALL follow the rule of Today.

#### Scenario: Two proposed pages that nobody approved

- **GIVEN** two pages that agents proposed, that nobody ever approved and that no task needs a yes for
- **WHEN** the inbox and Today are read
- **THEN** both count that nothing waits for a yes, and the inbox still lists the two as proposals
