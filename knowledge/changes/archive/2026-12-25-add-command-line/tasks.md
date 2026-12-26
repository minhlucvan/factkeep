# Tasks

- [x] 1.1 Write the types and signatures of `factkeep-app`; `cargo check -p factkeep-app`
- [x] 1.2 Write one test for each `asking` and `changing-facts` scenario and see them fail; `cargo test -p factkeep-app`
- [x] 1.3 Implement them; the same command passes
- [x] 2.1 Write the arguments of `factkeep` and one test for each `command-line` scenario, and see them fail; `cargo test -p factkeep`
- [x] 2.2 Implement the command; the same command passes
- [x] 3.1 Break the code on purpose and see tests fail; `verification.md` lists each break
- [x] 3.2 Run everything; `cargo xtask verify` passes
- [x] 3.3 Run the end-to-end test over SQLite; `cargo test -p factkeep a_project_in_sqlite`
- [x] 3.4 After the vault store is merged, turn on `a_project_in_a_vault`; `cargo test -p factkeep`
