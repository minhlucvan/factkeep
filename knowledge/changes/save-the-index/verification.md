# Verification

Each task adds its own `###` below these headings.

## Red

### Words, from 1.2

The nine tests ran against a version that cut words as the search of today does.

```text
$ cargo test -p factkeep-server --lib index::
signs_of_chinese_and_japanese_stand_in_their_order: 会議
a_word_stays_whole_in_twelve_scripts: left: [], right: [9]: Chinese
accents_and_capitals_do_not_matter: STRASSE in Straße
signs_that_do_not_count_are_named: left: words: [Start("c++")], left_out: [], right: words: [Start("c")], left_out: ['+']
test result: FAILED. 1 passed; 8 failed
```

`every_word_must_be_there` passed from the beginning: the search of today asks for every word too.

The first version of the new code failed once more: `会。議` was found by `会議`, because the full stop was taken out and both signs then stood side by side. A row now ends with a sign that nobody can look for.

## Green

### Words, from 1.2

```text
$ cargo test -p factkeep-server --lib index::
test result: ok. 9 passed; 0 failed
```

## Not run

- `derive.rs` and the held example of 1.2 wait for the id in `Record`. So 1.2 is not done yet
- Nothing uses `words.rs` so far. The search of the app is still the one of before
