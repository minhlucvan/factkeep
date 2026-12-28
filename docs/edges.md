# Copies of a server

A [server](server.md) can be away, and not everyone who reads has a key. `factkeep edge` keeps a copy of one part of a server in another place, with every old version. In a Git folder, every fact is a Markdown note. [In a database](#7-or-a-database), all of it is one SQLite file. Such a copy is called an **edge**.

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

## 7. Or a database

A program that reads many facts may prefer one file. The first copy asks here too, and makes the file only after a yes:

```sh
mkdir copies
factkeep edge --from http://127.0.0.1:4600 --scope shop --to sqlite://copies/shop.db --yes
factkeep get shop/spend --store sqlite://copies/shop.db
```

It has the same facts and versions as the copy in Git, and the exact dates of the server. It has no branch, so `--push` does not work with it. If you copy the file to another place, [close every program that uses it first](limits.md#sqlite).

## If something is wrong

| What you see | What to do |
| --- | --- |
| Someone else wrote to the copy | It stops and names their commit and its facts. In Git, keep their work on another branch. Make the change on the server, and begin a new copy in an empty place |
| A change in the folder that is not committed | Undo it, or keep it on another branch. Then run the command again |
| The branch at the remote has commits that are not here | Nothing was pushed. Look at who wrote there. To go on, use a new branch name |
| This edge is a copy of another scope or server | One folder stays a copy of one scope. Make another folder. This also holds if the server gets a new address |
| The server went back to a backup, and this copy has more than that | It says that a commit is not what it was, and copies nothing. Begin a new copy in an empty place. The old one still has what the server lost |
| The server gives no answer | Nothing is lost. Run it again later |

## What to know

- **Do not write to the copy,** neither in its notes nor with `factkeep set --store`. A change there never reaches the server, and it stops the next copy.
- **Approval is not in the note.** Someone who only opens the Markdown sees the status that the writer gave. `factkeep get` shows what a person decided.
- **A source outside the scope is not in the copy.** The commands name it with its version, and say `not here`. A view with `--public-by` leaves out what rests on such a source, because nobody can know there when it was public.
- **Dates in Git are whole seconds.** A fact can be recorded there up to one second later than on the server, and never earlier.
- **It is no backup.** It holds one part of the server, and no server can run on it. [Save your facts](backup.md) says how to make one.
- **A later version may ask you to begin a copy again.** The server has every version, so you lose nothing by that, unless the server [went back to a backup](server.md#go-back-to-a-backup). If you kept something of your own in the copy, save it first.
- **Files are not copied.** The copy has the size and the hash of a [large file](commands.md#large-files), not its content.
- **A long history takes time.** On the computer where we measured, a first copy of 10,000 commits took 27 minutes. Later runs copy only what is new.
- **Git hooks in the folder run for each commit,** and can refuse it.
- **It was tried on macOS only,** and with a repository on the same computer as the remote.
