# Spec Delta

## ADDED Requirements

### Requirement: A kind can have values that are worked out
A property SHALL be able to have a formula of other properties of the same page, or a count, sum, average, smallest or largest of a property of pages that lead to it. Nobody MUST be able to write such a value by hand.

#### Scenario: A formula
- **GIVEN** Good is Stock times Germination, divided by 100
- **WHEN** Stock is 200 and Germination is 90
- **THEN** Good is 180 in the page, in each table, in a view and for an agent that asks

#### Scenario: Over a relation
- **GIVEN** three batches that lead to one Variety
- **WHEN** a fourth is added
- **THEN** their sum on the Variety is the new one at the next look, and the page of the Variety has no new version

#### Scenario: Written by hand
- **WHEN** a person or an agent writes a value for Good
- **THEN** it is refused, and the answer says what it is worked out from

#### Scenario: Something is missing
- **WHEN** Germination is empty
- **THEN** Good is empty and says that Germination is missing, and it is never zero

#### Scenario: Only some of the pages
- **GIVEN** Sold adds up the Count of the sales that are Sent
- **WHEN** a sale is Open
- **THEN** it is not in Sold, and it is there as soon as it is Sent

#### Scenario: Some pages say nothing
- **WHEN** one of four batches has no Weight
- **THEN** the sum says that 1 page has none, and so does each value that is worked out from the sum
- **AND** a sum of which no page has a value is empty, and a sum over no pages is 0

#### Scenario: Shown where it stands
- **GIVEN** a Variety with a worked-out property
- **WHEN** somebody opens its page, or the page of its kind
- **THEN** the page shows the value and both say where it comes from, with no field to type in. What the page itself says of it is not shown as the value, and an older version of the page shows none

#### Scenario: Sorted and filtered
- **GIVEN** a table of varieties with a worked-out number
- **WHEN** somebody sorts it by that number, or asks for those above a limit
- **THEN** the pages stand in the order of the numbers, and only those above the limit are there

#### Scenario: Room for what is worked out
- **WHEN** somebody opens the page of a variety or the table, on a wide screen or on a phone
- **THEN** a value and its unit stand on one line, and where it comes from stands below
- **AND** in the table it has the same room beside it as a value that was typed, and the unit stands once, above its column

### Requirement: Worked-out numbers are exact and keep their units
A formula SHALL be worked out without rounding, and only `round` and what people read is rounded. It MUST never add or compare two units, and never convert one.

#### Scenario: Thirds
- **WHEN** a formula is `1 / 3 * 3`
- **THEN** it is 1

#### Scenario: Thousands of pages
- **WHEN** the average margin of 10,000 sales is asked for, and each margin is a fraction without an end
- **THEN** it is right in all places that people see, and the answer says that values were rounded to 18 places before they were added

#### Scenario: A formula and the unit of its property
- **WHEN** a formula in % is written for a property in kg
- **THEN** it is refused, and for a property without a unit the unit of the formula is taken

#### Scenario: A time with its zone
- **WHEN** a visit begins at `2026-02-06T14:30:00Z` and its end says no zone
- **THEN** there is no length, and the answer says that only one of them has a zone

#### Scenario: Several people
- **GIVEN** the check Approved by != Asked by
- **WHEN** Ana and Ben approve what Ana asked for
- **THEN** the check does not hold, because Ana stands on both sides

#### Scenario: Two units
- **WHEN** a formula adds Stock in g and Price in EUR
- **THEN** it is refused when it is written, and the answer names g and EUR

#### Scenario: A unit times a unit
- **WHEN** Time in h is multiplied with Rate in EUR/h
- **THEN** the value is in EUR

#### Scenario: Days
- **WHEN** a visit begins on 2026-02-06 14:30 and ends on 2026-02-06 15:15
- **THEN** `minutes(Ends - Begins)` is 45 min

#### Scenario: A property gets another name
- **WHEN** Stock is called In store from now on
- **THEN** the formula goes on, and people read In store in it

### Requirement: A formula always ends and never goes in a circle
A formula MUST have only the signs and words that the guide names. A circle SHALL be refused when it is written.

#### Scenario: A circle
- **WHEN** Good would use Left, and Left uses Good
- **THEN** it is refused, and the answer names both

#### Scenario: A formula that cannot be
- **WHEN** somebody writes a name that nothing has, a sign that no formula knows, or a day times two
- **THEN** it is refused, and the answer names the place and what to write instead

#### Scenario: Divided by zero
- **WHEN** a formula divides by zero
- **THEN** the value is empty and says why

#### Scenario: Five companies
- **WHEN** a shop, an agency, a clinic desk, a workshop and a software team write their formulas and checks
- **THEN** each gives the right value, without a script

#### Scenario: A sum of sums
- **GIVEN** the Total of an Order adds up its lines, that of a Customer its orders, and that of a Region its customers
- **WHEN** somebody opens a region
- **THEN** it has the sum of all lines, and says how many lines had no amount
- **AND** an amount of a line that is worked out from the total of the region is refused, and the answer names the circle

#### Scenario: What others are added up from
- **GIVEN** Kept of a Variety adds up the Weight of its batches in g
- **WHEN** somebody takes Weight off the batches, or gives it the unit kg
- **THEN** it is refused, and the answer names Kept of Variety

#### Scenario: A program of before meets a worked-out value
- **WHEN** a program that knows no worked-out values opens such a kind
- **THEN** it says to update, and lets nobody write such a value by hand

### Requirement: A kind can check several values with a formula
A kind SHALL be able to hold checks: a sentence, and a formula that gives yes or no. The same check MUST be asked at every way in. It counts only after a person approved it, with all that it asks.

#### Scenario: The end before the beginning
- **WHEN** a person, an agent or a folder writes an end that is before the beginning
- **THEN** each gets the sentence of the check, and the value of before stays

#### Scenario: Pages from before a check
- **WHEN** a check is added that 4 pages do not hold
- **THEN** they stay as they are until somebody changes a value that the check asks

#### Scenario: A check over other pages
- **WHEN** somebody writes a check of a value that is added up from other pages
- **THEN** it is refused, and the answer says to let a rule wait for it

#### Scenario: A check that nobody approved
- **WHEN** an agent adds a check
- **THEN** it keeps nobody from writing until a person says yes

#### Scenario: A check waits in Today
- **GIVEN** an agent added a check, or somebody changed an approved one
- **WHEN** a person who may approve looks at Today
- **THEN** the check is counted among what waits, with who wrote it and what it says, and leads to the page of its kind, where one press says yes, or takes away one that nobody approved
- **AND** it is gone from Today after the yes, or when the check is taken away or is again as it was approved. Whoever may not approve does not see it there

#### Scenario: A yes stays with its kind
- **GIVEN** a kind with an approved check that went to another address, by whatever program
- **WHEN** another kind begins at the address that was left, with a check that has the same id and the same words
- **THEN** the check of the first kind still refuses, and that of the new one waits for its own yes

#### Scenario: What a formula stands on changes
- **GIVEN** an approved rule or check that asks Left, and Left is worked out from Good
- **WHEN** somebody changes the formula of Good
- **THEN** the rule stops until the next yes, and the check goes on with the formula that was approved

#### Scenario: A check that is changed after its yes
- **WHEN** somebody changes the words or the formula of an approved check
- **THEN** the approved one goes on until a person says yes to the new one, and the kind says both
- **AND** a check that is taken away and comes back with the same id has no yes

#### Scenario: Somebody without the right takes a check away
- **WHEN** a person who may write, and not approve, takes an approved check away by any way in, or something without which it cannot be worked out
- **THEN** it is refused, and the answer says who can do that. A check that nobody approved can be taken away by whoever may write

#### Scenario: What a check asks is gone
- **WHEN** a person who may approve takes off a property that an approved check asks
- **THEN** the check rests, refuses nothing, and the page of the kind says so

### Requirement: Each reader gets their own values
A worked-out value SHALL count only pages that whoever asks may read, at each step of a sum of sums. The same SHALL hold for all that is said beside the value: how many pages have nothing, how many have something that cannot be read, whether it was rounded, and why there is no value. A page that the reader may not read MUST NOT change any of it. A kept copy MUST NOT be used for a reader with other rights.

#### Scenario: Two readers with different rights
- **GIVEN** a batch of 300 g that Ana may read and Ben may not
- **WHEN** Ana and then Ben open the Variety, and then the other way round
- **THEN** only the sum of Ana has the 300 g, in both orders, and Ben is not told how much is hidden

#### Scenario: The pages that a sum left out
- **GIVEN** a Variety with two batches without a weight, and Ben may read only one of them
- **WHEN** Ben opens the Variety
- **THEN** the sum says that 1 page has no weight, and nothing says that there is another one

#### Scenario: The same answer without the hidden pages
- **GIVEN** two spaces that are the same, but one of them never had the pages that Ben may not read
- **WHEN** Ben asks both for the worked-out values of a kind, and for a view with them
- **THEN** both whole answers are equal: values, units, counts, reasons, rounding, order and groups

#### Scenario: A right is taken away
- **GIVEN** Ben has just seen a sum
- **WHEN** Ben may no longer read one of its pages, and opens it again
- **THEN** the sum is without that page

### Requirement: Rules can wait for a worked-out value
A rule of a kind and a mandate SHALL be able to use a worked-out value, with the rights of whoever approved the rule or gave the mandate. These rights SHALL be those of the moment when the rule looks, and nothing that this person may not read SHALL wake a rule or show in its task. The value of each commit counts, one after the other. A change that comes from the work on a task of a rule SHALL wake no rule.

#### Scenario: Below a limit
- **GIVEN** an approved rule: when Good falls below 100 g, make a task
- **WHEN** a new Germination takes Good from 120 to 90
- **THEN** the task is made once, and says which change caused it

#### Scenario: Pages that the approver may not read
- **GIVEN** the rule of Ana for Good, and a Germination that Ana may not read
- **WHEN** this Germination changes, and with it the sum of others
- **THEN** no task is made, and no task ever names that page

#### Scenario: The right of the approver changes
- **GIVEN** a Germination that Ana may read, and Good is 90 with it and 120 without it
- **WHEN** Ana loses the right to read it, and gets it back
- **THEN** no task is made, because no page changed

#### Scenario: One change moves many sums
- **WHEN** one commit takes 150 worked-out values below the limit of one rule
- **THEN** 100 tasks are made and one says that the rule stopped, and the next look makes no more

#### Scenario: The work on the task of a rule
- **GIVEN** a task that a rule made because Good fell below 100 g
- **WHEN** the agent that works on it takes Good to 120 and back to 90
- **THEN** no rule makes a task
- **WHEN** a person then does the same
- **THEN** one task is made

#### Scenario: It fell while nothing ran
- **GIVEN** Good is 120, and the program is off
- **WHEN** a person takes one Good to 90 and changes another one that stays above 100, and the program starts again
- **THEN** one task is made for the first and none for the second, and another start makes no more

#### Scenario: A worked-out day comes
- **GIVEN** Next check is Last checked and 90 days, and an approved rule: tell the contact a week before
- **WHEN** that day comes
- **THEN** the contact is told once

#### Scenario: Another page changes what a sum counts
- **WHEN** a Germination goes to the trash, leads to another Variety, or moves out of the folder that gives its kind
- **THEN** the rule sees the new sum, as the page shows it
