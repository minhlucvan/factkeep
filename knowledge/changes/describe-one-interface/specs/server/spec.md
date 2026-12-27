# Spec Delta

## ADDED Requirements

### Requirement: People come before agents
In each space, some of the places to work SHALL be for people alone, and each person SHALL have some that their own agents and computers cannot take. Who counts as a person is decided by the key: their own key, or a browser that is signed in with it. People MUST NOT get more than their share, so that they cannot keep agents out either.

#### Scenario: Agents take every place they can get
- **GIVEN** agents of several people whose requests hold every place that agents may have, and more in the line
- **WHEN** a person opens a page and saves it
- **THEN** both are done before any of those requests ends

#### Scenario: The agents of one person are busy
- **GIVEN** a person whose own agents and computers hold all the places of that person
- **WHEN** this person opens a page in the browser
- **THEN** it opens before any of those requests ends

#### Scenario: A program uses the login of a computer
- **WHEN** a program sends requests with the login of a person's computer
- **THEN** it stands in the line of the agents

#### Scenario: Many people are busy
- **WHEN** people take all the places that they may have
- **THEN** the requests of agents still go on in the others
