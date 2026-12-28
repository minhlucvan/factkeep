# Spec Delta

## ADDED Requirements

### Requirement: A mandate is a page with files
A mandate SHALL be one file set with one version, at `mandates/NAME` or `<space>/mandates/NAME`, with its properties in `mandate.toml` and its words in `README.md`. One yes MUST cover all files of that version. Only the properties decide. Only the approved version of the whole file set counts, at each save. If one of its files is missing, is newer than the program or cannot be read, the mandate MUST accept nothing.

#### Scenario: A person opens one
- **GIVEN** an approved mandate with words
- **WHEN** a person opens its page
- **THEN** the sentence made from its properties stands first, then the properties, then the words

#### Scenario: Only the words change
- **GIVEN** an approved mandate
- **WHEN** an agent hands in the same properties with other words
- **THEN** the new version waits for a person, and the approved one goes on

#### Scenario: The words promise more
- **GIVEN** an approved mandate that allows 20 percent, with words that say any price may count
- **WHEN** a price moves by 30 percent
- **THEN** the change waits

#### Scenario: The file is gone
- **GIVEN** an approved mandate whose `mandate.toml` cannot be read any more
- **WHEN** a change comes that it covered
- **THEN** the change waits, and the page of the mandate says why

#### Scenario: The file is newer than the program
- **GIVEN** an approved mandate with a property that this program does not know
- **WHEN** a change comes that it covered
- **THEN** the change waits, and the page names the property

#### Scenario: A save does not read the files
- **GIVEN** 100 approved mandates that were asked once
- **WHEN** 100 more changes come
- **THEN** no file of a mandate is read, and each save asks the store as often as with one mandate

#### Scenario: Scripts come too early
- **WHEN** someone hands in a mandate with a folder `scripts`
- **THEN** it is refused, and the answer says that this version runs no scripts
- **AND** neither the page nor the guide says that a mandate can run one

#### Scenario: An agent asks what it should know
- **GIVEN** an approved mandate, and a newer version that waits
- **WHEN** an agent reads the mandate before it writes
- **THEN** it gets the words of the approved version, marked as text about the place, with who wrote them

### Requirement: Nothing accepts a mandate but a person
A version of a mandate SHALL count only with the yes of a person who may approve, given at the place where it stands, to a version of which they were shown all files. Saving MUST NOT be a yes. No mandate MUST accept a change below `mandates`, by any way in. Outside of a `mandates` it MUST accept nothing.

#### Scenario: Every way in
- **GIVEN** an approved mandate for the whole space, for all agents
- **WHEN** a new mandate comes by a write, a push, a batch, a store over HTTP, a folder in step or a plugin
- **THEN** each waits for a person, and accepts nothing

#### Scenario: It is moved in
- **GIVEN** a file set outside of `mandates` that has a yes or was accepted, with a `mandate.toml`
- **WHEN** a person who may approve moves it, or a page above it, below `mandates`
- **THEN** it accepts nothing before a new yes there
- **AND** an agent that tries the same is refused

#### Scenario: It goes away and comes back
- **GIVEN** an approved mandate
- **WHEN** a person moves it out of `mandates` or puts it into the trash
- **THEN** it accepts nothing from that commit on, and what it accepted stays accepted
- **AND** if it comes back, it waits for a new yes

#### Scenario: A person saves it
- **GIVEN** a person who may approve
- **WHEN** they change the limit in place and save
- **THEN** the approved version goes on, and the new one counts only after they saw the sentence and all files and said yes

#### Scenario: A file changed since they looked
- **GIVEN** a person who was shown a version of a mandate
- **WHEN** an agent hands in a newer one before they say yes
- **THEN** the yes is refused, and the newer one is shown

#### Scenario: A file says that it is approved
- **GIVEN** a folder in step, and a mandate in it whose files say that a person approved it
- **WHEN** the folder is brought in
- **THEN** the mandate waits for a person

#### Scenario: An older version comes back
- **GIVEN** a mandate with an approved version 1 and an approved, narrower version 2
- **WHEN** somebody makes version 1 the newest again
- **THEN** version 2 goes on, and the new version waits for a yes

#### Scenario: A yes without a look
- **GIVEN** a person who may approve
- **WHEN** a yes comes from the app without what they were shown, or from a command without the version that they saw
- **THEN** it is refused, and the mandate accepts nothing

#### Scenario: A yes by command
- **GIVEN** a mandate that waits, and a person who may approve
- **WHEN** they run `factkeep approve` for it without `--saw`
- **THEN** nothing is decided, and the sentence, the properties, the words and the names of all files are printed, with the line that says yes to this version

#### Scenario: Saving and saying yes in one step
- **WHEN** a person who may approve runs `factkeep artifact put` with `--approve` for a mandate
- **THEN** it is refused, nothing is written, and the answer says how to hand it in and look at it first

#### Scenario: A copy at the edge
- **GIVEN** an edge with a copy of an approved mandate
- **WHEN** a change comes to the edge
- **THEN** the edge accepts nothing by itself

#### Scenario: A place that always needs a person
- **WHEN** someone hands in or tries a mandate for `handbook`
- **THEN** it is refused, and the answer says that this place always needs a person

### Requirement: A mandate stops with the right of who gave it
On a server, a mandate SHALL accept a change only if the person who said yes to it could approve all the time from that yes until the change. This MUST be asked when the change comes, without a restart. If nobody can tell now, the change MUST wait. What it accepted before MUST stay accepted, with the name of who gave it.

#### Scenario: Who gave it may no longer approve
- **GIVEN** an approved mandate that accepted a price
- **WHEN** the person who gave it gets a lower role, or their last key that may approve is ended or runs out, and the next price comes
- **THEN** the next price waits, and the reason names the mandate and that person
- **AND** the first price stays accepted, and its way still names who gave the mandate

### Requirement: Only a new yes starts it again
A mandate that stopped with the right of who gave it SHALL go on only after a person who may approve says yes to it again, also if the first person got the right back. Its page and the list of mandates MUST say why it stopped and how it goes on.

#### Scenario: They get the right back
- **GIVEN** a mandate that stopped because who gave it could no longer approve
- **WHEN** they may approve again, and a change comes that it covers
- **THEN** the change waits
- **AND** after a new yes, also of the same person to the same version, the next one is accepted

#### Scenario: Another person says yes to it
- **GIVEN** a mandate that stopped because who gave it could no longer approve
- **WHEN** another person who may approve says yes to the same version
- **THEN** it goes on, and names that person as the one who gave it

#### Scenario: One of two keys ends
- **GIVEN** a person with two keys that may approve, who gave a mandate
- **WHEN** one of these keys is ended
- **THEN** the mandate goes on

#### Scenario: Who gave the inner one may no longer approve
- **GIVEN** an approved mandate, and an approved one inside it that another person gave
- **WHEN** the person who gave one of the two may no longer approve, and a change comes that both cover
- **THEN** it waits, and the other one does not decide alone

#### Scenario: Nobody can tell who may approve
- **GIVEN** an approved mandate on a server
- **WHEN** a change comes that it covers, and the keys cannot be read
- **THEN** the change waits, and the reason says so

#### Scenario: There is no server
- **GIVEN** a store on one computer, where nobody has a role
- **WHEN** a change comes that an approved mandate covers
- **THEN** the mandate is asked as before

#### Scenario: A person looks why it stopped
- **WHEN** a person opens a mandate that stopped so, or lists the mandates
- **THEN** both name who gave it, say that they may no longer approve or could not for a time, and show how to say yes again

### Requirement: Old mandates do not count
A mandate at `sys/mandates` SHALL accept nothing, and whoever lists mandates MUST be told that there are such ones and how to hand one in again. What they accepted MUST stay readable.

#### Scenario: One is left from a trial
- **GIVEN** an approved mandate at `sys/mandates/tea-prices` that accepted a price
- **WHEN** a person lists the mandates, and an agent writes another price
- **THEN** the list says that one old mandate does not count, the new price waits, and the way of the first price still names what accepted it

### Requirement: A mandate keeps its count when it moves
What a mandate accepted, its count for the day and its pause SHALL belong to the page and not to its name.

#### Scenario: A paused one is renamed
- **GIVEN** a paused mandate that accepted 12 changes
- **WHEN** a person renames it and says yes to it there
- **THEN** it is still paused, and the 12 still belong to it

#### Scenario: An old name is used again
- **GIVEN** a mandate that was renamed
- **WHEN** a person approves a new one with the old name
- **THEN** the new one has accepted nothing so far

### Requirement: An inner mandate is only stricter
Mandates SHALL be able to stand inside others, at most 4 levels deep. The innermost approved one that covers a change decides, and each one around it MUST cover the change and say yes too. If the innermost one says no, is paused, is over, stopped with the right of who gave it or cannot be read, the change MUST wait. Only one without a yes is passed over.

#### Scenario: Tea is stricter
- **GIVEN** an approved mandate for prices with 20 percent, and an approved one for tea with 5 percent inside it
- **WHEN** the price of tea and the price of coffee both move by 10 percent
- **THEN** coffee is accepted, and tea waits with the reason of the inner one

#### Scenario: The inner one allows more
- **GIVEN** an approved mandate with 20 percent, and an approved one with 50 percent inside it
- **WHEN** a price moves by 30 percent
- **THEN** it waits with the reason of the outer one

#### Scenario: The outer one covers less
- **GIVEN** an approved mandate for `shop/market`, and an approved one for `shop/stock` inside it
- **WHEN** an agent changes something below `shop/stock`
- **THEN** it waits, and the page of the inner one says that it is outside of the one around it

#### Scenario: The outer one is paused
- **WHEN** a person pauses a mandate with others inside it
- **THEN** none of them accepts anything until it goes on

#### Scenario: The inner one is paused
- **GIVEN** a mandate that would accept a change, and a paused one inside it that covers the same change
- **WHEN** the change comes
- **THEN** it waits

#### Scenario: The inner one waits for its yes
- **GIVEN** an approved mandate, and one inside it that nobody approved
- **WHEN** a change comes that both cover
- **THEN** the outer one decides alone

#### Scenario: The yes to the inner one is taken back
- **GIVEN** an approved mandate, and an approved one inside it
- **WHEN** a person takes back the yes to the inner one
- **THEN** they are told before that the outer one then decides alone, and it does

#### Scenario: The last day of the inner one is over
- **GIVEN** a mandate that would accept a change, and one inside it whose last day was yesterday
- **WHEN** a change comes that both cover
- **THEN** it waits, and the reason names the inner one

#### Scenario: The file of the inner one is damaged
- **GIVEN** a mandate that would accept a change, and an approved one inside it whose `mandate.toml` cannot be read
- **WHEN** a change comes that the outer one covers
- **THEN** it waits, and the pages of both say why

#### Scenario: The day is full outside
- **GIVEN** an outer mandate for 10 changes a day, and two inner ones for 10 each
- **WHEN** 8 changes come for the first and 8 for the second on one day
- **THEN** 10 are accepted and 6 wait

#### Scenario: An inner one is taken away
- **GIVEN** an approved mandate with a stricter one inside it
- **WHEN** a person wants to move the inner one out or put it into the trash
- **THEN** the question before says that the outer one then decides alone about that place
- **AND** an agent that tries the same is refused

### Requirement: People, agents and plugins contribute mandates
A person, an agent and a plugin SHALL be able to hand in a mandate. It MUST count only after a person who may approve said yes to the mandate itself. A mandate that came from a task or a plugin MUST name it.

#### Scenario: A plugin brings two
- **GIVEN** a plugin with two mandates in its bundle
- **WHEN** a person approves the plugin
- **THEN** both mandates wait, each names that version of the plugin, and neither accepts anything

#### Scenario: The plugin gets a new version
- **GIVEN** an approved mandate from a plugin
- **WHEN** a person approves a version of the plugin with a wider mandate
- **THEN** the approved mandate goes on, and the wider one waits

#### Scenario: Its words begin with a heading
- **WHEN** someone hands in a mandate from a folder, or a plugin brings one, and its `README.md` begins with "# Prices from Harbour Roast"
- **THEN** that is the title of its page
- **AND** without such a heading, the title is made from its name, such as "Tea prices" for `tea-prices`

#### Scenario: The plugin is gone
- **GIVEN** an approved mandate from a plugin, with a check by a tool of that plugin
- **WHEN** a person takes back the yes to the plugin, and a change comes
- **THEN** the change waits, and the reason says that the tool is not there

#### Scenario: An agent had several sentences
- **GIVEN** an agent that works on three sentences of a person at once
- **WHEN** it hands in the three mandates as results of their tasks
- **THEN** each mandate shows its own sentence

#### Scenario: The name is taken by one that waits
- **GIVEN** a mandate `stock-counts` that waits for a yes
- **WHEN** an agent hands in another one with that name and does not name the version it saw
- **THEN** it is refused, and the first stays as it is
- **AND** the answer names the first and its version in fields, and says to take another name or to make a new version of it

### Requirement: A mandate works where it stands
A mandate SHALL cover only what is below the place that holds its `mandates`, and behind the same wall. One at the top MUST NOT name a closed place, and MUST stop when its place is closed. It SHALL be told only to who may read both its page and the place that it names, now and in the version that is asked for.

#### Scenario: A space has its own
- **GIVEN** an approved mandate at `money/mandates/invoices` without a scope
- **WHEN** an agent writes below `money` and below `shop`
- **THEN** only the first can be accepted by it

#### Scenario: It names another place
- **WHEN** someone hands in a mandate at `money/mandates/prices` for `shop/market`
- **THEN** it is refused, and the answer says where such a mandate belongs

#### Scenario: Who may not see the space
- **GIVEN** a closed space `money` with a mandate, of which Ben is no member
- **WHEN** Ben lists the mandates, or opens its address
- **THEN** he gets the same as if it had never been

#### Scenario: The page is shared further than its place
- **GIVEN** a mandate in the closed space `money`, whose page is shared with Ben, who may not read all that it covers
- **WHEN** Ben lists the mandates, or opens its address
- **THEN** he gets the same as if it had never been

#### Scenario: A place is closed later
- **GIVEN** an approved mandate at the top that names `shop/market`
- **WHEN** a person closes `shop/market`
- **THEN** they are told before that this mandate stops, and it accepts nothing from that commit on
- **AND** it stays where it is, until a person moves it into the closed place and says yes there

#### Scenario: The page at the top names a closed place
- **GIVEN** a mandate at the top whose scope was closed since, and Ben, who may not read that place
- **WHEN** Ben asks for its page, an older version, its history, the task that it came from or the list of mandates
- **THEN** each answer is the one for something that never was

#### Scenario: Only an older version named it
- **GIVEN** a mandate that named a closed place in version 1 and names an open one in version 2
- **WHEN** Ben, who may not read the closed place, opens the mandate and its history
- **THEN** he gets version 2, and nothing says that there was another scope before
