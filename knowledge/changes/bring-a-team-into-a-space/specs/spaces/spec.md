# Spec Delta

## ADDED Requirements

### Requirement: A space begins in the browser
One command SHALL make a server and print a link with which one person opens the first space. The link MUST work once and for at most 10 minutes. The space SHALL be named “My space”, with its person “You”, and hold a handbook to fill in and the agent admin. The link SHALL sign the browser in and land on Home; the page behind it MUST NOT ask for a name, a space or a key, and MUST NOT show a key. The desktop app SHALL pass the computer's name when it makes the first space.

#### Scenario: Someone begins
- **GIVEN** a new folder for a server
- **WHEN** a person opens the printed link
- **THEN** they are signed in as “You” in “My space” with the right that looks after it, and land on Home, with no form, key or ready page

#### Scenario: The link is used again
- **WHEN** the link is opened a second time, or after 10 minutes
- **THEN** no space and no key is made, and the page says how to get a new link

### Requirement: A space is a wall
A person or an agent SHALL reach only the spaces they have a login for, with the right they have in that one. A refusal MUST NOT tell whether a space exists.

#### Scenario: One browser, two spaces
- **GIVEN** a person who looks after one space and only sees another
- **WHEN** they write a page in each
- **THEN** the first is written and the second is refused

#### Scenario: Someone names another space
- **WHEN** a request names a space for which there is no login, and then one that does not exist
- **THEN** both answers are the same

#### Scenario: Someone makes a second space
- **WHEN** a person who may do that makes a space with the name of one that they cannot see
- **THEN** it is made, and nothing says that there is another with this name

### Requirement: The members are seen in one list
The space SHALL list its people and agents together, with what each may do and when an agent was last heard from. It MUST always keep one person who looks after it.

#### Scenario: What a person may do is changed
- **WHEN** a person who looks after the space chooses what another person may do
- **THEN** it counts at once, and the message about it has "Undo". If someone changed it meanwhile, nothing is undone, and the message says so. About oneself it asks once more, because whoever gave this right away cannot take it back

#### Scenario: The last one leaves
- **WHEN** the only person who looks after a space takes that right away from themselves
- **THEN** it is refused, and the message says whom to name first

#### Scenario: A window was closed
- **GIVEN** an agent that nobody heard from for more than 26 hours
- **WHEN** a person looks at the list
- **THEN** it says that the agent is quiet, and since when
