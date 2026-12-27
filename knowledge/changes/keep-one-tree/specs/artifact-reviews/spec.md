# Spec Delta

## MODIFIED Requirements

### Requirement: Power needs a yes in its place
A place gives power if agents work by what stands there: the handbook, a page that says how work is done, a playbook, a tip, a plugin, an agent, and a type below `types/` at the top of the space. Only the views of a place count there in their newest version, but a move and the trash need the same right for them as for all else there. In such a place only a decision SHALL count that is younger than every entry from the page up to the highest place that gives power. Until then the page MUST have no more effect than one that nobody approved.

#### Scenario: A page becomes a place with power
- **GIVEN** `drafts` with approved pages below it
- **WHEN** a person renames it to `playbooks`
- **THEN** each of its pages waits for a new yes, and until then agents get what they get from a page that nobody approved

#### Scenario: A page with rules below it moves
- **GIVEN** `sales/tips/round-down` with a yes
- **WHEN** a person moves `sales` to `teams/sales`
- **THEN** the tip keeps its yes, and holds in `teams/sales` as it did in `sales`

#### Scenario: A page with rules below it moves into the handbook
- **GIVEN** `sales/tips/round-down` with a yes
- **WHEN** a person moves `sales` into the handbook
- **THEN** the tip waits for a new yes, because the handbook gives power too

#### Scenario: An approved page moves into the handbook
- **GIVEN** an approved page outside the handbook
- **WHEN** a person moves it to `handbook/prices`, and an agent starts before anybody said yes there
- **THEN** the person was told before the move, the page waits, and the agent does not get it as a rule

#### Scenario: A rule moves to a wider scope
- **WHEN** the page that says how work is done in `sales` moves to the top of the space
- **THEN** it waits for a new yes, and no agent works by it before

#### Scenario: A page moves among the types
- **GIVEN** an approved page outside `types/`
- **WHEN** a person moves it to `types/product`
- **THEN** it waits for a new yes, and until then its words are shown as proposed. A page at `teas/types/green` keeps its yes, because only the top of the space has types

#### Scenario: Views lie in a place with power
- **GIVEN** `types/product` and `handbook` with a yes, each with views beside it
- **WHEN** an agent changes the views, and then tries to change the words of both pages
- **THEN** the new views count at once and nobody is asked. The new words wait for a yes, and the old ones count until then

#### Scenario: An agent takes views away
- **WHEN** an agent moves `types/product/collection.views` or `teas/collection.views` alone, or puts one of them into the trash, over the command line, MCP, HTTP or the calls of a store
- **THEN** each is refused, and the views count as before. A person cannot move them alone either, but may put them into the trash

#### Scenario: Views go with their page
- **WHEN** a person moves `teas` with its views to `types/tea`, and later out again
- **THEN** the views count all the time, the page waits for a yes in `types/` only, and nobody can move the views alone

#### Scenario: A page leaves such a place
- **WHEN** a person moves an approved page out of the handbook
- **THEN** it keeps its yes, and agents no longer start with it

## ADDED Requirements

### Requirement: What people said before stays with its page
A comment or a decision that an earlier program stored under the address of its page SHALL belong to the item that this address meant at that commit. It MUST stay stored as it is.

#### Scenario: A vault has comments of an earlier program
- **GIVEN** a vault in Git with a yes and an open comment at `sys/reviews/plan/`
- **WHEN** this program opens it, `plan` moves, and a new `plan` is made
- **THEN** both belong to the page that moved, the new page has neither, and no file of theirs has changed
