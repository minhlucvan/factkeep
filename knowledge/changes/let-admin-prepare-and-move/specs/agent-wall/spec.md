# Spec Delta

## ADDED Requirements

### Requirement: The admin prepares and moves, and approves nothing
The list of calls that a harness can name SHALL hold one that keeps a file, one that tries a mandate and one that moves a place. An address with a changing end MUST go on only if that end is the SHA-256 of a file, as 64 lower case hex digits and nothing more.

#### Scenario: The admin prepares an agent behind its wall
- **GIVEN** `agents/admin` with a bundle that names `file.keep` and `task.hand_in`
- **WHEN** it keeps the files of a handbook and hands in the agent
- **THEN** the agent waits for a yes, and nothing of it runs before

#### Scenario: A task holds the admin in its place
- **GIVEN** `agents/admin` with all three, and a task that may write only in one place
- **WHEN** it hands in an agent or moves a page outside of that place
- **THEN** the space refuses and names the place of the task, and a file or a try alone changes nothing

#### Scenario: The admin moves a page behind its wall
- **GIVEN** `agents/admin` with a bundle that names `place.move`, one page that nobody approved and one that a person approved
- **WHEN** it moves both
- **THEN** the first one stands at its new address with its history, and the second one stays where it was

#### Scenario: An address that only looks like that of a file
- **GIVEN** a bundle that names `file.keep`
- **WHEN** its harness sends bytes to an address with another end, such as a shorter one, one with capital letters or one with a further `/`
- **THEN** the proxy refuses, and nothing reaches the space

#### Scenario: Another agent asks for the same three
- **GIVEN** another agent that runs with a bundle that names all three
- **WHEN** it makes each of them
- **THEN** the proxy refuses each, and nothing reaches the space

#### Scenario: A move is no way around a yes
- **GIVEN** an agent that may write, an approved page, and a mandate that works in another place
- **WHEN** it tries to move the page, alone or with the folder that holds it
- **THEN** the space refuses, and the page stays approved where it was

#### Scenario: A mandate is only tried
- **GIVEN** `agents/admin` behind its wall with `mandate.try`, and changes of the last days
- **WHEN** it tries a mandate
- **THEN** it reads what the mandate would have done, and the space holds the same versions as before

#### Scenario: A move changes who may write or decide
- **GIVEN** a page that nobody approved, and a place with other mandates over it than where the page is
- **WHEN** the admin moves the page into that place, or out of it
- **THEN** the space refuses, names the mandates, and nothing moved. A person can still move it, and is told which mandates work there
