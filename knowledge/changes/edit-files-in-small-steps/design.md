# Design

## One way in

An edit becomes a push. `Push` gets a field `edits`: for each page its key, the version that was read, and pairs of `old` and `new`. Before anything else is checked, the team reads each page, puts the edits on it, and goes on with the whole page as if it had been handed in. So trials, drafts, scopes, locks, the yes and the file of a folder need no second rule, and none can be forgotten.

A route of its own was rejected: it would need every one of those checks again.

If a page is named by the place where a draft of the held task should stand, the edits are for the draft. A push already treats that name so.

## What is refused, and in which order

1. The version. If the page moved, the words do not matter: the answer names the newest version. The write expects that version again, so nobody can slip in between.
2. What has no words, and the trash.
3. Each edit, in its turn.

| Problem | What the refusal says |
| --- | --- |
| The words are not there | Copy them as they stand. If they stand there with other spaces, line ends, accents or capitals, in which line |
| They are there more than once | In which lines. Give more of the words around the right one |
| No old words, or the same as the new ones | What to give |

**The same words are the same bytes.** `é` can be one letter or an `e` with a mark after it, and a line can end in two ways. We never change one into the other by ourselves, because then an edit would touch bytes that nobody named. To find such words for the refusal, we compare as the search does, without accents and capitals. So this needs no new crate.

"Once" also counts places that overlap: `aa` stands twice in `aaa`.

A push has at most 200 edits. Each one looks through the page once.

## Only looking

`Push` gets a field `dry_run`. Everything is checked as always, and the last step, the commit, is left out. So it cannot say something else than the real push would. It is a field of the push and not a look of the command line alone, because only the team knows the place of a draft, the scope and the locks.

## A draft that was sent back

It is still the draft of its task until a person says yes. So the agent that claims the task again edits it at the place where it should stand, or by its own key, and names the version that it read. Each edit is a new version of that draft. The version that was sent back stays in its history.

## Tables

A table is kept as columns and cells, not as text. The edits are put on the CSV that `factkeep artifact get` writes. CSV knows no numbers, so reading it back would make every number a word. Therefore:

- A row that is the same keeps its cells. So does a cell in a changed row that says the same.
- A new or changed cell becomes a number if every filled cell of its column was one, and it reads as exactly that number. Else it is text.

If the text is no table afterwards, such as a row with a cell too few, nothing is written.

A CSV or HTML file that came from a folder is kept as a file. It is edited as text while it is small enough to be kept in the store. A larger one is refused with the way to hand it in whole.

## The answer

`Pushed` gets a field `edited`: for each page its key, the new version, and for each edit the line in the new version with both words, cut after 80 characters.

On the command line, an edit for a held task names its claim with `--claim`, and gets the next one back. In the folder of that task it is refused, because the folder would not learn of the new version. `init --allow-commands` allows this command too, as it allows `artifact put`.

The title and the places that name their source stay as they were, as when a whole page is handed in. A place whose words are gone is reported as lost, by the rule that exists.

## Types

One list of endings and types in `crates/contract`, for the four kinds of files. The team takes a type from it when a file is stored. The review app sends a type only from its own list, and the four are now on it. A file from before says "some bytes", so there the ending of its name decides, from the same list. The headers that forbid a browser to guess and to open stay as they are.

A file of more than 8 MB is not sent by the app itself: the browser gets the address of its bytes, which knows no name. So the app adds the ending, such as `?as=xlsx`, and the server gives a type only for the four.

A folder in step still holds Office files and PDFs back, because the check for keys cannot read them.

## MCP, not built

The words of our tools take 9,997 of 10,000 characters, and the limit stays. An honest description of `edits` needs about 230:

```text
edits: to change a page without sending all of it: [{key, saw, edits: [{old, new}]}]. Each old text must stand there exactly once. Several are all written or none
```

What could go out for it is a decision of the owner. The proposal is in `verification.md`, with numbers.
