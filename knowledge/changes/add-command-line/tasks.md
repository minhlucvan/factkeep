# Tasks

- [ ] 1.1 Write the types and signatures of `factkeep-app`; `cargo check -p factkeep-app`
- [ ] 1.2 Write one test for each `asking` and `changing-facts` scenario and see them fail; `cargo test -p factkeep-app`
- [ ] 1.3 Implement them; the same command passes
- [ ] 2.1 Write the arguments of `factkeep` and one test for each `command-line` scenario, and see them fail; `cargo test -p factkeep`
- [ ] 2.2 Implement the command; the same command passes
- [ ] 3.1 Break the code on purpose and see tests fail; `verification.md` lists each break
- [ ] 3.2 Run everything; `cargo xtask verify` passes
- [ ] 3.3 After the stores are merged, run the end-to-end tests over them; `cargo test -p factkeep -- --ignored`
