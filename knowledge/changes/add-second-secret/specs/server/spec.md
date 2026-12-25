## ADDED Requirements

### Requirement: A cookie alone opens nothing
A request with a cookie SHALL also need the second secret that the server gave once, at the sign-in. No answer to a request with only the cookie MUST contain that secret or a ticket.

#### Scenario: Another program gets the cookie
- **WHEN** a program on another port of the same computer sends the cookie, for the page, for facts and for a file
- **THEN** it gets no fact, no file, no secret and no ticket

#### Scenario: A person uses the page
- **WHEN** a person signs in, reads a document in its frame, opens a file and approves a version
- **THEN** all of it works, without a second sign-in in the same tab

#### Scenario: A ticket is used twice
- **WHEN** the address of a frame or a file is opened a second time, or after its time
- **THEN** it is refused, and the page can ask for a new one
