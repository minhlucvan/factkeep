# Verification

Nothing of this change was built yet. No test below ran, neither red nor green.

## Red, to be run

- 1.1 and 1.2: the commit "0790798e", with the change of the name `Differs` that came later. Without it, core cannot be built
- 1.3a: the commit "0e7e3748", with the same change
- 1.3b: the commit "Say in tests how a space is got into a folder and checked"
- 1.4a: the commit "Say in tests what a hand-in holds", and "Say in tests that a hand-in has no copy of what is closed"
- 1.4b: the commit "Say in tests who reads a hand-in, and what one yes does". The five ways are in `cargo test -p factkeep-server workspace`
- 1.3c, the text of a view: the commit "Say in tests how a new name comes into the file of a view"

## Green, to be run

- `cargo test -p factkeep-contract`
- `cargo test -p factkeep-core space_files`
- `cargo test -p factkeep-app --test space`
- `cargo test -p factkeep --test space` and `cargo test -p factkeep --test command_line`, because the help got a line
- `cargo test -p factkeep-core views`
- `cargo test -p factkeep-app --test view_text --test views`
- `cargo test -p factkeep-team --test space_code`
- `cargo test -p factkeep-server workspace`
- `cargo test -p factkeep --test server hand_ins`

## Not there yet

- Closed parts are real only when a server says what a reader may read. The command line reads all that the store gives
- Views and mandates in a folder are refused with a sentence, until their form is agreed
- No page of the app shows a hand-in yet, and Today does not name one. That is 1.8. Until then a person reads and decides in the terminal
- Which pages would no longer fit is not told yet. That is 1.8 too
- Whoever has the file of a store without a server reads all of it, also what was handed in. Walls are only on a server
