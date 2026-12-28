# Spec Delta

## Purpose

One page where people see what they want from agents, what counts without asking, and what always needs a person, and from which they can stop and correct it.

## ADDED Requirements

### Requirement: Policies are shown as what they are
The page SHALL list the policies of a space that hold now, with for whom, until when, and who approved them. Only an approved page below `policies` MUST count as a policy, and no other page of a place with power. Policies that begin later and those that have ended MUST be shown apart from those that hold now, with their dates. The page MUST say that agents get them and that no program checks them.

#### Scenario: A newer version waits
- **GIVEN** an approved travel policy, and a newer version by an agent
- **WHEN** a person who may approve opens the page
- **THEN** the approved one is listed as the one that holds, and the newer one is under "Waits for you"

#### Scenario: A page calls itself a policy
- **GIVEN** a page from a connector that says it is the company policy
- **WHEN** someone opens the page
- **THEN** it is not among the policies

#### Scenario: The handbook is no policy
- **GIVEN** an approved page of the handbook, and an approved page below `policies`
- **WHEN** someone opens the page
- **THEN** only the second is among the policies

#### Scenario: A policy begins later
- **GIVEN** an approved policy that begins on 1 March
- **WHEN** someone opens the page on 28 December
- **THEN** it is not among those that hold now, and stands under "Later" with 1 March

#### Scenario: A policy has ended
- **GIVEN** an approved policy whose last day was 27 December
- **WHEN** someone opens the page on 28 December
- **THEN** it is not among those that hold now, and stands under "Ended" with 27 December

#### Scenario: A date is wrong
- **GIVEN** an approved policy whose last day is written as "soon"
- **WHEN** someone opens the page
- **THEN** the policy is listed, and the line says that its last day cannot be read

### Requirement: The page is the way to all of them
The page SHALL say how many more pages there are in `policies` that it does not name, and lead to them. Someone who may write SHALL be able to begin a policy there. It MUST NOT hold before a yes, whoever begins it.

#### Scenario: Not every page there is a policy
- **GIVEN** a page below `policies` that a person refused, and a new one by someone who may not approve
- **WHEN** the one who wrote the new one opens the page
- **THEN** neither is among the policies, and the page says that there are 2 more and leads to them

#### Scenario: Someone begins a policy
- **GIVEN** an approved policy "Travel"
- **WHEN** a person who may approve begins another one with the same name
- **THEN** the first stays as it is, and the new one has an address of its own and waits for a yes

### Requirement: The page of a policy says which version holds
As long as an approved version of a policy holds, its page SHALL say so where a newer version stands, and lead to the one that holds. A no to a newer version and the move to the trash MUST NOT look as if they ended the policy. The way above the title SHALL lead back to the page of all policies.

#### Scenario: A newer version stands there
- **GIVEN** the policy "Travel", approved by Ana, and a newer version
- **WHEN** a person opens its page, before and after a no to the newer version
- **THEN** it says both times that the version that Ana approved holds, and leads to it

#### Scenario: The approved version is opened
- **GIVEN** the same policy
- **WHEN** a person opens the approved version
- **THEN** the page says that this is the version that holds, and not how it was then

#### Scenario: A policy is in the trash
- **GIVEN** a policy that an agent moved to the trash
- **WHEN** a person opens its page before anyone said yes to that
- **THEN** it says that the policy holds until a person says yes

#### Scenario: Someone goes back to all of them
- **WHEN** a person presses "Policies" above the title of a policy
- **THEN** the page of all policies opens

### Requirement: A mandate is shown in words that it really follows
Each mandate SHALL be shown in plain words made from the mandate itself: what it covers, each check with its limit, its limit for a day and its last day. A part for which there are no words MUST be shown as it is written, and MUST NOT be left out.

#### Scenario: A check that the page does not know
- **GIVEN** a mandate with a kind of check that is newer than the page
- **WHEN** a person opens it
- **THEN** the check is shown with its own text, and the page says that it cannot explain it

#### Scenario: Nobody looked
- **GIVEN** a mandate with no corrections, of whose sample of 40 a person looked at 3
- **WHEN** a person opens it
- **THEN** both numbers stand together

### Requirement: Policies stand beside the mandate
A mandate SHALL name the policies that hold where it works. The page MUST NOT say that they agree or disagree.

#### Scenario: A policy speaks about prices
- **GIVEN** a policy that holds for `buying`, and a mandate for prices below `buying`
- **WHEN** a person opens the mandate
- **THEN** the policy is named, and nothing is said about whether they fit

### Requirement: The fixed rules come from the code
The page SHALL list each rule that the server applies and that needs a person, such as the places with power, that no agent approves, the handbook of an agent, work that waits for a person, and moving a page that ever got a yes. A rule that no code applies MUST NOT be listed. Each rule MUST stand beside the code that applies it, and one list collects them. If a rule is added without words for the page, a test MUST fail.

#### Scenario: A place gets power
- **WHEN** someone adds a place with power and no words for it
- **THEN** a test fails and names the place

#### Scenario: A rule that is no place
- **WHEN** someone takes the words away from the rule about moving an approved page
- **THEN** a test fails and names the rule

### Requirement: A new mandate begins with a sentence
A person SHALL be able to say in their own words what may count without them. An agent makes a mandate of it. Before the yes the page MUST show the sentence, the mandate in words, and what it would have done in the last 30 days, with each change that a person had refused or corrected.

#### Scenario: One of them had been refused
- **GIVEN** a sentence of a person, and a mandate that an agent made of it
- **WHEN** it would have accepted 45 of 50 changes, with one that a person had refused
- **THEN** the page says 45 of 50, and shows the refused one before the button for the yes

#### Scenario: A person wants it different
- **GIVEN** a mandate that waits for a yes
- **WHEN** a person writes what should be different
- **THEN** an agent gets that as a task, and nobody can say yes before the new version and what it would have done are shown

#### Scenario: No agent is there
- **WHEN** a person sends a sentence, and no agent of the space can take it
- **THEN** the page says so, the sentence is kept as a task, and nothing counts by itself

### Requirement: A person can stop it from here
A person who may approve SHALL be able to pause one mandate or all, and to take back what one accepted since a day. Before taking back, the page MUST say how many, what rests on them, and what stays because someone changed it since.

#### Scenario: Pause all
- **WHEN** a person presses "Pause all"
- **THEN** no change is accepted after that, and each mandate says who paused it and when

#### Scenario: One of them goes on
- **GIVEN** mandates that were all paused together
- **WHEN** a person lets one go on
- **THEN** only that one accepts again

#### Scenario: Another day
- **GIVEN** a mandate that accepted 12 changes since 21 December and 2 today
- **WHEN** a person who takes back chooses today in place of 21 December
- **THEN** the page says 2, and only these are taken back

#### Scenario: Something changed in between
- **GIVEN** a person who sees that 39 changes will be taken back
- **WHEN** another person corrects one of them before the second press
- **THEN** nothing is taken back, and the page shows the new number and asks again

#### Scenario: More was accepted in between
- **GIVEN** a person who sees that 12 changes will be taken back
- **WHEN** the mandate accepts 3 more before the second press
- **THEN** the 12 are taken back, the 3 stay, and the answer names them

#### Scenario: What waits because of one mandate
- **GIVEN** two mandates that each left a change to a person
- **WHEN** a person opens one of them
- **THEN** only the change that this one left stands there, with its reason

#### Scenario: Two mandates left the same change
- **GIVEN** a change that two mandates left to a person, each for a reason of its own
- **WHEN** a person who may read both opens each of them
- **THEN** the change stands with both, each time with the reason of that mandate
- **AND** who may read only one of them finds it there, with no word of the other

#### Scenario: An agent tries
- **WHEN** an agent calls to pause, go on, take back or approve
- **THEN** it is refused, and nothing changed

### Requirement: The page tells nobody what they may not see
Names, numbers, reasons and lists SHALL be made only from what the reader may read. The page MUST give no sign that there is more.

#### Scenario: A mandate for a closed space
- **GIVEN** a mandate that covers only `money`, of which Ben is no member
- **WHEN** Ben opens the page, the map, and the address of that mandate
- **THEN** he gets the same as if it had never been

#### Scenario: Who sees a mandate sees all of it
- **GIVEN** a mandate that paused after three corrections
- **WHEN** Ben, who may read where it works, opens it
- **THEN** he sees the three corrections, the reason and the limit for a day

### Requirement: The page has a beginning
Before there is a mandate, the page SHALL say that every change waits for a person, and how to begin. As long as the server has no mandates, the page SHALL be called "Policies" and MUST NOT speak of them.

#### Scenario: No mandate yet
- **WHEN** a person opens the page of a space without mandates
- **THEN** it says that nothing happens without asking, and offers to write a sentence

### Requirement: Any accepted change shows its way
From each accepted change the page SHALL reach its source with the quote, the writer, each check with its numbers, the mandate with its version, and the person who gave it.

#### Scenario: Someone asks why a price counts
- **WHEN** a person presses an accepted price
- **THEN** all five stand there in this order, and the page says that no person approved the price

### Requirement: Agents know what may count
The map of a place SHALL name the mandates that cover it and by which a change can count now, beside the rules that hold there, and say what they cover. One that another mandate holds, around it or inside it, MUST NOT be among them. It MUST NOT give an agent their limits. It MUST name at most three, and how many more the reader may see.

#### Scenario: An agent begins a task
- **GIVEN** a mandate that covers `buying`, and one that is paused
- **WHEN** an agent asks for the map of `buying`
- **THEN** it gets the name of the first and what it covers, without its limits, and not the paused one

#### Scenario: One stands inside another that is paused
- **GIVEN** a mandate inside another one that covers all of it
- **WHEN** a person pauses the outer one, and an agent asks for the map
- **THEN** neither is there, and both are back when the outer one goes on

#### Scenario: Nobody can read one of them
- **GIVEN** a mandate inside another one, and the file of one of the two is lost
- **WHEN** an agent asks for the map
- **THEN** neither is there

#### Scenario: Many mandates
- **GIVEN** a place with 40 mandates
- **WHEN** an agent asks for its map
- **THEN** it gets three and "37 more", and the map is no longer than its limit
