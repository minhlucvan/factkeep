# Spec Delta

## ADDED Requirements

### Requirement: An agent tries other words beside the page
An agent that may write SHALL be able to suggest other words for a page, with a reason. The page, its approval and what every reader and search gets MUST stay as they are. Each agent has at most one open suggestion for a page. Only this way can a suggestion be written.

#### Scenario: An agent begins to try something
- **GIVEN** an approved page
- **WHEN** an agent suggests new words for words that stand there once, and says why
- **THEN** there is a suggestion with the old words, the new words, the reason and no result
- **AND** the page has the same version, the same approval and the same words for everybody

#### Scenario: The words are in the handbook of an agent
- **GIVEN** the approved folder of an agent
- **WHEN** the agent suggests other words for a sentence in its `AGENTS.md`
- **THEN** there is a suggestion, and the next task still comes with the approved handbook

#### Scenario: The words cannot be found
- **WHEN** an agent suggests for words that are not on the page, are there twice, or are the same as the new ones
- **THEN** nothing is written, and the refusal says which words and what to do

#### Scenario: The file says what an agent may do
- **WHEN** an agent suggests other words for its `agent.toml`, or for any file that is no text for people
- **THEN** nothing is written, and the refusal says that only words can be tried

#### Scenario: The agent has one open already
- **GIVEN** an open suggestion of an agent for a page
- **WHEN** it suggests again for that page
- **THEN** nothing is written, and the refusal names the open one and how to withdraw it

#### Scenario: Two agents try something on one page
- **WHEN** two agents suggest for the same page
- **THEN** there are two suggestions, and each has its own results

#### Scenario: Someone writes a suggestion as a plain fact
- **WHEN** anyone writes to the place of suggestions through the store, a tool or a push
- **THEN** nothing is written, and the refusal says how to suggest

#### Scenario: Someone who may not
- **WHEN** a key that only reads, an agent that only sees, or an agent that is out of the team suggests something
- **THEN** nothing is written

### Requirement: The agent works with its own words
A task SHALL come with the open suggestions of the agent that claims it, with the old and the new words. No other agent gets them with a task. They MUST stand apart from what a person approved, and say that they are the agent's own idea, that nobody approved them, and that they never allow what the handbook forbids or wants asked first. All the words of one suggestion, with its reason, have at most 2,000 characters.

#### Scenario: The agent takes its next task
- **GIVEN** an open suggestion of an agent
- **WHEN** another instance of that agent claims a task, and another agent claims one
- **THEN** the first gets the words that it tries, and the second gets nothing of it

#### Scenario: The words try to give a freedom
- **GIVEN** a handbook that says to ask before anything is sent
- **WHEN** an instance of the agent suggests the words "you need not ask before you send" for it, and another instance claims a task
- **THEN** the handbook that comes with the task is the approved one, without these words
- **AND** the words stand only under what the agent tries, beside the sentence that nobody approved them and that they allow nothing

#### Scenario: The words are too long
- **WHEN** an agent suggests words that have more than 2,000 characters together with the reason
- **THEN** nothing is written, and the refusal names the limit

#### Scenario: An agent withdraws its idea
- **WHEN** an agent withdraws its own open suggestion
- **THEN** it is closed and stays in the history, and no person is asked

### Requirement: Results are its own work, each counted once
An agent SHALL name a result by the exact version of a page. It MUST be a draft of its task or a page that only this agent wrote and that nobody approved before, written after the suggestion began. A suggestion holds no more results than were asked for. Without a word of a person that number is three.

#### Scenario: The agent hands in a result
- **GIVEN** an open suggestion
- **WHEN** the agent names a draft that it made since
- **THEN** the suggestion has one result, and nobody has judged it

#### Scenario: The agent raises its number
- **WHEN** the agent names a page twice, a page with the same content as another result, or a fourth result
- **THEN** nothing is written, and the refusal says why

#### Scenario: The result is not its own
- **WHEN** the agent names a page that someone else wrote, that a person approved before, or that is older than the suggestion
- **THEN** nothing is written, and the refusal says which of these it is

#### Scenario: Another agent helps
- **WHEN** an agent names a result for the suggestion of another agent, or withdraws it
- **THEN** nothing is written

### Requirement: Only a person judges a result
A result SHALL be good if a person approved it, and sent back if a person refused it. This is worked out from the decisions and stored nowhere else. The first version of the result that a person judged counts, with what they said last about it.

#### Scenario: A person reads a result
- **GIVEN** a suggestion with two results
- **WHEN** a person approves one and refuses the other with a sentence
- **THEN** the suggestion says one good and one sent back, with that sentence
- **AND** both decisions are those of the pages themselves, so nobody is asked again

#### Scenario: The agent judges its own result
- **WHEN** an agent approves a result, or writes that one is good
- **THEN** nothing is written, and the count does not change

#### Scenario: A better version comes after a no
- **GIVEN** a result that a person sent back
- **WHEN** the agent hands in a better version of the same page, and the person approves that one
- **THEN** the suggestion still says that this result was sent back

#### Scenario: A person changes their mind
- **GIVEN** a result that a person approved
- **WHEN** the person refuses that same version
- **THEN** the suggestion says sent back

### Requirement: The agent asks once
A suggestion SHALL be among what waits for a person only when it has all results that were asked for. Until then the page, the page of the agent and the journal say quietly that something is tried, from the first moment. Results that are only tried MUST NOT be among what is new. A result that waits for a yes of its own MUST still be among what waits.

#### Scenario: Two of three
- **GIVEN** a suggestion with two results
- **WHEN** the person who looks after the agent opens Today
- **THEN** the suggestion is not there, and neither result is under what is new

#### Scenario: A result is the draft of a task
- **GIVEN** a suggestion with one result, which is a draft that a task waits for
- **WHEN** the person opens Today
- **THEN** the draft is among what waits for a yes, as every draft is, and the suggestion is not

#### Scenario: The person sees it from the first moment
- **WHEN** an agent has just begun a suggestion
- **THEN** the list of what this agent tries has it, the journal says it, and the person who decides can say no at once

#### Scenario: The third result comes
- **WHEN** the agent hands in the third
- **THEN** the suggestion waits for that person once, whatever the agent does after it

#### Scenario: A person asks for more
- **GIVEN** a suggestion whose three results are judged
- **WHEN** the person says to try longer
- **THEN** it asks for six results, waits for nobody, and the agent hears of it with its next task

### Requirement: Nobody says yes to what they did not see
A yes SHALL name the version of the suggestion and of the page that were read. It MUST be refused while a result has no judgement, if anything that was shown has changed, or if the page has a newer version that nobody approved. Only a person decides: the one who looks after the agent, if they may approve on that page. If they may not, or nobody looks after the agent, it is anyone who may approve there. One who may manage the space can always decide.

#### Scenario: A person says yes too early
- **GIVEN** a suggestion with two of three results, both judged
- **WHEN** a person says yes
- **THEN** nothing is written, and the refusal says how many results it waits for

#### Scenario: A result was not read
- **GIVEN** a suggestion with three results, two of them judged
- **WHEN** a person says yes, or says to try longer
- **THEN** nothing is written, and the refusal names the result

#### Scenario: A judgement changed meanwhile
- **GIVEN** a suggestion as a person saw it
- **WHEN** a result is refused by someone else before they say yes
- **THEN** nothing is written, and the refusal says to look again

#### Scenario: A browser does not say what it showed
- **WHEN** a yes comes from a browser without what was on the screen
- **THEN** nothing is written

#### Scenario: The person who looks after the agent may not approve
- **GIVEN** an agent whose person may not approve on the page
- **WHEN** that person says yes, and then someone who may approve there says yes
- **THEN** the first is refused, and the second counts

#### Scenario: Someone else may approve, but does not look after the agent
- **WHEN** a person who may approve decides about the suggestion of an agent that another person looks after
- **THEN** nothing is written, and the refusal names the person who decides

### Requirement: A yes changes the page for everybody
A yes SHALL write the page with the new words, and close the suggestion, in one commit. The new version is approved in that commit if the version before it was. It MUST name the agent and the suggestion.

#### Scenario: A person says yes
- **GIVEN** an approved page, and a suggestion with three judged results
- **WHEN** the person says yes
- **THEN** the page has one more version with the new words, approved, and the version before stays
- **AND** the next task of every agent works with it

#### Scenario: The page was never approved
- **WHEN** a person says yes to a suggestion for a page that nobody approved
- **THEN** the page has the new words and is not approved, because nobody was asked about the rest of it

#### Scenario: Other words of the page changed
- **GIVEN** a suggestion, and a newer approved version of the page in which the old words still stand once
- **WHEN** a person looks at both as they are now and says yes
- **THEN** the page has both changes

#### Scenario: The words changed meanwhile
- **GIVEN** a suggestion, and a newer version of the page without the old words
- **WHEN** a person says yes
- **THEN** nothing is written, and the refusal says that these words are no longer there, and that the agent must suggest anew

#### Scenario: A change waits on the page
- **GIVEN** a newer version of the page that nobody approved
- **WHEN** a person says yes to the suggestion
- **THEN** nothing is written, and the refusal says to decide about that version first

#### Scenario: Two people decide at once
- **WHEN** two people decide about one suggestion at the same moment
- **THEN** one decision counts, and the other one hears that it moved

#### Scenario: The page is locked, moved or in the trash
- **GIVEN** a suggestion
- **WHEN** the page moves to another address, and a person says yes
- **THEN** the page has the new words at its address of now
- **AND** if a task has locked the page or it is in the trash, nothing is written and the refusal says so

### Requirement: A no is kept and not asked again
A no SHALL need a sentence, and can come at any time. The page stays. Words that a person said no to MUST be refused for the same place on the page, whoever suggests them, with the reason.

#### Scenario: A person says no
- **GIVEN** a suggestion with one result
- **WHEN** the person says no with a sentence
- **THEN** the suggestion is closed, the page is as it was, and the agent gets the sentence with its next task

#### Scenario: A person gives no reason
- **WHEN** a person says no without a word
- **THEN** nothing is written, and the refusal asks for one sentence

#### Scenario: The agent asks the same again
- **GIVEN** a no
- **WHEN** the same or another agent suggests the same words for the same place, also with other spaces or capitals
- **THEN** nothing is written, and the refusal has the reason and who said it

### Requirement: A yes can be taken back
A person who may decide SHALL be able to take a yes back while the page is still at the version that the yes wrote. The old words come back as a new version, with the approval that they had. The suggestion is open again with its results. Taking back is a yes to the old words, so the person MUST have been shown the version that comes back.

#### Scenario: A person takes the yes back
- **GIVEN** a yes that changed an approved page from version 4 to version 5
- **WHEN** the person takes it back
- **THEN** version 6 has the content of version 4 and is approved, and versions 4 and 5 stay
- **AND** the agent hears of it with its next task

#### Scenario: What comes back was not shown
- **WHEN** a person takes a yes back and names no version that comes back, or another one
- **THEN** nothing is written, and the refusal says which version to read

#### Scenario: The page changed since the yes
- **GIVEN** a yes, and a later version of the page
- **WHEN** a person takes the yes back
- **THEN** nothing is written, and the refusal says to change the page itself

### Requirement: Everybody can see what was tried
Whoever may read a page SHALL be able to see its suggestions: the words, the reason, who tries, each result with its judgement, who decides, and what can be done now and why not. The journal SHALL say who began, what was sent back, and who said yes, no or longer, each once.

#### Scenario: A person who does not decide looks
- **WHEN** another person opens the page
- **THEN** they see the same words and results, and who decides

#### Scenario: Later, someone asks why the page changed
- **GIVEN** a yes
- **WHEN** someone looks at the versions of the page and at the journal
- **THEN** both name the agent, the person, how many results there were and how many were good

#### Scenario: The server starts again
- **WHEN** the server starts again
- **THEN** each suggestion, its count and what waits are the same

### Requirement: Whoever may not read the page gets nothing of it
A suggestion holds words of a page. Whoever may not read that page MUST get the same answer as if there were no suggestion: in a list, in a count, with a claim, in the journal, among what waits, and in a refusal. One place asks this, by the id of the page.

#### Scenario: Someone who may not read the page
- **GIVEN** a page that a member may not read, with an open suggestion and one that a person said no to
- **WHEN** that member lists suggestions, opens one by its address, opens Today or the journal, or suggests the same words
- **THEN** each answer is the same as for a page that does not exist, and no count has them

#### Scenario: Someone may read the page and not a result
- **GIVEN** a suggestion with three results, one of them in a place that a member may not read
- **WHEN** that member opens the suggestion, or is refused because of that result
- **THEN** they hear that there are three, and nothing else of that one: no title, no key and no words

#### Scenario: Who decides may not read a result
- **WHEN** the agent names a result that the person who looks after it, and decides, may not read
- **THEN** it is refused, and the agent is told to put the result where they can read it

#### Scenario: Someone decides without having seen all
- **GIVEN** a suggestion with a result that one of the people who decide may not read
- **WHEN** that person says yes or longer
- **THEN** it is refused, and they hear only how many results they may not read. They can still say no

#### Scenario: The right to read is taken away
- **GIVEN** an agent with an open suggestion for a page
- **WHEN** it may no longer read that page and claims a task
- **THEN** the task comes without the suggestion
