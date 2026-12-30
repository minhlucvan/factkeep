# Spaces as code

A space has a second shape: a folder of files that says how it is built. Kinds with what their pages have, their limits, their rules and checks; views; mandates. Pages and work stay in the space. The files are a way to write the same thing, and no second truth: change them, try them on a copy, and hand them in for one person's yes.

## The folder

| Path | What it is |
| --- | --- |
| `space.toml` | The form of the folder and its name |
| `.factkeep/space.json` | Remembers the space and each file as it was got. Do not edit it, and it is not handed in |
| `types/NAME/kind.toml` | The title of a kind, what its pages have, their relations and limits, what is worked out |
| `types/NAME/rules.toml` | What the kind does, and the checks it holds |
| `types/NAME/README.md` | The text of the page of the kind, letter by letter, with its icon and its colour |
| `types/NAME/begins.md` | The text that a new page of the kind begins with |
| `views/NAME/view.toml` | What a view reads, works out and shows |
| `views/NAME/README.md` | What a view is for, in words |
| `mandates/NAME/mandate.toml` | A mandate, as it is today; a page can have its own at `shop/mandates/NAME` |
| `mandates/NAME/README.md` | Why it is there, in words |

**A file holds no ids.** It names a property by the word that people read, and `was = ["old"]` names the words that a property or a choice had before. So the same folder fits another space, or a plugin. **Work stays out:** tasks, plans, questions and answers are not in the folder, and a hand-in cannot change them. **Files on the page of a kind stay where they are:** a picture or a workbook is in the space, and its bytes are never in the folder.

Every file is text of at most 1 MB, and a folder has at most 5,000 files. A link, a workbook or a picture in the folder is refused, and so is a `pages/` or `logic/` folder: this program cannot hand them in yet. A file or folder that is missing asks for nothing: a kind, view or mandate stays, and a rule goes only when its lines are taken out of `rules.toml`. A hand-in never puts a kind into the trash; a person does that in the app.

## Get it, check it, try it

| Command | What it does |
| --- | --- |
| `factkeep space get FOLDER` | Writes the files, or brings them up to date. The first time the folder must be new or empty, and it cannot lie inside a vault. Without a folder, it is the one where you are |
| `factkeep space check FOLDER` | Says in plain words what the folder would change. If something is wrong it names the file and the line, and ends with 1 |
| `factkeep space try FOLDER` | Tries the folder on a copy in memory: a person says yes there, then each `--set PAGE:PROPERTY=VALUE` changes a value (or makes a page that is not there), and the rules run for `--days` at most. It writes nothing to the space, makes no task and starts no agent |

```sh
factkeep init --store sqlite://facts.db
factkeep space get nursery
mkdir -p nursery/types/tea
cat > nursery/types/tea/kind.toml <<'END'
title = "Tea"

[[property]]
name = "Stock"
field = "stock"
type = "number"
unit = "g"
END
factkeep space check nursery
factkeep space try nursery
```

**What you change in the folder stays when you get again,** also your comments. If the space changed the same lines meanwhile, both stand in the file between marks, and `space get` ends with 1. Keep what is right, take the marks out, and run `space check`.

**What changed in the app comes into the files** the next time you get. Neither side overwrites the other. After a property gets another name in the app, the file has the new name and its comments stay. If a view names a property that was taken off its kind, the file keeps that word, and `space get` and `space check` name the line and what is gone. A word never means another property that took its name since.

**A remark in a file stays in your folder.** The space keeps no remarks from files, so another folder that gets the space does not see them. A change in the app does not take them out of a folder that is already there.

## Hand it in, for one yes

| Command | What it does |
| --- | --- |
| `factkeep space hand-in TITLE FOLDER` | Hands in what the folder would change, as one change that waits for a person. It stores a fact of its own below `sys/hand-ins/` |
| `factkeep space list` | What waits |
| `factkeep space show KEY` | All that a yes would change, with each new text. It gives the word for `--shown` |
| `factkeep space yes KEY --shown WORD` | A person says yes to exactly what they read. All of it changes at the same moment, in one commit |
| `factkeep space no KEY WHY` | A person says no, and what should be different |
| `factkeep space withdraw KEY` | Whoever handed it in takes it back |

Whoever changes the files hands them in: a person, or an agent. **Only a person says yes,** and only when they may approve all of it. An agent that says yes is refused, whatever its key allows. Without `--shown`, or with a different word, nothing is written and the answer says to look again. A hand-in that already has a yes, a no or was taken back cannot be answered again; the answer says what happened to it.

**A no has some words for whoever handed it in.** If a part changed in the space since the folder was got, nobody can say yes to it: get the space again, and hand it in once more. If the hand-in changes something that the person may not read, they hear only "something here is closed to you" and somebody else decides.

**In [Today](today.md)** a waiting hand-in stands as one line, such as "Penna wants to change how the space is built", and the number of what waits counts it. Opened, it says what is new, what changes and what goes, with each rule and check that acts by itself marked **Acts by itself**. It shows the new texts beside the old ones. A person can press **Yes** or **No, and say why**; nobody is asked to read a file.

**A yes counts for all of it at once.** Rules and checks that the hand-in makes or changes count from the same moment. A rule that was already waiting keeps waiting for its own yes. A mandate among the hand-in is not given by this yes: it keeps its own question. If something moves while a person reads, what they read stays, the page says that something changed, and there is no yes before they see how it is now. What they say a yes to is exactly what they saw.

**A hand-in holds no copy of what is closed.** Where something is closed to whoever handed it in, it keeps only a mark, which part and the version it was made from. No other command shows a hand-in, also not `get`, `history`, `find`, a search, a copy or `edge`. Only the list, the page of one, and Today give it, and each reader gets what they may read.

**A file that looks like a key or a password is refused** with the name of the file, and the key stands in no answer and no log.

On a store of your own, say who you are with `FACTKEEP_PERSON` or `FACTKEEP_AGENT`; on a server, your key says who you are. Continuing the folder above:

```sh
export FACTKEEP_PERSON=ana
factkeep space hand-in "A kind for tea" nursery
key=$(factkeep space list | head -1 | cut -d' ' -f1)
factkeep space show "$key"
shown=$(factkeep space show "$key" | sed -n 's/.*--shown //p')
factkeep space yes "$key" --shown "$shown"
factkeep space get nursery
factkeep space check nursery
```

After a change to the same folder, hand in again and take it back:

```sh
cat >> nursery/types/tea/kind.toml <<'END'

[[property]]
name = "Notes"
field = "notes"
type = "words"
END
factkeep space hand-in "A note on tea" nursery
key=$(factkeep space list | head -1 | cut -d' ' -f1)
factkeep space withdraw "$key"
```

## Views and mandates as files

- **A view is two files, kept as they were written:** `views/NAME/view.toml` and `views/NAME/README.md`. Their remarks stay, and the ids that their words stand for stand beside them, never in the files. When a property gets another name, `space get` writes the new name into the view's file and leaves every other byte as it was.
- **A view whose kind got other names since is refused,** so an old word cannot quietly mean another property. If what a view needs is gone, its file keeps that word and `space check` names the line and what is gone.
- **A mandate keeps the files it has today,** `mandate.toml` and `README.md`, at `mandates/NAME` or below a page at `shop/mandates/NAME`. The yes to a hand-in does not give a mandate; it asks by itself. A mandate inside another can only be stricter, as before.
- **A view or mandate that is missing from the folder changes nothing.** It is not deleted by leaving it out.

## Take an approved change back

| Command | What it does |
| --- | --- |
| `factkeep space back KEY` | As a person: it only says what would go, and which pages use it. It writes nothing |
| `factkeep space back KEY --yes` | Takes that change back as a whole, as new versions |

Here `KEY` is the key that `factkeep space hand-in` printed. Only a person who may approve can do this, and only after the hand-in got a yes. A hand-in that still waits, was refused, was withdrawn or was already taken back is refused.

The first look writes nothing. It says what would go, and for each page that uses a property that would go, it gives the page, the property and the value that stays. For example, when a change added a property and two pages now have values there, it names those two pages first.

With `--yes`, the content from before the yes comes back as new versions, in one commit. The property then goes from the kind, and the values still stand in the pages. Nothing is deleted, and what people wrote in pages is never taken away. If a part that the hand-in changed was changed again after its yes, nothing is taken back, and the answer says to take back what stands there now. The command changes the space, not your folder: run `factkeep space get` afterwards.

## Limits, and what to know

- **The folder is a small set of text files.** At most 5,000 files, each of at most 1 MB. No links, no pictures and no workbooks.
- **A folder remembers where it came from.** It refuses to work against another space, and it cannot lie inside a vault; use a folder beside it.
- **What is closed stays closed.** In the folder its place says "something here is closed to you", in the same words for a kind, a person, an agent or a whole sum. A hand-in that edits or takes out such a line is refused with the file and the line, or with the name of the property or rule. The closed part is neither changed nor deleted.
- **A hand-in is not in every way of reading.** It is left out of `get`, `history`, `find`, search, `edge` and a copy. For whoever may not read it, it is as if it were not there.
- **No Git server, branches or pull requests.** Git is a copy that you keep yourself. Commit the folder in your repository, review it there, and hand it in after the merge.
- **The folder itself runs no code on the server in 0.4.** It says how the space is built, and does not run a script from it. A view in HTML can still run its scripts in the browser after a person trusts it ([Trusted HTML](trusted-html.md)). It also does not change pages in bulk when a kind changes: `space check` names the pages that no longer fit, and an agent mends them as ordinary changes.
- [Limits](limits.md#spaces-as-code) has the rest, such as work that stays out and what a folder refuses.

[Commands](commands.md#space) has every form of the commands.
