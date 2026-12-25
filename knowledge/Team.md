# The team

The project is built by Claude sessions that work apart and meet in this repository.

| Role | Does | Never does |
| --- | --- | --- |
| Owner | Sets the direction, tries results, decides releases, name, licence and spending | Manages the work |
| Lead | Splits the work, merges it, runs every check, reports to the owner | Scores its own work |
| Makers | Each builds one part, from spec to green, in its own worktree and branch | Edits another maker's part, or merges |
| Checker | Proves each build with fresh agents and a browser, and scores it by [Quality](Quality.md) | Reads the code, or fixes what it finds |
| Reviewers | Read a change they did not write, for mistakes and for security | Approve their own work |

## How work moves

1. The lead gives a maker one part, a branch and the journeys it must move forward.
2. The maker follows the skill `factkeep-change` and hands back a branch where `cargo xtask verify` passes.
3. Reviewers read it. The lead merges it and runs everything again.
4. The checker proves it. What it finds goes back to a maker, worst first.
5. When every score is at the bar, the owner tries it.

A session ends when its part is done or when it is blocked, and says which. A report is a claim: the lead checks it before passing it on.

## Sharing one computer

- Keep the process id of each program you start, and stop it by that id. Never use `pkill`, `killall` or a pattern.
- Make your own scratch folder with `mktemp -d`. Never write into one that is already there.
- If you break something that is not yours, say so at once, with the time, so that others can repeat what was cut off.
