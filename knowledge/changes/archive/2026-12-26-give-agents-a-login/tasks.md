# Tasks

The server parts, 1.1 and 1.2, start at once. The command line starts after `give-tasks-a-scope` is merged, because both change it.

- [x] 1.1 Keys: `parent` and `owner`, the new format with an update of old files, and a key that ends with its parent. Failing tests for every scenario, with the red run in `verification.md`
- [x] 1.2 Server: the login of a computer, the login of an agent, and whose name it is
- [x] 1.3 Command line: `login` swaps the key, `login --as`, which agent a command is, and the refusal with the line to type
- [x] 1.4 Command line: `approve`, `refuse` and `answer` with the login of a computer print the address of the page. `inbox` shows what waits with that address
- [x] 1.5 Web app: sign-in only for people, and the owner of each agent and login with "End it"
- [x] 1.6 Attacks: every route and tool with the login of a computer and with the key of an agent. None decides, manages or makes a key that it should not
- [x] 1.7 Guides, skill and `SECURITY.md`. The guide says that the login of a computer can claim a task that is for its person, as any key with `work` can, and that the keys of an earlier owner stay good when a name is taken. Breaks on purpose. `cargo xtask verify` passes, and the walk in the browser
