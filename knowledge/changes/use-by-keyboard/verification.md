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

# Parts 2 to 6, for 0.4

## Typing and clicks that decide nothing (2.4 and three faults of 2.11)

Red, `vitest run app/holding.test.ts`, with a listener that sent at once:

```text
   × a word that is typed where no text is decides nothing 5ms
   × a yes that was meant is sent: after a moment, with the next key, or when the page closes 1ms
   × after a pause a letter is a key again 0ms
   × letters after a click that hit nothing are typing, and one alone is still a key 0ms
   × a key whose command only has to wait for its page is no typing 0ms
AssertionError: why: expected [ '1' ] to deeply equal []
AssertionError: not yet: expected [ '1' ] to deeply equal []
AssertionError: expected [ '1', '2', '3' ] to deeply equal [ '1' ]
AssertionError: expected [ [], true, undefined ] to deeply equal [ [], false, 'typing' ]
AssertionError: expected [ [ '1' ], [], [] ] to deeply equal [ [ '1' ], [], [ 'not yet' ] ]
```

Green: `vitest run` passed as a whole. `app/today/decided.test.ts` was written together with its code, so it was not seen red.

In a real Chrome, with real clicks and keys, the screens of this branch were laid over an older program (0.2.0), because no program was built here. "why" and "yes" typed at an entry decided nothing. A double click on Yes decided one of five. A click beside the buttons and then "no new price" decided nothing. `Z` took a yes back. A held `Y` counted once. A yes was there after the page was left at once. The app said "you said yes" only after the server had answered. This was a script outside of the repository, and a walk has to hold it.

## The box, areas, looking, writing, the panel and chains (2.1 to 2.8, the rest of 2.11, and 3)

Red: `app/commands.test.ts` failed at 5 places with the new listener and the old list, and was written anew for the new one. `app/by-keys/step.test.ts`, `app/frame/in-order.test.ts` and `app/frame/doable.test.ts` were written together with their code, so nobody saw them red. The first run in Chrome found three real faults, which are mended: `Esc` did not leave a text, so the letters after it were still written into it. In "Go through them" the arrows did not go to the next one, because what holds on every page came before what the page brings. An entry in a table that was chosen was not coloured.

Green, on 30 December 2026: `tsc --noEmit` nothing, `vitest run` 1,115 passed. The first load is about 194,400 of 200,000 bytes.

In a real Chrome, with real keys, and the screens laid over an older program (0.2.0) as above: arrows, `J` and `K`, left and right to the side list and back to the same entry, a look that is pressed, held, and goes along, the panel with one height that covers neither the last entry nor the buttons at 1280 and at 375 pixels, `G` with its hint, a wrong key, and an end by click, `Tab` and `Esc`, `Esc` back to the entry that one came from, a key without a use, `E`, `R`, `C` and `S` `H`, half a comment and half a reason that stay, the box that renames, two pages chosen with `X`, moved with `M` and brought back with `Z`, `Y` that is sent once, and letters turned off. The scripts are outside of the repository, and the walk of 4.2 has to hold what they saw.

Not run yet: the tasks in the search of the server (2.1). The code and its two tests are written, `a_task_is_found_by_its_title` and `a_task_on_a_closed_page`, but nothing of Rust was built. The walks that name "Undo" and "Keys to know" are changed and have not run either.

## Handing over, that an agent works or is done, and the lesson (2.9, 2.10, 2.12)

Red, `vitest run app/by-keys/handed-over.test.ts`, with functions that gave nothing:

```text
   × the page goes along in the version that was seen, and the result waits for a yes 3ms
   × only who wants it narrows the work to the page in front 1ms
   × a name behind an at sign says for whom it is, and is no part of the title at its beginning or end 0ms
   × it is said that nobody is there only if that is known 1ms
   × a result is told once, and only of work that was handed over here 0ms
AssertionError: expected undefined to deeply equal { name: 'work', …(6) }
      Tests  5 failed (5)
```

`app/by-keys/course.test.ts` was written together with its code. The first run of the lesson in Chrome failed at `Space`, because an example was a button, which `Space` presses.

Green: `vitest run` as a whole. In a real Chrome, as above: `H` with a page, with two chosen pages and with `@`, the words that stay after `Esc`, "Handed to the team" and `Z` that drops the task, nobody moved, and the line on the screen at 375 pixels. An agent then took the work and handed in a result while the person wrote. Nothing was said until they stopped, and "Show it" led to it. The lesson sent nothing.

What is told is only work that was handed over in this window since it was loaded. After that, the number at Today tells of it, as before. The mark of an agent stands only at the agents that the side list has, and was not seen in Chrome, because the space of the try has none there.

## The same again, and macros (5)

`app/by-keys/macros.test.ts` and `again.test.ts` were written with their code, and nobody saw them red.

In a real Chrome, as above, in a table of five teas: a value set by hand in one row, `.` on another one, `Z` that takes it back, a recorded value and "down", played with `Q` `Q` and with a letter, `R` refused as a letter, a stop before "Hand work to the team", a stop where nothing can take the value, and the macro still there after loading anew. The first run found two faults, which are mended: opening an entry beside the table was no step, and `Esc` there was none either.

A page is read before its value is changed, so what somebody else wrote meanwhile is refused as `both`, as with the mouse.

## Selecting parts of a page (6.1 to 6.3)

`app/page/editor/parts.test.ts` was written before its code, but both ran for the first time together, so nobody saw it red.

In a real Chrome, as above: `X` for a part, for all below its heading and for the whole text, arrows with and without Shift, `Esc`, a part carried and put back, one carried and taken back with a single `Z`, two deletions taken back one by one, `Z` for the text from outside of it, also after the line at the top is gone, `H` with the words of the part, the handle, and the handle with Shift. Looked at in light at 1280 and at 375 pixels.

Not tried: copying and cutting selected parts in a browser, dragging several with the mouse, the same in a page that is open beside a table, dark, and Safari's engine. Changing with AI (6.4, 6.5) is not built.

Carrying saved the page on the way, against "no version of the page was written". Red in Chrome: after two steps and three seconds the page had version 2, and after `Esc` version 3. Green after the change: version 1 both times, and one version once it is put down.

### 6.4 and 6.5, changing with AI, on 30 December 2026

- **Red first:** both test files failed, because what they test did not exist.
- **Green:** `suggested.test.ts` and `suggesting.test.ts`, 10 tests.
- **In Chrome,** with the new screens over the server of 0.2.0 and a script as the agent, in light at 1280 and in dark at 375 pixels: `X`, `I`, a wish, the answer of the agent below its parts with the new words marked, `Y` as one version by this person, `Z` with the old words and the suggestion back, `N`, and words that somebody else changed meanwhile, where `Y` replaced nothing and both stood with the comments.
- **Not seen:** the scenario "The yes to the page stays apart" was not walked. That `Y` never approves the page while parts are selected was seen once, as the line that says so. A real model has not answered. Safari's engine was not tried.
- **Found on the way:** a paragraph that somebody else just changed got the look of a link in the list of tasks, because both had the class `came`. The style is for links only now. The trial server still gives the old style sheet for that part, so the mended look was read in the built file and not seen.

### 4.1, 4.2 and 4.4, on 30 December 2026

- **The film `keys`** plays a day with keys only, on the new screens over the program 0.2.0, in Chrome, light. The film program throws an error at each use of the mouse, and it went through to the end: Today, the report, the yes, the hint, handing over, one value and the same on three more pages, other words from an agent, the result, the graph. 56 seconds, 2.61 MB. It is a try and lies outside of the repository, because no program is like that yet. The task stays open until it is recorded with the program of 0.4.
- **Different from the table in the design:** the day has "ask for other words" in the place of a comment on a number.
- **Found by it:** on a low window the answer of an agent came below the edge. Whoever has those parts selected sees it now.
- **Not done of 4.2:** the walk as a Rust test, Safari's engine, dark and 375 pixels for the whole day, Vietnamese and Japanese by hand, VoiceOver.
- **4.1:** the docs are written, and New page, Settings, Comments, Members, Tasks and Journal say their command too. The Rust part is not compiled.

### After the join with the views (42c4037e), on 30 December 2026

- **Red, then green:** macros stayed in the browser when a login ran out, and nothing ever removed them if it ran out while no page was open. `no macro is left when a person signs out, or when the server refuses their login` and `macros of whoever used this space here before are gone when somebody else opens it` failed first:

  ```text
  AssertionError: signs out: expected [ …(2) ] to deeply equal [ 'factkeep-look' ]
  AssertionError: expected [ …(3) ] to deeply equal [ …(2) ]
  ```

- **Change with AI:** `if the words changed, or stand there twice, nothing can be replaced` and `other words are offered only to a person who may write on this page now`. The rule of the second was there before, inside of a component. It is a function of its own now, so its red run said only that the function is missing.
- **In Chrome, light and dark:** two parts are copied, cut, brought back with `Z` and dragged together.
- `tsc` clean, `vitest` 1,157 passed.
- **First load:** 192,207 bytes without the keyboard and 195,735 with it. Macros, carrying and other words load later already, so loading them at the first use gives nothing more. What is left are the keys themselves and the list of commands. Leaving names and search words out of that list would give about 1,200 at most.
