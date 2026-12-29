# Verification

Part 1 only, on 29 December 2026.

## Red

`cargo test -p factkeep --test server the_list_of_keys_opens -- --ignored`, with the app of before. The first `?`, with the side list, worked. The one after hiding it did not, at line 277:

```text
panicked at crates/cli/tests/server/walk/frame.rs:277:9:
this never came: document.querySelector('[role=dialog]')?.textContent.includes('Keys to know') === true.
test result: FAILED. 0 passed; 1 failed
```

`cargo test -p factkeep-server --lib each_command_of_the_app`, with a wrong name in the list:

```text
no address is called `page_sav`, as {"call":"page_sav","from":"work","id":"page",…} says
test result: FAILED. 0 passed; 1 failed
```

`cargo xtask check`, with the new check. It found a ninth listener that the plan did not know:

```text
FAIL  web keys: a second listener for the whole page takes letters from whoever writes, and no list of keys has it
  web/app/page/comments.tsx:273
    problem: `keyup` hears the keys of the whole page
```

`vitest run app/commands.test.ts` failed as a whole, because `commands.ts` and `keys.ts` were not there. So no single test in it was seen to fail by itself.

## Green

- `vitest run`: 903 passed. `tsc --noEmit`: nothing.
- `cargo test -p xtask web::`: 19 passed. `cargo test -p factkeep-server --lib each_command`: 1 passed.
- `cargo xtask check` and `cargo clippy` for `xtask`, `factkeep-server` and `factkeep`: nothing to say.
- All walks in Chrome but `walk::demo` and `five_thousand_pages…`, four at a time: 182 of 183 passed. `the_board_stands_with_ten_thousand_tasks` took 1,130 ms instead of 1,000 with three others beside it. Alone it passed 3 of 3.
- The walks of `frame`, `graph` and `day` in Safari's engine: 23 of 38 passed, and the new one is among them. 14 cannot be judged, because our tool there does not give what a screen reader hears. `a_page_says_which_file_it_is` failed there before this change too.

## Not explained

`frame::the_way_back_leads_to_the_same_place` fails now and then on a busy computer, at `frame.rs:396` or `:411` as they are in the release before this change. The untouched release does it too: 4 of 36, and 9 of 36 with the change of the history, which may be chance. Alone it passed 3 of 3. In four pictures of it the way back had arrived and the list was there. We do not know why the walk does not see that.

## Not run

- `cargo xtask verify`: the check of everything runs when the branches are joined.
- Vietnamese and Japanese with a real input method, VoiceOver, and a real keyboard without Latin letters. The rules for them have only tests with invented presses.
- The scenarios for areas, selecting parts, the box, the panel of keys, the answer to each press, typing without a cursor, writing and looking. Nothing of them is built.
- The setting that turns single letters off is not there yet (task 2.5). The listener already obeys it.
