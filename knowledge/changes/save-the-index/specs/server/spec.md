# Spec Delta

## ADDED Requirements

### Requirement: Searches of agents leave room on the processor
Fewer searches and tables of agents and computers SHALL be worked on at once than the server has cores, in all spaces together, and one if it has a single core. The others SHALL wait for their turn, and MUST NOT be refused for it. While they wait, they MUST NOT take a place from other requests. A person's own searches SHALL NOT wait for them.

#### Scenario: Many agents search at once
- **GIVEN** more searches of agents under way than the server has cores
- **WHEN** a person searches, and an agent asks for something else
- **THEN** both are worked on at once, and every search of the agents is answered in the end

### Requirement: Agents over MCP leave the same room
Whatever a tool over MCP reads of a whole space SHALL count as a search: finding, checking and explaining. Every rule for searches of agents MUST hold for it.

#### Scenario: Many agents search over MCP
- **GIVEN** a hundred agents who find, check and explain over MCP in one space
- **WHEN** a person opens a page there, and an agent of another space finds something over MCP
- **THEN** the page does not wait for them, and the other agent waits for a few of them, and not for all

### Requirement: The searches of one space do not hold up those of another
The agents of one space MUST NOT hold up the searches of another for longer than some of their own take, however many of them wait and whatever else keeps their space busy.

#### Scenario: One space has many agents who search
- **GIVEN** a space with a hundred searches of agents that wait
- **WHEN** an agent of another space searches
- **THEN** it is answered after a few of them, and not after all

#### Scenario: Another space is full of slow requests
- **GIVEN** a space whose places are all taken by slow requests of agents, and searches that wait behind them
- **WHEN** an agent of another space searches
- **THEN** it is answered before those slow requests are done
