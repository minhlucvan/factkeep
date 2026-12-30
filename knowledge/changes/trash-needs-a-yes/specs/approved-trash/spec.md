# Spec Delta

## ADDED Requirements

### Requirement: An approved page stays until a person says yes
If a person approved a page and that yes still counts, a request to put the page into the trash SHALL move nothing when it comes from an agent, or from a person who may not approve. The page MUST stay in every list, in search and at its address with the words that it had, and one line in Today SHALL ask whether it may go. This MUST hold for every door of the server.

#### Scenario: An agent throws away an approved page
- **GIVEN** an approved page and one that nobody approved
- **WHEN** an agent throws away both, once by each door
- **THEN** the second is in the trash. The first is in the lists and in search with its words, a new space reads the same, and Today asks one time whether it may go

#### Scenario: An agent asks twice
- **GIVEN** an approved page that an agent wants in the trash
- **WHEN** the agent throws it away again
- **THEN** there is no new version, and still one line in Today

#### Scenario: A mandate leaves approved pages to a person
- **GIVEN** a mandate that accepts what agents write in a folder, and not what people approved
- **WHEN** an agent throws away an approved page there
- **THEN** the page stays, and a person is asked as without a mandate

### Requirement: A person can leave the trash to agents
Who may approve SHALL be able to say, with a mandate for a place that also covers what people approved, that agents throw away approved pages there without asking. The sentence that a person says yes to MUST name the trash. Such a page SHALL count as a change that the mandate accepted, with its limits, its checks and the way to take it back. What a person said no to MUST NOT go by a mandate as long as its words are the same. What a person threw away MUST NOT come back by a mandate.

#### Scenario: A mandate lets approved pages go
- **GIVEN** a mandate for a folder that also covers what people approved
- **WHEN** an agent throws away an approved page there
- **THEN** the page is in the trash at once, the answer says that nothing waits, Today asks nothing, and the page stands with what the mandate accepted

#### Scenario: A person takes it back
- **GIVEN** an approved page that went into the trash by a mandate
- **WHEN** a person takes that back
- **THEN** the page stands there again with its words, and counts as approved

#### Scenario: The mandate has no room left
- **GIVEN** a mandate for a folder that also covers what people approved, for one change a day
- **WHEN** an agent throws away two approved pages there in one step
- **THEN** one is in the trash, and the other stays until a person says yes

#### Scenario: A person said no before
- **GIVEN** an approved page that a person kept with a no, and a mandate given after that for its folder, which also covers what people approved
- **WHEN** an agent throws the page away again
- **THEN** the page stays, and a person is asked

#### Scenario: A folder with both kinds
- **GIVEN** a folder with an approved page, one that nobody approved, and one that already waits
- **WHEN** an agent throws away the folder
- **THEN** the answer names the one that went and, apart from it, the two that wait

### Requirement: Everything else goes at once
A page without a yes that counts SHALL go into the trash at once for everybody who may write, but for an agent neither the page of open work nor a plan in which a person wrote. So SHALL each page that a person throws away who may approve.

#### Scenario: A person who may not approve
- **GIVEN** an approved page
- **WHEN** a person who may write and not approve throws it away, and then one who may approve does
- **THEN** after the first it stays and Today asks, and after the second it is in the trash

### Requirement: The answer of a person ends the question
A yes SHALL put the page into the trash in the same commit, with the words that the person saw, and no older version MUST work in its place. A no SHALL leave the page with the words that it had and with the yes that it had, without a reason, and what waited for a yes before the question SHALL wait again. After either answer Today MUST NOT ask any more. The question MUST end too when somebody changes the page.

#### Scenario: A person says yes
- **GIVEN** an approved page that an agent wants in the trash
- **WHEN** a person who may approve says yes in Today
- **THEN** the page is in the trash and in no list, nothing waits, and a policy like that holds no more

#### Scenario: A person says no
- **GIVEN** an approved page that an agent wants in the trash
- **WHEN** a person who may approve says no, without a reason
- **THEN** the page has the same words and counts as approved, nothing waits, and Today asks again only if someone changes it or throws it away again

#### Scenario: Something waited already
- **GIVEN** an approved page with a newer version that waits for a yes, and an agent that then throws the page away
- **WHEN** a person says no to that
- **THEN** the newer version waits for a yes as before

#### Scenario: Someone changes the page meanwhile
- **GIVEN** an approved page that an agent wants in the trash
- **WHEN** a person changes a word in it
- **THEN** nobody asks about the trash any more, and an answer to the older version is refused as a conflict

#### Scenario: Someone says yes beside the question
- **GIVEN** an approved page that an agent wants in the trash
- **WHEN** a program writes a decision about it as a plain fact, or a person says that the page is still right
- **THEN** it is refused, nothing changes, and the refusal says where to answer

### Requirement: What a person threw away comes back with a yes
A page that a person put into the trash SHALL come out of it by an agent only after a yes in Today, and MUST stay in the trash until then. With a yes to a page that had been approved it SHALL count as approved. A page that an agent put there itself SHALL come back at once.

#### Scenario: An agent brings back what a person threw away
- **GIVEN** a page that a person put into the trash
- **WHEN** an agent takes it out
- **THEN** it stays in the trash and Today asks. After a yes it is back with its words. After a no it stays in the trash, and nothing waits

#### Scenario: An agent brings back its own
- **GIVEN** a page that nobody approved and that an agent put into the trash
- **WHEN** the agent takes it out
- **THEN** it is back at once, and nothing waits

#### Scenario: An agent writes other words over the trash
- **GIVEN** a page that a person put into the trash
- **WHEN** an agent pushes new words to it
- **THEN** it is refused, with the advice to bring the page back first

### Requirement: The journal tells both apart
The journal SHALL say of a page that waits that somebody wants it in the trash, or back from there, and not that it went. After a no it SHALL say that the page stays.

#### Scenario: One went and one waits
- **GIVEN** an approved page, and another one that nobody approved
- **WHEN** an agent throws away both in one commit, and a person says no to the first
- **THEN** the journal has the second as moved to the trash, the first as one that the agent wants there, and then that it stays

### Requirement: Nobody writes the question by hand
The mark of such a question SHALL be written only by the server. If a version that someone sends has it, the server MUST take it away.

#### Scenario: A program sends the mark
- **WHEN** an agent or a person pushes a page that has the mark
- **THEN** the page is stored without it, and Today does not ask about the trash
