# Spec Delta

## ADDED Requirements

### Requirement: Suggestions on the command line
The command line SHALL begin, list, show and withdraw suggestions, name results, and let a person decide. It uses the same actions as the app.

#### Scenario: From the idea to the yes
- **WHEN** an agent begins a suggestion and names three results, and a person approves each and says yes, all with commands
- **THEN** the page has the new words, and each command said what comes next

#### Scenario: A person decides about an older one
- **GIVEN** a suggestion that changed since a person read it
- **WHEN** the person says yes and names the version that they read
- **THEN** nothing is written, and the command says how to read it again
