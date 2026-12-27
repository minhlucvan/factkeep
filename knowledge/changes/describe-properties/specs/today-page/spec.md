# Spec Delta

## ADDED Requirements

### Requirement: Today is a page of each person
Each person SHALL have one page behind their Today, with a look, properties, words, versions and a star, as other pages have. It SHALL begin with the first thing that the person changes there, and until then nothing SHALL be stored. What Today lists MUST NOT be stored in it. It MUST NOT stand in a list, a number, the search, the news, the journal or what waits for a yes, for anybody.

#### Scenario: The first change
- **GIVEN** a person who never changed their Today
- **WHEN** they open it, and later give it a cover
- **THEN** the first writes nothing, the second makes version 1 with the cover and no other words, and no list, search, count, news or journal of anybody has one page more

#### Scenario: Two windows at once
- **WHEN** the same person gives it a cover in one window and a property in another, and neither was there before
- **THEN** one page has both

### Requirement: Nobody else writes on my Today
Only the person themselves SHALL write there, with their own key. Another person, also one who manages the space, and every agent, also one with a key of this person, MUST be refused, in every way that writes, moves or throws away. Nobody MUST be able to take the place before the person does.

#### Scenario: Somebody else tries
- **GIVEN** Ana, who has no page behind Today yet
- **WHEN** Ben, an agent, and a program with a key below that of Ana write there, by an action, by a tool, by a move of another page and by the calls of the store
- **THEN** each is refused, nothing stands there, and the first change of Ana makes version 1

#### Scenario: The space has such a page already
- **GIVEN** a space with an old page `people/ana/today` that has words
- **WHEN** Ana gives her Today a cover
- **THEN** the old page is unchanged and is found as before, and her Today has the cover and not these words

### Requirement: Today stays with its person
The page SHALL belong to the name of the key. A move in the tree MUST NOT change whose it is or make it end.

#### Scenario: The page of a person moves
- **GIVEN** Ana, with a cover on Today, and a page `people/ana` about her
- **WHEN** somebody moves `people/ana` to `team/ana`, or puts it into the trash
- **THEN** her Today is as before
