# past-views Specification

## Purpose

What anyone could have known by a past date, so that a strategy, a forecast or an agent can be tested without looking ahead. When in doubt a fact is left out, because a missing fact weakens a test and an early one ruins it.

## Requirements

### Requirement: A fact appears from its public date
A "public by" view SHALL show a fact quoted from a document or read from a system once its public date has come, whenever it was recorded. If no public date is given, the recorded date MUST be used.

#### Scenario: A fact was public before we recorded it
- **GIVEN** a fact that became public in April and was recorded in December
- **WHEN** someone asks what was public by June
- **THEN** the fact is there

#### Scenario: A fact was recorded before it was public
- **GIVEN** a fact recorded in March that became public in April
- **WHEN** someone asks what was public by the end of March
- **THEN** the fact is not there

#### Scenario: The public date is unknown
- **GIVEN** a fact recorded in December with no public date
- **WHEN** someone asks what was public by June, and then by the moment it was recorded
- **THEN** the first view leaves it out and the second shows it

### Requirement: The valid date never decides what is shown
A "public by" view MUST NOT use the date a fact was valid to show or hide it.

#### Scenario: A fact is about an earlier year
- **GIVEN** a total for 2025 that became public in April 2026
- **WHEN** someone asks what was public by the end of 2025
- **THEN** the total is not there

#### Scenario: A fact is about the future
- **GIVEN** a forecast for 2027 that became public in April 2026
- **WHEN** someone asks what was public by June 2026
- **THEN** the forecast is there

### Requirement: Our own thinking counts from the day it was recorded
A derived or asserted fact MUST NOT appear before it was recorded, whatever public date it carries.

#### Scenario: An analysis is given an early public date
- **GIVEN** a derived fact recorded in December that claims a public date in April
- **WHEN** someone asks what was public by June
- **THEN** it is not there, because hindsight may have shaped it

### Requirement: A fact waits for everything it rests on
A fact MUST NOT appear before every exact version it rests on may appear, through any number of steps. If one of those versions cannot be found, the fact MUST be left out.

#### Scenario: A source becomes public after the conclusion was recorded
- **GIVEN** `alert` rests on `pace`, which rests on a version of `spend` that becomes public in May, and all were recorded in March
- **WHEN** someone asks what was public by April
- **THEN** none of the three is there

#### Scenario: A source version cannot be found
- **GIVEN** a fact that rests on a version missing from the history
- **WHEN** someone asks for any "public by" view
- **THEN** the fact is left out

#### Scenario: Facts in a view rest on each other
- **GIVEN** two facts recorded together that rest on each other
- **WHEN** someone asks for a "public by" view
- **THEN** the search ends, and they appear together or not at all

### Requirement: Each fact shows its newest version that qualifies
A "public by" view SHALL show at most one version of a fact: the newest version that may appear by the date.

#### Scenario: A publisher corrects a number
- **GIVEN** a number public in January and its correction public in March
- **WHEN** someone asks what was public by February, and then by April
- **THEN** they get the first number, and then the corrected one

#### Scenario: We misread a source
- **GIVEN** a number public in January that we copied wrongly, and a later version that fixes the copy and keeps January as its public date
- **WHEN** someone asks what was public by February
- **THEN** they get the fixed number, because that is what the source said
