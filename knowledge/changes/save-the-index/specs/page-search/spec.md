# Spec Delta

## Purpose

Which pages a person or an agent finds with some words, in any language and however the words are typed, and in which order.

## ADDED Requirements

### Requirement: Words are found however they are typed
Search SHALL find a page that has every given word in its title, its address or its text. Capitals, accents, the stroke of "đ" and the width of letters MUST NOT matter, nor whether an accent is stored as a sign of its own. Signs that are no letters or digits separate words, and the answer MUST name those that it left out.

#### Scenario: Someone types without accents
- **GIVEN** pages with "đường", "Đà Nẵng" and "Ångström"
- **WHEN** someone searches for `duong`, `da nang` and `angstrom`
- **THEN** each finds its page, and so do the words with their accents

#### Scenario: One word is missing
- **WHEN** someone searches for two words, and no page has both
- **THEN** nothing is found, and the answer does not offer pages with one of them as if they fitted

#### Scenario: There is only a sign
- **WHEN** someone searches for `+` or for spaces
- **THEN** the answer is empty and no error, and it does not list every page

#### Scenario: A name has signs in it
- **GIVEN** pages about C, C++ and C#
- **WHEN** someone searches for `C++`
- **THEN** pages with a word that begins with "c" are found, and the answer says that `+` was left out

### Requirement: Languages without spaces are searched too
Chinese and Japanese signs SHALL be found in the order in which they were typed, also a single one, and also inside a longer row. Words of scripts whose letters carry signs, such as Thai and Hindi, MUST stay whole.

#### Scenario: Two signs in a sentence
- **GIVEN** a page with 東京都の会議室
- **WHEN** someone searches for `会議`, `東京` or `室`
- **THEN** each finds the page, and `議会` does not

#### Scenario: Latin letters stand beside them
- **GIVEN** a page with "iPhone手机"
- **WHEN** someone searches for `iphone` or `手机`
- **THEN** both find it

#### Scenario: A Hindi word
- **GIVEN** a page with "हिन्दी भाषा"
- **WHEN** someone searches for `भाषा`
- **THEN** it finds the page

### Requirement: A part of a word is enough
Three or more letters SHALL also be found inside a word. One or two letters are found at the start of a word. If a part stands in so many different words that not all are looked at, the answer MUST say that it is not complete.

#### Scenario: A long German word
- **GIVEN** a page with "Reisekosten"
- **WHEN** someone searches for `kosten`
- **THEN** it finds the page

#### Scenario: A very common part
- **WHEN** someone searches for three letters that stand in thousands of different words
- **THEN** the answer comes in time and says that it is not complete

### Requirement: The best page comes first, and always in the same order
Pages with all words in the title SHALL come first, then those with all in title and address, then the others. In each of these, a page whose approval holds comes first, then the title decides, then the address. The order MUST NOT depend on how the index came to be.

#### Scenario: The title counts most
- **GIVEN** a page named "Lawn" at `notes/grass`, one titled "Grass and trees", and one that only mentions grass
- **WHEN** someone searches for `grass`
- **THEN** they come in the order: title, address, text

#### Scenario: An approved page and a draft of an agent
- **GIVEN** two pages with the word in the title, one of them approved
- **WHEN** someone searches
- **THEN** the approved one is first

### Requirement: Search shows only what there is
A page in the trash, or one that is wrong or superseded, SHALL NOT be found. A page SHALL be found by the words of its newest version, and not by words that only an older version has. The answer SHALL show the line with the most of the words.

#### Scenario: A page loses a word
- **GIVEN** a page that someone found by a word
- **WHEN** the word is taken out, and someone searches again
- **THEN** the page is not found

#### Scenario: A page comes back from the trash
- **WHEN** a page goes to the trash, and later comes back
- **THEN** it is not found in between, and is found afterwards
