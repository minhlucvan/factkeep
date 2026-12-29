# Spec Delta

## ADDED Requirements

### Requirement: A view shows no more than the reader may read
Each read of a view MUST go through the rights of whoever looks. Neither the view nor its maker SHALL add a right.

#### Scenario: Two people, two sums
- **GIVEN** a view that adds up the stock of all Varieties, and a place that Ben may not read
- **WHEN** Ana and Ben open it
- **THEN** Ana gets the sum of all, Ben gets the sum of what they may read, and Ben's view gives no number of what is missing

#### Scenario: An answer that was kept
- **GIVEN** Ana opened the view a moment ago
- **WHEN** Ben opens it
- **THEN** Ben never gets the answer that was kept for Ana

#### Scenario: A right is taken away
- **WHEN** Ben may no longer read a place
- **THEN** the next answer has nothing of it, also not in a sum

#### Scenario: Another account
- **WHEN** a view names a kind or a place of another account
- **THEN** it is refused with the same words as for a place that does not exist

### Requirement: What it read is named
A view SHALL give only the fields it names, and SHALL say of each row which page it came from.

#### Scenario: From a number to its pages
- **WHEN** a person opens a number of a view
- **THEN** they see the pages that it was worked out from

#### Scenario: A field that is not named
- **WHEN** a program asks for the rows of a view
- **THEN** it gets the named fields and no other

### Requirement: A sum is right or says that it is not
Numbers MUST be added exactly. A view MUST NOT show a result of a part as if it were the whole.

#### Scenario: Two units
- **WHEN** a sum would add grams and pieces
- **THEN** no sum is shown, and the view names both units

#### Scenario: Too many rows
- **WHEN** more rows fit than a view may read
- **THEN** it shows no sum of them, and says how many there are and how to narrow it

#### Scenario: Nothing there
- **WHEN** a value is empty
- **THEN** it is not counted as zero, and the view says how many were empty

### Requirement: A view keeps to the day it is asked for
In a past view, a view MUST read only what that past view shows.

#### Scenario: As of a day
- **WHEN** somebody opens a page with a view as of 1 March
- **THEN** its rows and sums are those recorded by then, and it says that the view itself is the one of today

#### Scenario: Public by a day
- **WHEN** a view is asked public by a day, and a fact has no public date
- **THEN** its recorded date counts
