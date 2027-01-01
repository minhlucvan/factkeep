# Save your facts, and bring them back

Do this before each update of Factkeep, and try the way back once before you need it. What to copy depends on [where your facts are](commands.md#where-the-facts-are):

| Your store | How to save it | While it is in use |
| --- | --- | --- |
| A server, `https://` | `factkeep server backup`: see [Back it up](server.md#back-it-up) | Yes |
| One file, `sqlite://` | [Copy the file and the folder beside it](#one-file) | Close every program that uses it first |
| A folder of notes, `vault://` | [Git has it](#a-folder-of-notes). Push it to another computer | Yes |

A copy that [`factkeep edge`](edges.md) makes is no backup: it holds one part of a server, without files and keys, and no server can run on it.

## Before you update

**Save with the program that you have now, and only then install the new one.** A newer program can change how a file or a server is kept as soon as it opens it, also when it only reads or makes a backup. The older program then refuses it. `factkeep --version` says 0.0.0 for everything built before the first release, so write down which commit you built.

If the new program does not suit you, install the old one again and bring back what you saved. What was written after that is not in it.

A folder of notes is not changed by an update. Git keeps it as it was.

## One file

This example makes a store with one fact and one larger file. Without a server, a command that writes a file has to be told who you are:

```sh
mkdir office
cd office
export FACTKEEP_PERSON="Ana Example"
factkeep init --store sqlite://facts.db
factkeep add price/hosting --value 20 --kind extracted --source prices.md --quote '20 a month'
head -c 300000 /dev/zero > photo.bin
factkeep artifact put office/photo photo.bin
```

A larger file is not in `facts.db` but in the folder `facts.db.files` beside it, so save both. **First close every program that uses the store,** such as an agent with the MCP server:

```sh
mkdir ../saved
cp -R facts.db* ../saved/
```

Look into the copy. `factkeep check` ends with 1 if a fact needs attention, and that is no fault of the copy:

```sh
factkeep history price/hosting --store sqlite://../saved/facts.db
factkeep artifact get office/photo --into ../photo.bin --store sqlite://../saved/facts.db
cmp photo.bin ../photo.bin
```

To go back, close every program again. Put all of the broken store aside, also a file `facts.db-wal` if there is one, and copy the saved one into its place:

```sh
mkdir ../broken
mv facts.db* ../broken/
cp -R ../saved/facts.db* .
factkeep get price/hosting
```

```text
price/hosting  version 1, proposed, extracted
  value     20
  source    prices.md
  quote     20 a month
  recorded  2026-12-26T10:00:00Z
  by        person Ana Example
  attention proposed, so someone must accept or refuse it
```

If you cannot close the programs, the program `sqlite3` makes a whole copy of the file meanwhile: `sqlite3 facts.db ".backup ../saved/facts.db"`. Copy `facts.db.files` after that. A plain copy of `facts.db` misses the newest facts then, and nothing warns you.

## A folder of notes

Factkeep commits each change to Git. So every clone with the full history is a backup, with all versions and dates. Two things are not in Git until you add them: the settings, and the [larger files](commands.md#large-files).

```sh
cd ..
mkdir shop
cd shop
git init --quiet -b main
git config user.name "Ana Example"
git config user.email ana@example.com
factkeep init --store vault://./knowledge
factkeep add price/rent --value 900 --kind extracted --source lease.md --quote '900 a month'
factkeep artifact put shop/photo ../photo.bin
git add .factkeep.toml knowledge
git commit --quiet -m "Keep the settings and the larger files"
```

Push it to a place that is not this computer. Here it is a folder, and for you it is the address of your repository:

```sh
git init --quiet --bare ../hosting.git
git remote add origin ../hosting.git
git push --quiet origin main
```

To bring it back, clone it. **Do not use `git clone --depth`:** a clone without the full history is refused.

```sh
cd ..
git clone --quiet -b main hosting.git shop-again
cd shop-again
factkeep history price/rent
factkeep artifact get shop/photo --into ../photo-again.bin
cmp ../photo.bin ../photo-again.bin
```

- **Add and push again after each new larger file.** Without that, the clone names the file and does not have it. The command that needs it says which one is missing and where it belongs.
- **A note that you changed by hand and did not commit is in no clone.**

## What is not in any of these

- **Your logins.** They are in the folder `factkeep` in `~/.config`, or in `%APPDATA%` on Windows, and hold keys. You need no copy: `factkeep login` makes a new one.
- **What a folder in step remembers.** It can be made again. After a server went back to a backup, the next round [says so and asks](folder.md#if-the-server-went-back-to-a-backup).
- **The master key of the vault.** A backup of a server copies `vault.db` sealed, and holds no key to it. On a Mac the key is in the login Keychain; elsewhere it is the key file (`FACTKEEP_VAULT_KEY_FILE`, or `~/.config/factkeep/vault.key`). Keep it away from the backups, or the restored vault cannot be opened.

This was tried on macOS only.
