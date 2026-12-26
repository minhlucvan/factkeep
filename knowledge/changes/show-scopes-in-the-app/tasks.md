# Tasks

- [ ] 1.1 A failing test for each scenario, with the red run in `verification.md`. `cargo test -p factkeep`, and a walk in the browser for the page
- [ ] 1.2 Team: `scopes` in the board, if the names were asked for. `cargo test -p factkeep-team`
- [ ] 1.3 Web app: the scope on the board and its choice, and the scope and pages on a task. `cargo test -p factkeep --test server walk::`
- [ ] 1.4 Web app: the scope in the form, also for "Ask for it again". `cargo test -p factkeep --test server walk::`
- [ ] 1.5 The same in the Markdown, and a line about scopes in the map at `/llms.txt`. `cargo test -p factkeep --test server pages::`
- [ ] 1.6 Breaks on purpose, each caught by a test: `prices-old` below `prices`, today's approval instead of that at the claim, the wrong order, a next part without the scope, and a form that loses the scope
- [ ] 1.7 Everything, and the walk in the browser. `cargo xtask verify`
