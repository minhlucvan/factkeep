# Spec Delta

## ADDED Requirements

### Requirement: The app shows whose agent it is
The page of the agents SHALL name the owner of each agent. Each person SHALL see their own computers and agents there and be able to end them, whatever their role.

#### Scenario: A person looks at the agents
- **WHEN** a person opens the page of the agents
- **THEN** each agent that logged in through a person names that person, and one with a key made by hand says so

#### Scenario: A person ends their own computer
- **GIVEN** a person who may work and not manage
- **WHEN** they end the login of one of their computers
- **THEN** its agents end with it, and the page names them before the person confirms

#### Scenario: A person tries to end what is not theirs
- **WHEN** that person tries to end the login or the agent of someone else
- **THEN** it is refused, and they learn of no key
