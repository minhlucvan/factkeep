# Verification

Nothing of this change was built yet. No test below ran, neither red nor green.

## Red, to be run

- 1.1 and 1.2: the commit "0790798e", with the change of the name `Differs` that came later. Without it, core cannot be built
- 1.3a: the commit "0e7e3748", with the same change
- 1.3b: the commit "Say in tests how a space is got into a folder and checked"
- 1.4a: the commit "Say in tests what a hand-in holds", and "Say in tests that a hand-in has no copy of what is closed"

## Green, to be run

- `cargo test -p factkeep-contract`
- `cargo test -p factkeep-core space_files`
- `cargo test -p factkeep-app --test space`
- `cargo test -p factkeep --test space` and `cargo test -p factkeep --test command_line`, because the help got a line

## Not there yet

- Closed parts are real only when a server says what a reader may read. The command line reads all that the store gives
- Views and mandates in a folder are refused with a sentence, until their form is agreed
- `space get` and `space check` change nothing in the space. A hand-in comes with 1.4
