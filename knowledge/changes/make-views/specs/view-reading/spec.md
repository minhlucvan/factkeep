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

#### Scenario: A row that nobody can judge
- **GIVEN** a page that says its stock twice, and not the same
- **WHEN** a view asks for all with less than 100 g
- **THEN** that page is not in the rows, and every result of them says that one page was left out because it is unclear

#### Scenario: Nothing there
- **WHEN** a value is empty
- **THEN** it is not counted as zero, and the view says how many were empty

#### Scenario: A sum over a relation
- **GIVEN** a kind whose property is worked out from the pages that lead to it
- **WHEN** a view shows, adds up or asks that property
- **THEN** it takes the value that is worked out, never one that stands in the page from before, and says what was left out within it

#### Scenario: A row that a partial sum judges
- **GIVEN** pages whose sum leaves out some pages without a value
- **WHEN** a condition compares that sum
- **THEN** it takes the number that the reader sees, and the answer says once that some rows were judged by such a sum, with its name and without a number of pages

#### Scenario: A row in two groups
- **GIVEN** a page with the tags seed and tool
- **WHEN** a view gives a sum or a share for each tag
- **THEN** the page counts in both groups and once in the whole, and the view says how many pages are in several groups

#### Scenario: One person written in several ways
- **WHEN** pages name a person by the address, by a link with other words, and by an address that the person left
- **THEN** they are one group

### Requirement: A view keeps to the day it is asked for
In a past view, a view MUST read only what that past view shows.

#### Scenario: As of a day
- **WHEN** somebody opens a page with a view as of 1 March
- **THEN** its rows and sums are those recorded by then, `{today}` is that day, and it says that the view itself is the one of today

#### Scenario: Public by a day
- **WHEN** a view is asked public by a day, and a fact has no public date
- **THEN** its recorded date counts

### Requirement: A view goes one step to another page
A view SHALL be able to read a property of the page that a property leads to, such as `Grower.Hours`, and MUST NOT go further. The rights of the reader count for that page too. A page that the reader may not read SHALL be named as such, and never as an empty value.

#### Scenario: A value of the page that it leads to
- **GIVEN** jobs that lead to a person, and each person has Hours
- **WHEN** a view reads the Hours of the person of each job
- **THEN** each row has the Hours of its own person, and two steps are refused

#### Scenario: A hidden page changes no number
- **GIVEN** two spaces that are the same, and one of them has more pages that Ben may not read
- **WHEN** Ben opens the same view in both
- **THEN** both answers are the same, with every value, every count of what was left out and the order

#### Scenario: The other page is hidden
- **GIVEN** a job whose person is a page that Ben may not read
- **WHEN** Ben opens the view
- **THEN** Ben sees that there is no value because the page is not there or out of sight, in the same words for both, and a sum says that it is not the whole

### Requirement: A view shows how a value went
A view SHALL be able to read the values of a property at the end of each day, week or month up to the day it is asked for. Each point MUST show what the same read would have shown on that day. The view SHALL say that these are the values as they were recorded.

#### Scenario: Months without a new value
- **GIVEN** a stock of 400 g recorded in March and of 250 g in June
- **WHEN** a view reads it by month from February to June
- **THEN** February has no value and is not zero, March to May have 400 g, and June has 250 g

#### Scenario: A value that only waits
- **GIVEN** a stock with a yes, and a newer one that an agent proposed
- **WHEN** the view is opened
- **THEN** the one with the yes goes on to the last point, and the view says that one page has a newer value that waits, without that value

#### Scenario: A past view
- **WHEN** the view is opened as of 1 March, or public by 1 March
- **THEN** the last point is that day, and nothing tells of a value recorded, or public, after it

#### Scenario: More than it may read
- **WHEN** the pages have more versions than a view may read
- **THEN** it shows no line, also none of a part, and says how to ask for less

#### Scenario: Versions that do not count for the limit
- **GIVEN** pages with more versions than a view follows, of which Ben may open fewer than that
- **WHEN** Ben opens the view
- **THEN** the limit counts only what Ben may open, and in a past view nothing that came, or was public, after its day
- **AND** if so many versions of pages that Ben may read are hidden that the view stops all the same, it says the same words to everybody
- **AND** no number of versions of a hidden page, a hidden source or a hidden kind changes what Ben gets

### Requirement: A view shows no more than the history of a page
A view MUST NOT show a value of a version that its reader cannot open now in the history of the page.

#### Scenario: A page that was hidden before
- **GIVEN** a page that Ben could not read in March, and can open now with all its versions
- **WHEN** Ben opens a view of how its stock went
- **THEN** the values of March are there

#### Scenario: A version that the history hides
- **GIVEN** a page whose history hides one version from Ben
- **WHEN** Ben opens the same view
- **THEN** there is a gap that says it cannot be seen, without the value and its day, and the value before does not go on in its place

#### Scenario: A page that Ben may not read now
- **WHEN** Ben could read a page in March and cannot read it now
- **THEN** no point has anything of it, and nothing says that there is such a page
