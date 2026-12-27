# Spec Delta

## ADDED Requirements

### Requirement: Searches of agents leave room on the processor
Fewer searches and tables of agents and computers SHALL be worked on at once than the server has cores, in all spaces together, and one if it has a single core. The others SHALL wait for their turn, and MUST NOT be refused for it. While they wait, they MUST NOT take a place from other requests. A person's own searches SHALL NOT wait for them.

#### Scenario: Many agents search at once
- **GIVEN** more searches of agents under way than the server has cores
- **WHEN** a person searches, and an agent asks for something else
- **THEN** both are worked on at once, and every search of the agents is answered in the end
