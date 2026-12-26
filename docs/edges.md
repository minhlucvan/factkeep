# Copies in Git

A [server](server.md) can be away, and not everyone who reads has a key. `factkeep edge` keeps a copy of one part of a server in a Git folder: every fact is a Markdown note, and every old version is there too. Such a copy is called an **edge**.

It goes one way. The server decides, and the copy only follows.

This page is an example with an invented team. The team Shop has a server, and wants its shop facts in the repository where its developers work.

## 1. A server with facts

If you have a server, go on with [step 2](#2-a-key-that-may-only-read).

```sh
factkeep server init team
factkeep server workspace add acme --dir team
```

<!-- keeps running -->
```sh
factkeep server run team
```

An agent writes two facts in a second terminal:

```sh
export FACTKEEP_KEY=$(factkeep server key add --workspace acme --name agents/researcher --role work --dir team)
export FACTKEEP_STORE=http://127.0.0.1:4600
factkeep add shop/spend --value 1200 --kind extracted --source may.md --quote 'We spent 1,200'
factkeep add shop/pace --value 60 --kind derived --rests-on shop/spend --text 'EUR a day'
unset FACTKEEP_STORE
```

## 2. A key that may only read

The copy needs nothing more than the role `read`:

```sh
export FACTKEEP_KEY=$(factkeep server key add --workspace acme --name agents/copier --role read --dir team)
```

## 3. A branch for the copy alone

The copy needs a folder with an empty branch that nobody else writes to:

```sh
git init --quiet -b shop-facts shop-facts
git -C shop-facts config user.name "Mai Tran"
git -C shop-facts config user.email mai@example.com
```

Git needs a name for whoever commits. Who wrote each fact on the server stands in the commit too.

In a repository that you already have, `git worktree add --orphan -b shop-facts ../shop-facts` makes such a branch in a folder beside it. It needs Git 2.42 or later.

## 4. The first copy

The command first says what would happen, and does nothing:

<!-- ends with 2 -->
```sh
factkeep edge --from http://127.0.0.1:4600 --scope shop --to vault://shop-facts
```

It names the scope, the number of facts and the place. **The rights of the server do not hold in the copy.** Whoever can open the folder reads all of it, with every old version and who wrote it. If that is right, say yes:

```sh
factkeep edge --from http://127.0.0.1:4600 --scope shop --to vault://shop-facts --yes
```

```text
Copied 2 commits of `shop`. The copy goes up to commit 2 of the server, of ...
```

Everyone reads it with an editor, with Git, or with the usual commands, also when the server is away:

```sh
factkeep get shop/spend --store vault://shop-facts
```

```text
shop/spend  version 1, proposed, extracted
  value     1200
  source    may.md
  quote     We spent 1,200
  recorded  2026-12-26T10:00:00Z
  by        agent agents/researcher, ...
  attention proposed, so someone must accept or refuse it
```

`factkeep check --store vault://shop-facts` first says which server this is a copy of, and up to which date it goes.

## 5. Push it

Give the folder a remote. Here it is a folder too, and for you it is the address of your repository:

```sh
git init --quiet --bare hosting.git
git -C shop-facts remote add origin "$PWD/hosting.git"
factkeep edge --from http://127.0.0.1:4600 --scope shop --to vault://shop-facts --push
```

```text
Nothing new in `shop`. The copy goes up to commit 2 of the server, of ...
Pushed the branch `shop-facts` to `origin`
```

The push uses the login that Git already has, sends this one branch, and only adds commits. It never forces. **What was pushed cannot be called back.**

## 6. Keep it up to date

Run the same command again whenever you like, by hand or from a timer. It copies only what is new. With `--watch` it goes on by itself, and waits if the server is away. It needs no `--yes` any more.

If it is stopped or killed in the middle, the next run goes on where it stopped.

## If something is wrong

| What you see | What to do |
| --- | --- |
| Someone else made a commit on this branch | The copy stops and names the commit and its facts. Keep their work on another branch, make the change on the server, and begin a new copy in an empty place |
| A change in the folder that is not committed | Undo it, or keep it on another branch. Then run the command again |
| The branch at the remote has commits that are not here | Nothing was pushed. Look at who wrote there. To go on, use a new branch name |
| This edge is a copy of another scope or server | One folder stays a copy of one scope. Make another folder. This also holds if the server gets a new address |
| The server gives no answer | Nothing is lost. Run it again later |

## What to know

- **Do not edit the notes in the copy.** A change there never reaches the server, and it stops the next copy.
- **Approval is not in the note.** Someone who only opens the Markdown sees the status that the writer gave. `factkeep get` shows what a person decided.
- **A source outside the scope is not in the copy.** The commands name it with its version, and say `not here`. A view with `--public-by` leaves out what rests on such a source, because nobody can know there when it was public.
- **Dates in Git are whole seconds.** A fact can be recorded there up to one second later than on the server, and never earlier.
- **Files are not copied.** The copy has the size and the hash of a [large file](commands.md#large-files), not its content.
- **A long history takes time.** On the computer where we measured, a first copy of 10,000 commits took 27 minutes. Later runs copy only what is new.
- **Git hooks in the folder run for each commit,** and can refuse it.
- **It was tried on macOS only,** and with a repository on the same computer as the remote.
