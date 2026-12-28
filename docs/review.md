# Review what agents made

An agent writes a report from your facts. You read it in your browser, follow each number to its source, and approve it or send it back.

**This page is for a store on your own computer, without a server.** A server has [an app of its own](server.md#the-web-app) for a team. There you decide on the page itself, and "Versions, sources and how it is stored" opens the same view as below.

You need `factkeep`: [Start](start.md#install) says how to install it.

## Make something to review

What an agent makes is called an **artifact**: a document, a table, a page, data, a file or a folder of files. It is a fact like any other, so it has versions, and it rests on the facts that it was made from.

You normally have artifacts because an agent wrote them. To try it alone, go to an empty folder and write one yourself:

```sh
factkeep init --store sqlite://facts.db
factkeep add price/hosting --value 20 --kind extracted --status supported --source https://hosting.example/prices --quote '$20 a month'
cat > report.json <<'END'
[
  {"key": "reports/costs", "set": {
    "kind": "derived",
    "rests_on": [{"key": "price/hosting", "version": 1}],
    "value": {"_artifact": {
      "title": "What our website costs",
      "body": {"markdown": "Hosting costs 20 dollars a month."},
      "cites": [{"at": {"passage": {"quote": "20 dollars"}}, "key": "price/hosting"}]
    }}}}
]
END
factkeep apply report.json
```

```text
made .../facts.db
made .../.factkeep.toml
price/hosting  version 1  written
reports/costs  version 1  written
```

`cites` says which words come from which fact. That is what lets you follow a number.

## Open the app

Type this in a terminal, with your own name:

```sh
factkeep review --by Mai
```

It prints a link. Open it in a browser on the same computer. The app runs until you press Ctrl+C or close the terminal, so leave the terminal open while you work.

- **Keep the link to yourself.** Whoever has it can decide in your name. Do not paste it in a chat or give it to an agent.
- **Each start has a new link.** An old one does not work again, so do not save it as a bookmark.
- **Nothing leaves your computer.** The app answers only on this computer.

## Decide

The first page lists every artifact and what waits for you. Open "What our website costs":

1. **Follow a number.** Underlined words have a source. Press `20 dollars` to see the fact, its version, its dates and the exact words that prove it.
2. **Comment.** Press a number or a cell, or select words, and write what is wrong.
3. **Approve or refuse.** Your decision is about exactly what you see. If someone changes that version or one of its sources while you read, the app saves nothing and asks you to open it again. If the agent changes the artifact, the new version waits for you again, and the app marks what changed.

To see two versions beside each other, press "Side by side", or "Compare" next to an older version.

You do not have to save anything. Each comment and decision is stored at once, next to the facts. Times are in UTC until you set your `utc_offset`: see [Commands](commands.md#where-the-facts-are).

## What happens next

An agent that uses the same store finds your refusal and your comments with `factkeep find --scope sys/reviews`. `factkeep get` shows the words of a comment. The agent corrects the fact that was wrong, writes a new version of the artifact, and that version comes back to you.

If a source changes after you approved an artifact, the app says that the artifact no longer holds. Your approval stays in the history. If someone rewrites an approved version or its source in place, for example with `git commit --amend`, the approval no longer counts.

## What an approval is worth

When you decide, the app seals your decision with a key that it made on the first start. The key is in the file `factkeep/seal` in your settings folder: `~/.config` on macOS and Linux, or `%APPDATA%` on Windows. An agent can write a fact that says "approved by Mai", but without the key it has no seal. The app does not count it, and tells you.

- **An agent that runs as you can read that key** if nothing keeps it out of your settings folder. The seal stops mistakes and simple lies, not such an agent. Run agents in a sandbox that cannot read the folder.
- **Keep the key.** Without it your earlier approvals no longer count, and you must decide again. The same happens on another computer.
- **Approvals belong to one place.** If you move or rename the folder of the store, they no longer count there.
- **A page in HTML can hide words** with its own styles, and the app does not notice. Be careful before you approve one.

## If it does not start

| It says | Do this |
| --- | --- |
| nobody is named | Add `--by` and your name, or set `FACTKEEP_PERSON` |
| it is shown only at a terminal | Type the command yourself in a terminal. A script or an agent cannot start it |
| no store is named | Go to the folder of your project, or add `--store` |
| other users can read the seal key | Run the `chmod` command that it shows |
| the seal key belongs to another user | Move that file away, and the app makes a key of your own |

[Commands](commands.md#review) lists the options.
