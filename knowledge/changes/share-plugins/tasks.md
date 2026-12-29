# Tasks

The owner asked for the direction on 29 December 2026 and has not said go for building. It begins after `keep-a-space-as-code`.

## 1. One plugin holds everything
- [x] 1.1 On paper: five ready spaces, in `ready-spaces.md`. None needs a program of its own for its core. Mail, bank and calendar do, as connectors
- [ ] 1.2 The form and its rule. Test: `cargo test -p factkeep-core`
- [ ] 1.3 Add, update and take out, from a folder. Test: `cargo test -p factkeep-team`
- [ ] 1.4 From a Git address, on the command line and in the app
- [ ] 1.5 `plugin new`, `plugin try` and `plugin check`, and the guide

## 2. Is it safe and quick enough?
- [ ] 2.1 **Stop:** somebody else makes ten harmful plugins. None may do more than it said, below the level "your own risk"
- [ ] 2.2 Five people or agents who never saw Factkeep each make a plugin. At least four within an hour

## 3. The community
- [ ] 3.1 The five ready spaces, in the order of `ready-spaces.md`, each used for a week by somebody, with the four signs there
- [ ] 3.2 Notion exports and CSV as plugins
- [ ] 3.3 The list as a repository, its checks and its page. **Stop:** public only with the owner's word
- [ ] 3.4 Everything. Test: `cargo xtask verify`
