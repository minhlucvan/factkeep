## ADDED Requirements

### Requirement: What waits shows what a yes changes

For each thing that waits, a person who may approve SHALL get what a yes changes, compared with the version that counts now, why it was made, and which pages rest on it.

#### Scenario: A changed page waits

- **GIVEN** an approved page in which an agent changed a value and a sentence, and that another page rests on
- **WHEN** the person looks at it in Today
- **THEN** they get both with what stood before and what would stand there, the words of the agent, and the other page

#### Scenario: A new page waits

- **GIVEN** a draft that a task gave
- **WHEN** the person looks at it
- **THEN** it says that nothing stood there before

#### Scenario: Something closed rests on it

- **GIVEN** a page that rests on it and that is closed to this person
- **WHEN** the person looks at it
- **THEN** that page is neither named nor counted

#### Scenario: What waits for it, and where it is from

- **GIVEN** a draft for which a second task waits, and a changed page that rests on another one
- **WHEN** Ana looks at each
- **THEN** the first names the task that it holds up, and the second the page that it is from
- **AND** neither tells of a task or a page that Ana may not read

#### Scenario: A draft for a closed place

- **WHEN** Ana asks for a draft that would go to a place that is closed to them
- **THEN** the answer is the same as for something that does not exist

#### Scenario: Small changes come together

- **GIVEN** three approved pages on which one agent changed only the stock, and one where it changed the text too
- **WHEN** Ana looks at what waits
- **THEN** the three come together, each with its own version and what was shown, and the fourth does not
- **AND** what Ana put aside or may not read is in no group, and one change alone is none

#### Scenario: Someone who may not approve

- **WHEN** a person who may not approve asks for it
- **THEN** it is refused

### Requirement: A decision can be taken back

Whoever said yes or no SHALL take back the newest decision while nothing has followed from it. What was said SHALL stay in the history.

#### Scenario: A yes is taken back

- **GIVEN** a page with a yes to version 7 and one to version 9
- **WHEN** the person takes back the last one
- **THEN** version 9 waits again and version 7 is the approved one

#### Scenario: A no is taken back

- **GIVEN** a no that opened a task again, and that nobody has claimed since
- **WHEN** the person takes it back
- **THEN** the page waits again and the task is done again

#### Scenario: A page that came with its yes

- **GIVEN** a page that a yes to a draft made
- **WHEN** the person takes back the decision about the page itself
- **THEN** it is refused, and names the draft whose decision they can take back

#### Scenario: Yes again

- **GIVEN** a yes that put a draft in its place and that was taken back
- **WHEN** the person says yes to the draft again
- **THEN** the same page comes out of the trash, approved

#### Scenario: Something has followed

- **GIVEN** a no whose task an agent has claimed again
- **WHEN** the person takes it back
- **THEN** it is refused with that agent, and nothing changed

#### Scenario: Someone else takes it back

- **WHEN** another person or an agent takes back the decision
- **THEN** it is refused

#### Scenario: A placed draft is taken back

- **GIVEN** a yes that put a draft in its place, and nobody changed the page since
- **WHEN** the person takes it back
- **THEN** the page is in the trash and the draft waits again

#### Scenario: The view of an earlier day

- **GIVEN** a yes that was taken back a day later
- **WHEN** someone looks as of the first day
- **THEN** the yes counts there

#### Scenario: Everything that rests on a yes stops

- **GIVEN** a handbook, a playbook, a rule for work, a plugin with a trigger, and a mandate, each with a yes
- **WHEN** the person takes each yes back
- **THEN** the agent does not work by the handbook, the playbook does not start, nobody is given the rule, the plugin neither answers nor asks, and what the mandate covers waits

#### Scenario: A mandate has settled changes

- **GIVEN** a mandate that accepted two changes since its yes
- **WHEN** the person takes that yes back
- **THEN** it is refused with the number, and says to stop the mandate instead

#### Scenario: The program from before reads it

- **GIVEN** a folder in which a yes was taken back
- **WHEN** a program 0.1 reads the decision
- **THEN** it reads a refusal of that version, and never an approval

### Requirement: A person puts aside what can wait

A person SHALL put aside something that waits until a day. It SHALL change nothing for anyone else.

#### Scenario: Something is put aside

- **GIVEN** a page that waits for Ana and for Mai
- **WHEN** Ana puts it aside until Friday
- **THEN** it is neither in what waits for Ana nor counted there, it stands among what they put aside, and it waits for Mai as before

#### Scenario: It comes back

- **GIVEN** something that Ana put aside until Friday
- **WHEN** it is Friday, or it gets a new version, or Ana takes that back
- **THEN** it waits for Ana again

#### Scenario: Something that does not wait is put aside

- **WHEN** Ana puts aside a page that waits for nothing, an older version, or names a day that is over
- **THEN** it is refused, and nothing is kept

### Requirement: A person takes a task for a day

A person SHALL take a task of theirs for a day. Only they SHALL learn of it, and the task SHALL stay as it is.

#### Scenario: A task for today

- **GIVEN** a task of Tom that ends in two months
- **WHEN** Tom takes it for today
- **THEN** it stands in this week of Tom with that day, its last day is as before, and nobody else sees a change
- **AND** when the day is over, it stands where its last day puts it
- **AND** a task of someone else, one that is done and a day that is over are refused

### Requirement: A day that is over can be read

A person SHALL read what they decided and finished on a past day, and what mandates accepted then. It SHALL show nothing that came later.

#### Scenario: The day before

- **GIVEN** a day on which Ana said yes to one page and no to another, finished a task, and a mandate accepted two changes
- **WHEN** Ana looks at that day
- **THEN** all of it is there, and nothing that Tom decided

#### Scenario: The morning far from UTC

- **GIVEN** a person whose clock is seven hours ahead of UTC, at six in the morning there
- **WHEN** they look at the day before by their clock, or put something aside until tomorrow
- **THEN** the day is the one of their clock, and what they put aside comes back at midnight there

#### Scenario: Something changed since

- **GIVEN** a yes that Ana took back the next day, and a page that got another title since
- **WHEN** Ana looks at the first day
- **THEN** the yes is there, with the title of that day

#### Scenario: A day that is not over

- **WHEN** Ana asks for today, a day to come, or something that is no day
- **THEN** it is refused with what to write

### Requirement: One rule says what waits for a yes

Every count of what waits for a yes SHALL follow the rule of Today. A proposed page alone waits for nobody. The only pages that wait without a task are those that all agents work by: a page in the handbook, one in the policies, and one named `how-we-work`. The owner agreed to these three on 29 December 2026.

#### Scenario: A page that all agents work by is proposed

- **GIVEN** a proposed page in the handbook, one in the policies and one named `how-we-work`, that nobody decided on
- **WHEN** someone who may approve opens Today, and someone who may not
- **THEN** each of the three waits for the first, and nothing for the second. After a yes or a no it waits no more, and tips and types are not among what waits

#### Scenario: A folder brings a whole handbook

- **GIVEN** a folder with an approved rule that brings hundreds of pages into the handbook
- **WHEN** a person who may approve opens Today
- **THEN** none of them waits, and the folder is one line. A page of these that someone changes in Factkeep waits

#### Scenario: Two proposed pages that nobody approved

- **GIVEN** two pages elsewhere that agents proposed, that nobody ever approved and that no task needs a yes for
- **WHEN** the inbox and Today are read
- **THEN** both count that nothing waits for a yes, and the inbox still lists the two as proposals

### Requirement: A link hides nothing if it says where it leads

Before a yes, a page SHALL list the words of its source that it does not show. The address of a link SHALL NOT be among them if the link leads to a page of this space that the reader may see, for a draft from the place where a yes puts it, and its words name exactly that page, as a link by name would find it. Every other address of a link to a page MUST be listed.

#### Scenario: A link says the name of its page

- **GIVEN** a page with a link that says "Little Gem" and leads to the page Little Gem
- **WHEN** a person reads it before a yes
- **THEN** nothing is said about words that are not shown

#### Scenario: A link says another name than that of its page

- **GIVEN** links that say "Little Gem" and lead to the page Red Kuri, to no page at all, or to Little Gem by an address with more words in it
- **WHEN** a person reads the page before a yes
- **THEN** the words of each such address are listed as not shown

#### Scenario: A link in a draft says the name of its page

- **GIVEN** a draft that waits for a yes and goes to a place in the newsletter, with links whose way starts at that place
- **WHEN** a person reads it before a yes
- **THEN** nothing is said about a link whose words name the page that it leads to from there, and the address of every other link is listed

### Requirement: A comparison names what changed as the page does

A comparison of two versions of a page SHALL list each property that changed with the name that its page shows, what it was and what it is, and with its kind and its unit if somebody described them. Today and the journal SHALL name a property in the same way. It SHALL give the title of each page that the two versions link to, and none for a page that is not there or that the reader may not see. What a yes covers stays the same.

#### Scenario: Today names a property as its page does

- **GIVEN** an approved page whose property `stock` is called "Grams left" and has the unit g, and that an agent changed from 310 to 140
- **WHEN** a person who may approve reads what waits, and the journal
- **THEN** both give the name "Grams left" and the unit beside the two values. A property that nobody described has the word of the page

#### Scenario: A comparison names the properties

- **GIVEN** a variety whose stock went from 310 to 140 and whose supplier is another one
- **WHEN** a person or an agent compares the two versions
- **THEN** the answer has "Grams left" with 310, 140 and "g", and "Supplier" with both links and the titles of both pages
- **AND** no block has the lines of the file, and the other blocks keep their numbers

### Requirement: A comparison leaves nothing above the text untold

The lines above the text of a page SHALL NOT be among the blocks of a comparison if its properties say all that changed there. If something changed there that no property says, they MUST be among the blocks.

#### Scenario: Nothing that changed above the text goes untold

- **WHEN** a comment, a note behind a value, the order of the lines, the way a value is written, or a line that is no property changed above the text
- **THEN** the comparison has the lines above the text as a block, with what changed in them, and the properties too

### Requirement: A yes covers what moved below only if it was seen

A page that is out of date SHALL get a yes only together with what changed below it, old and new, beside its text. That yes SHALL also say that the page is still right, for exactly the versions that the person was shown and for no others. The program MUST NOT say on its own that a page is up to date.

#### Scenario: A corrected page that is out of date gets its yes

- **GIVEN** an approved page that rests on a value, a newer version of that value, and a correction of the page by someone who may not approve
- **WHEN** a person who may approve sees the correction and the old and the new value, and says yes with the versions that they were shown
- **THEN** the page is approved and no longer out of date, and all its versions and both decisions stay

#### Scenario: Something below changes after it was shown

- **GIVEN** such a page on the screen of a person
- **WHEN** a value below it changes again, and then the person says yes
- **THEN** the yes is refused, nothing is written, and the page stays out of date

#### Scenario: A yes that does not say what was seen

- **WHEN** a program says yes to a page that is out of date and names none of what moved
- **THEN** the page stays out of date

#### Scenario: What moved is not on the screen yet

- **GIVEN** a page that is out of date
- **WHEN** a person opens it, or comes to it in Today, and the comparison with what moved is not there yet
- **THEN** no yes can be pressed before all of it is there

#### Scenario: Something below is closed to the person

- **GIVEN** a page that is out of date because of something that this person may not read
- **WHEN** they open the page, or say yes with what they were shown
- **THEN** the page says that something changed which they may not read, without its name, title or value, and the yes is refused and writes nothing

#### Scenario: The yes is refused after all

- **GIVEN** a yes with all that moved, for which the page was written anew with what is below it now
- **WHEN** the yes itself is then refused
- **THEN** the new version waits for a yes, for this person and for others, and the approved version stays the one from before

### Requirement: Today leads to what agents learned

Today SHALL say in one quiet line that agents learned something that nobody approved yet, and lead to it. It counts as nothing that waits, because nothing waits for it. While the line stands there, or it is not known yet whether it will, Today MUST NOT say that nothing waits.

#### Scenario: An agent wrote down a tip

- **GIVEN** a tip of an agent that nobody approved or refused
- **WHEN** a person who may approve opens Today
- **THEN** the line stands there and leads to the tips, also if many older proposals lie there, and it is gone after a yes or a no

#### Scenario: Only a tip lies there

- **GIVEN** a tip that nobody decided on, and nothing that waits
- **WHEN** a person who may approve opens Today
- **THEN** the line of the tip stands there without "Nothing waits for you", and what they put aside still stands there too

### Requirement: A no reaches the agent that wrote it

An agent SHALL find in its inbox each no of a person to the newest version of what it wrote, with the words of that person quoted as theirs. It is no task. A no that opened the task again is told by that task alone.

#### Scenario: A no to a change outside a task

- **GIVEN** a page that an agent changed without a task
- **WHEN** a person says no and why
- **THEN** the inbox of that agent has the page, the version, who said no and their words, and no task was made. No other agent finds it in its inbox

#### Scenario: The agent hands in something better

- **GIVEN** such a no
- **WHEN** the agent writes a newer version, the no is taken back, or a week is over
- **THEN** its inbox does not have the no any more

#### Scenario: A no that opened a task again

- **GIVEN** a result that a task needs a yes for
- **WHEN** a person says no to it
- **THEN** the task is ready again with the words of the no, and the inbox does not tell the no a second time
