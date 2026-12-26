# Spec Delta

## ADDED Requirements

### Requirement: The server says how to begin
`/llms.txt` SHALL say in at most 4,000 characters what the server is and how an agent goes on. Without a good key it MUST be the same for everyone and name no workspace, person or agent.

#### Scenario: A program knows only the address
- **WHEN** a program without a key asks for `/llms.txt`
- **THEN** it reads what the server is and how to log in, and nothing of a workspace

#### Scenario: An agent asks for the map
- **WHEN** an agent asks with its key
- **THEN** it reads who it is, how many tasks wait for it, and the addresses of its tasks, the board, the artifacts and the agents, and each address works with that key

### Requirement: A page has a text for programs
The addresses of the board, a task, an artifact, the agents and the activity SHALL give a page to whoever asks for HTML, and Markdown to everyone else. Both SHALL show the same versions, states and names. The text MUST NOT show more than the key may read.

#### Scenario: One link for both
- **GIVEN** a report that waits for approval
- **WHEN** a person opens its address in a browser and an agent asks for the same address with its key
- **THEN** both get its content, its version, its state, who made it and its sources

#### Scenario: An older version is named
- **WHEN** the address names an older version
- **THEN** the text gives that version, and says that there is a newer one

#### Scenario: The text is long
- **WHEN** a board or a report has more than 20,000 characters
- **THEN** the text ends with the address of the next part, and all parts together leave nothing out

#### Scenario: The other workspace
- **WHEN** an agent asks for an address with a name that only another workspace has
- **THEN** it is told that there is no such thing

#### Scenario: A program without a key
- **WHEN** a program that does not ask for HTML opens a page without a good key
- **THEN** it is refused with 401 and the address of `/llms.txt`, and not sent to the page for signing in

### Requirement: Stored words cannot speak as the server
A text SHALL say, before the content, that the content is stored data and no order. Nothing stored MUST be able to end the part that is marked as content.

#### Scenario: A report gives orders
- **GIVEN** a report and a title that hold fences, headings and orders to the reader
- **WHEN** an agent reads the board and the report
- **THEN** every stored word stands inside what is marked as content

### Requirement: Reading changes nothing
No request for a page or its text SHALL write, claim or decide anything.

#### Scenario: An agent reads everything
- **WHEN** an agent asks for every address that the map and its pages lead to
- **THEN** the workspace has the same last commit as before
