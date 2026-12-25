# Spec Delta

## ADDED Requirements

### Requirement: A public date belongs to one value
When the value of a fact changes, its old public date MUST NOT be kept for the new value. Unless the author gives a date with it, the new value SHALL have none.

#### Scenario: A new value has no public date yet
- **GIVEN** a price of 100 that was public in March
- **WHEN** someone sets it to 200 in May and says nothing about the date
- **THEN** what was public by April is still 100, and 200 appears from the day it was recorded, unless its author gives the date

#### Scenario: The value stays and something else changes
- **GIVEN** the same price
- **WHEN** someone changes its text or its date to look again, or sets the same value
- **THEN** it keeps its public date
