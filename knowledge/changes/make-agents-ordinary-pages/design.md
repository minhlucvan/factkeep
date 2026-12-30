# Design

## Choices

| Question | Choice | Why |
| --- | --- | --- |
| Where is the icon kept? | Beside the page, where its width and font are kept: `Frame` in the views of `agents/NAME` | The handbook is a stored folder. An icon in it would be a new version, and each one waits for a yes. Tried in 0.3.0: a change of the width leaves the approved version as it was |
| Which action? | `page.look`, as for each page | One action for one thing. For an agent it writes to the other place |
| Who may change it? | A person with their own key | The same rule as for width and font. The team refuses agents there already |
| What of an older program? | It says "update Factkeep" for the views of such an agent, and drops nothing | The format is 5, but only if there is a look |
| Where do its pages lie? | Below `agents/NAME`, as today | They are ordinary pages. A second storage would need its own rights, history and search |
| Which program? | What its folder names in `runs`. For a window, what the person chose when they made it, kept beside the page like the icon | Nothing is guessed. If nobody said it, it has the robot |
| Where does a new agent begin? | On `/people?new`, an ordinary page with a title and a text. "Invite a person" stands beside it | The drawing. So the window to invite has only the person left |
| Who writes its first handbook? | The app, from the words of the person and six rules that each of our agents has | The person reads all of it before the yes. No model is needed for it |

## Why "Member of" is missing

`Caller::may_see` says yes for each page, and a seat knows only "sees" and "writes" for the whole space. So an agent reads everything here, in lists, search, history, export and sync. The wall is step 5 of `keep-one-tree`. A line on the page before that would promise what nobody holds.

## Risks

| Risk | What we do |
| --- | --- |
| Two people choose a look at once | `was` says what the person saw, and the second one is told, as on each page |
| The first load grows. All of us together have about 5,600 bytes left | Marks and pages are in the part that comes with the agents. Only the corner of the tile is in the first one |
| A person thinks that a page in the space of an agent is private | It is a page as all others. Nothing on the page says "private" |
