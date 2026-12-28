# Spec Delta

## ADDED Requirements

### Requirement: What is newest only moves forward
The app SHALL keep what the server said by page and version, with the commit that the answer stood at. An answer from an earlier commit MUST never replace a newer one, however late it arrives. After a person's own save, the page SHALL not go back to what stood there before.

#### Scenario: An old answer comes late
- **GIVEN** a page that was asked for twice, and changed between the two
- **WHEN** the first answer arrives after the second
- **THEN** the page still shows the newer version, and so does every list with it

#### Scenario: A person sees their own save
- **GIVEN** a list whose answer is older than a save
- **WHEN** a person saves a value and opens that list
- **THEN** the list has the new value, or says that it is still being brought up to date. It never shows the old value as the newest

### Requirement: What is on its way is seen
A changed text or property SHALL be shown at once and marked as not saved yet, until the server has it. Each act has its own number, so that sending it again does it once. A yes, a no, a right, a login and a move to the trash MUST only be shown as done after the server said so.

#### Scenario: The answer is lost
- **GIVEN** a change that the server stored, and whose answer never came
- **WHEN** the app sends it again
- **THEN** there is one new version, and the mark goes away

#### Scenario: A yes on a slow line
- **WHEN** a person says yes and the answer takes three seconds
- **THEN** the page says that it is being sent, and "Approved" stands there only after the answer

#### Scenario: Several changes to one page
- **WHEN** a person changes a page three times while the first change is on its way
- **THEN** the changes arrive in that order, and no change of theirs is taken for one of somebody else

### Requirement: A person decides a conflict
If the server refuses a change because someone was faster, the app SHALL keep both and show both, until the person chose. It MUST not send the change again by itself, and MUST not take it back in silence. Other pages go on being saved.

#### Scenario: Someone was faster on the same part
- **GIVEN** two people who changed the same paragraph
- **WHEN** the second change is refused, and its person goes to another page and comes back
- **THEN** both texts still stand there, and one line on every page says that a change waits for a choice

### Requirement: Typed words stay
Words in a box or in a page that are not sent yet SHALL stay when news arrives, when the page is drawn again and when the person goes to another page and back. Before a tab with such words closes, the browser SHALL ask.

#### Scenario: News arrives while a person types
- **GIVEN** a half-written question under a page, with the keyboard in it
- **WHEN** someone else changes that page
- **THEN** the words, the place of the cursor and the open parts are as before, and the page offers the new version

#### Scenario: The login ends while a person types
- **WHEN** the login ends, and the same person signs in again in another tab
- **THEN** the words are still there and can be sent. If another person signs in, they are gone

### Requirement: One line brings the news
All tabs of one browser SHALL share one open line for news where the browser allows it. If the line is held back or breaks, the app SHALL go on by asking and waiting, and MUST ask for everything that it may have missed. News says what changed, never the words.

#### Scenario: Eight tabs are open
- **GIVEN** eight tabs of one space, on a server that is reached without TLS and on one with TLS
- **WHEN** an agent changes a page
- **THEN** each tab in sight shows it within a few seconds, and opening another page in any tab is not held up

#### Scenario: A network holds the line back
- **WHEN** something between browser and server passes nothing on until the line closes
- **THEN** the app notices within 20 seconds, asks in the other way, and shows what changed meanwhile

#### Scenario: Any answer says that the server is back
- **GIVEN** a page that says that the server does not answer, and that waits before it asks for the news again
- **WHEN** the server answers something else, such as a list, also with a no
- **THEN** that sentence is gone before the answer is drawn, and the news are asked for once and at once. If they fail, the sentence is back, and the app waits as long as before. An answer of something before the server, or of a server that is too busy, changes nothing

### Requirement: Lost access empties the app
When a person signs out, or may no longer see a space, the app SHALL forget all that it knows of that space, in every tab. It SHALL say how many changes were not saved. Before a person signs out by themself with such changes, it SHALL ask.

#### Scenario: Someone is taken out of a space
- **GIVEN** two tabs with pages of a space, one of them in the background
- **WHEN** a manager takes this person out
- **THEN** within a few seconds no tab shows a title, a name or a word of that space, and going back in the browser brings none of them back

### Requirement: No page is kept on the disk
The app SHALL keep pages, answers and typed words only in the memory of the tab. It MAY keep its own scripts, and choices such as light or dark, in the browser.

#### Scenario: The next person at a shared computer
- **GIVEN** a person who read pages, wrote half a question and closed the browser
- **WHEN** someone looks into everything that the browser stored for this address
- **THEN** there are only files of the app, the choices of the look and what signing in needs

### Requirement: The address says where one is
The page, its version, the view of a collection, its conditions and its order SHALL stand in the address. The way back in the browser SHALL lead to the same place and height.

#### Scenario: A person shares what they see
- **GIVEN** a collection as a table with a condition and an order of one's own
- **WHEN** a person sends the address to another member
- **THEN** the other one sees the same view with the same condition and order, and the shared view of the collection has not changed

#### Scenario: A view asks for something that is gone
- **GIVEN** a view that filters by a property that a person removed
- **WHEN** someone opens it, or an address that asks for it
- **THEN** the app names the property and shows no rows as the answer. After a press it shows the pages without this condition
