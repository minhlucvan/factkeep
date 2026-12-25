## ADDED Requirements

### Requirement: An instance without a chosen name hides nothing
Where a caller did not choose the name of its instance, the depth SHALL follow the deepest task that any instance of that agent has worked on within 24 hours. A caller MUST count as one that did not choose, unless it is said that it did.

#### Scenario: An agent gets a new instance each time
- **GIVEN** an agent that did not choose the name of its instance, and has another one for each claim
- **WHEN** it finishes a task, then asks for the next without naming the one before, again and again
- **THEN** it is refused at the same depth as if it had named them, also by a program that has just started

#### Scenario: Nothing is said about the instance
- **WHEN** a caller is described without saying whether it chose the name of its instance
- **THEN** it counts as one that did not
