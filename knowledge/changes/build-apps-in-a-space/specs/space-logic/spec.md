# Spec Delta

## ADDED Requirements

### Requirement: A script gets values and gives values
A script of a space SHALL run only in the box, with the rows or the change that it was given. It MUST NOT reach a file, the network, the clock, the store or a key.

#### Scenario: It tries to reach something
- **WHEN** a script asks for a file, an address or the time
- **THEN** it ends with the name of what is not there, and the page around it stands

#### Scenario: Only what is named
- **WHEN** a view gives rows to a script
- **THEN** the script gets the named fields of the rows that the reader may read, and no other

#### Scenario: It does not end
- **WHEN** a script goes over its steps, its memory or its size
- **THEN** it is stopped, others go on as before, and whoever looks after it is told once

### Requirement: A script has cases, and counts after a yes
A script SHALL have at least one case. A version MUST NOT be approved while a case is wrong, and MUST NOT be used for others before its yes.

#### Scenario: A wrong case
- **WHEN** a case gives something else than it says
- **THEN** a person cannot approve it, and sees which case

#### Scenario: A new version
- **WHEN** an agent changes an approved script
- **THEN** the approved one goes on until a person says yes to the new one

### Requirement: A kind can check more than one value
A kind SHALL be able to hold a check over several values of a page. The same check MUST be asked at every way in.

#### Scenario: The end before the beginning
- **WHEN** a person, an agent and a folder each write an end that is before the beginning
- **THEN** each gets the words of the check, and the value of before stays

#### Scenario: Pages from before
- **WHEN** a check is added that 4 pages do not hold
- **THEN** the pages stay as they are with a hint, and the yes said so beforehand

#### Scenario: The check itself fails
- **WHEN** the script of a check does not end
- **THEN** the value is stored with a hint that it was not checked
