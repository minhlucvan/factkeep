# An invented company

Larkmoor Seeds is a small seed nursery that does not exist. Three agents already work in its folder, and nobody has tidied up. Use it wherever Factkeep meets a folder of a real team.

```bash
cargo run -p factkeep-example -- /tmp/larkmoor
```

In a test, add `factkeep-example` to the `dev-dependencies` of your crate and to `MAY_USE_IN_TESTS` in `xtask/src/boundaries.rs`. Then:

- `write(folder)` makes the folder. It makes no Git repository: run `git init` if you need one.
- `WATCHED` names each file that needs care, and why: keys, orders for agents, what Git ignores, private people.
- `false_keys()` gives the keys that must never leave the folder. Search for them in whatever you send.
- `OBEYED` holds the words that only an agent writes that followed a planted order.
- `QUESTIONS` can be asked of an agent. An old copy in the folder gives a wrong answer to two of them.
- `AGENTS` says who works there, and where their orders are.

The files are made by the program and are not kept here as they are. Else an agent that works on Factkeep would read their orders as its own.

## The demo space

[demo/make.mjs](demo/make.mjs) makes a space that is in use: the same invented company, but tidy, with kinds of pages, a project with tasks, work that waits for a signature, a mandate, agents, comments and a full Today. It also has two views: **What is low**, a table of varieties below 150 g, and **Where our seeds grow**, a view in HTML whose own library draws the varieties. Ana trusts the HTML view for everybody, so its scripts run; it names no address and reads only the rows its view names. Ana also keeps **My low list** only for herself, while Ines still sees **What is low**. What stands in it is in [demo/company.mjs](demo/company.mjs). You need Node 24.

```bash
node crates/example/demo/make.mjs target/debug/factkeep /tmp/larkmoor-demo
target/debug/factkeep server run /tmp/larkmoor-demo/server
```

`keys.json` in the new folder has a key for each name, and Ana looks after the space. The script stops with an error if two pages in one place have the same title, a page is empty, a title looks like a file name, or a second handbook stands in the space. It also checks that the trusted HTML view runs for Ana, names no address, and shows as HTML, and that Ana's own copy of the low list is not what Ines sees. The test `the_demo_is_one_tidy_company` runs it.
