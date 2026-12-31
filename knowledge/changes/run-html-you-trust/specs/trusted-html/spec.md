# Spec Delta

## ADDED Requirements

### Requirement: Scripts run only for whoever trusted this version
A page or view in HTML MUST be shown without its scripts until a person who looks at it, or a person who may approve there for everybody, trusted exactly this version. No agent and no mandate SHALL be able to give this trust.

#### Scenario: Nobody said anything
- **WHEN** a person opens a page in HTML with a script
- **THEN** they see it without scripts, and one line that says who made it and how to run it

#### Scenario: For me
- **WHEN** Ben, who may read and not approve, runs it for himself
- **THEN** it runs for Ben, and for Ana it is still without scripts

#### Scenario: For everybody
- **WHEN** Ana, who may approve there, trusts it for everybody
- **THEN** it runs for all who may read it, and they see that Ana trusted it

#### Scenario: A new version
- **GIVEN** a view that is trusted for everybody
- **WHEN** an agent changes one of its files
- **THEN** the trusted version goes on, and the new one runs for nobody before a person trusts it

#### Scenario: An agent trusts it
- **WHEN** an agent writes that a version is trusted, by any door
- **THEN** it is refused or does not count, and no script runs

#### Scenario: Taken back
- **WHEN** Ana takes her trust back, or whoever runs the server switches scripts off
- **THEN** no page runs it at the next look, and whoever has it open sees it stop

### Requirement: A person knows what they agree to
The question SHALL name who made the version, what it reads, every address that it may call or load, and that the frame can go to another address with what it reads. It MUST also say that nobody checked the script.

#### Scenario: It can send
- **WHEN** a version names an address
- **THEN** the question says that what it reads could be sent there

#### Scenario: It can send anywhere
- **WHEN** a version names "anywhere"
- **THEN** the question says that it can send what it reads to anyone

#### Scenario: It can send by leading its frame away
- **GIVEN** a version with or without an address in `may_reach`
- **WHEN** a script makes its own frame go to another address, with what it reads in the address
- **THEN** the browser follows it, and the question said before trust that it could

### Requirement: A trusted script stays apart from the app
Also with trust, a script MUST NOT get the login, a key, the app around it, another view or a page that its file does not name.

#### Scenario: It looks for the login
- **WHEN** a trusted script asks for cookies, for what the browser keeps, or for the window around it
- **THEN** it gets nothing of the app

#### Scenario: It asks the server by itself
- **WHEN** a trusted script calls an address of Factkeep
- **THEN** it gets what somebody without a login gets

#### Scenario: Rows that are not named
- **WHEN** it reads something that its `view.toml` does not name
- **THEN** it gets an error, and it hears nothing about whether that exists

#### Scenario: The rights of whoever looks
- **WHEN** Ben, who may not read one place, runs a view that Ana trusted
- **THEN** the script gets only the rows that Ben may read

#### Scenario: An address that is not named
- **WHEN** it calls or loads another address that `may_reach` does not name
- **THEN** the browser refuses it, and the question named the addresses it may call or load

#### Scenario: Its frame goes to another address
- **WHEN** it makes its own frame go to another address, with what it reads in the address
- **THEN** the browser follows it; this is a limit of browsers, not something the app can refuse, and the question said so

### Requirement: A script cannot act in a person's name
An action that a script asks for SHALL be shown by the app outside the frame with all that it changes, and MUST be done only after the person agrees there.

#### Scenario: Without a press
- **WHEN** a script asks for an action as soon as it opens
- **THEN** nothing is changed, and the question stands in the app with the name of the view

#### Scenario: Asked again and again
- **WHEN** a script asks many times
- **THEN** one question is open at a time, and the person can stop the view from there
