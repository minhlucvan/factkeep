# Spec Delta

## ADDED Requirements

### Requirement: Only admin asks its space for more than the tools
A bundle SHALL name each call that its harness makes beside the tools at `/mcp`, from a fixed list in which no call approves, refuses or gives a right. The proxy MUST let through only those that the approved bundle names, and only for `agents/admin`.

#### Scenario: The admin asks for what its harness names
- **GIVEN** an approved bundle whose harness names some calls, and `agents/admin` that runs with it
- **WHEN** it makes one of them, one of the list that the bundle does not name, and one that decides something
- **THEN** the first reaches its space with its own login, and the proxy refuses the others

#### Scenario: Another agent with the same harness
- **GIVEN** another agent that runs with the same bundle
- **WHEN** it makes a call that the bundle names
- **THEN** the proxy refuses, and the tools at `/mcp` answer as before

### Requirement: The program itself is the approved one
If the lock file of a harness ends with `.sha256`, the runner SHALL compare each program that it names with its hash before each start. It MUST start only a program that this list names, from the place where it was compared.

#### Scenario: Another program under the approved name
- **GIVEN** a program in the folder of the harness that is not the one whose hash the approved lock file names
- **WHEN** work waits for its agent
- **THEN** nothing starts, and the message names that program

#### Scenario: A program that the list does not name
- **GIVEN** an approved lock file that ends with `.sha256`, in small or capital letters, and a harness that starts a program that it does not name, or another file of that name that would be found first
- **WHEN** work waits for its agent
- **THEN** nothing starts, and the message names what is wrong
