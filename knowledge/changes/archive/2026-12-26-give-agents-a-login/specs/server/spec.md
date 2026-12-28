# Spec Delta

## ADDED Requirements

### Requirement: A computer gets a login that cannot decide
The server SHALL swap a person's key for a login of one computer, with the same name and workspace, at most the role `work`, and an end after at most 90 days. This login MUST NOT approve, refuse, answer for a person or manage keys, whatever the role of the person.

#### Scenario: Someone who may manage logs in
- **WHEN** a key of a person with the role `manage` is swapped for the login of a computer, and that login is tried with every route and tool
- **THEN** it can read, propose and ask for tasks under the name of the person, and is refused wherever something is decided or keys are managed

#### Scenario: A login is not swapped again
- **WHEN** the login of a computer or the key of an agent asks for the login of a computer
- **THEN** it is refused, so nobody makes a login last longer than its 90 days

#### Scenario: A person looks from their computer at what waits
- **WHEN** the login of a computer asks for the inbox, and its person may approve
- **THEN** it also gets what waits for a person and the address of the page where they decide, and still decides nothing. The login of someone who may only work, and every agent, gets neither

#### Scenario: Two computers of one person
- **WHEN** a person logs in on two computers and gives one of them a name
- **THEN** their list of logins shows that name and the date of each, and nothing about the other computer that they did not type

### Requirement: An agent gets its own name through its owner
With the key or the login of a person who may work, the server SHALL make a key for a name below `agents/`, with at most the role `work` and in the same workspace. It SHALL keep who the owner is. The key of an agent MUST NOT make a key.

#### Scenario: An agent of someone who is logged in
- **GIVEN** the login of a person on a computer
- **WHEN** an agent asks for the free name `agents/researcher`
- **THEN** it gets a key of its own, its work carries that name, and the server names the person as its owner

#### Scenario: The name belongs to someone else
- **GIVEN** an agent `agents/researcher` of one person, whose key may have ended
- **WHEN** another person who may not manage asks for that name
- **THEN** it is refused, and the message says to choose another name

#### Scenario: The name was made by hand
- **GIVEN** a name with a key that was made with the command of the server, or with instructions that someone else put up
- **WHEN** a person who may not manage asks for that name
- **THEN** it is refused, and a person who may manage gets it

#### Scenario: A name is taken while others use it
- **GIVEN** a name with good keys of its owner or made by hand
- **WHEN** a person who may manage takes it
- **THEN** those keys go on, and the answer says whose they are, how many there are and how to end them

#### Scenario: Two ask for one free name
- **WHEN** two people ask for the same free name at the same time
- **THEN** one of them owns it, and the other is refused

#### Scenario: Someone who may only read
- **WHEN** a person with the role `read` asks for the name of an agent
- **THEN** it is refused

#### Scenario: An agent asks for another agent
- **WHEN** the key of an agent asks for a name of an agent, also for its own
- **THEN** it is refused

#### Scenario: Names without end
- **WHEN** a person who owns 200 names asks for one more
- **THEN** it is refused, and the message says so

### Requirement: Logging in again gives no larger share
All logins of one person under one name SHALL share the limits of one key, and all names and computers of one person SHALL have a limit together that leaves room for others. One person MUST NOT have more than 1,000 logins that are good.

#### Scenario: Someone logs in again and again
- **WHEN** a person uses many logins of one name, or many names, at the same time
- **THEN** they get no more than one name, or one person, may have, and another person is answered meanwhile

#### Scenario: One login of a busy name ends
- **GIVEN** two logins of one name, of which one asks without a pause
- **WHEN** the other one is ended
- **THEN** it is refused within a few seconds, and the first goes on

#### Scenario: Logins without end
- **WHEN** a person who has 1,000 good logins asks for one more, for a computer or an agent
- **THEN** it is refused, the message says how to make room, and after one is ended there is room again

### Requirement: What came from a key ends with it
A key SHALL be good only as long as the key that it came from.

#### Scenario: A person leaves
- **GIVEN** a person with a login on two computers and agents on both
- **WHEN** their own key is ended
- **THEN** every login and every agent that came from it is refused within a few seconds, also a request that waits

#### Scenario: One computer is lost
- **WHEN** the login of one computer is ended
- **THEN** the agents of that computer are refused, and those of the other go on

### Requirement: Only people sign in to the page
The page for signing in SHALL take only the own key of a person.

#### Scenario: An agent tries the page
- **WHEN** the key of an agent or the login of a computer is sent to the page for signing in
- **THEN** it gets no cookie, and the page says how an agent logs in

### Requirement: Old keys stay good
A server SHALL bring the keys of an older version to the new format at its first start, and each SHALL keep its name, role and end.

#### Scenario: A server is updated
- **GIVEN** a folder with good and ended keys from the version before
- **WHEN** the new version starts on it
- **THEN** the good keys work, the ended ones do not, and none has an owner
