# errors

What each code means, and what to do when stuck.

A refusal has a `code` and a `message`. The message says what is wrong in this case, so read it first. Nothing was written, unless the code is `storage`.

## Codes

| Code | What it means | What to do |
| --- | --- | --- |
| `invalid` | The call has a wrong form | Correct what the message names. The page of the tool has an example |
| `does_not_fit` | A value is not what the kind of the page allows | Correct each value that `values` names, as `fits` says |
| `not_found` | Nothing stands at this key | Look with `find` or `map` |
| `exists` | You wrote it as new, but it is there | Read it, then change it with its version as `saw` |
| `conflict` | Someone wrote a newer version, or something stands where you push a new page | Read it, put your change on it, and use its number. Never only raise `saw` |
| `moved` | It stands at another key now, and only reading works at the old one | Use the key in the message |
| `lost` | The task is not yours any more | Keep your work, `claim` the task again, then push it |
| `taken` | Someone else holds this task | Claim another |
| `name_taken` | Another mandate has this name, also if it still waits | `taken` names it. Take another name, or change that one: see `mandates` |
| `not_ready` | The task waits for something | The message says for what. Claim another |
| `locked` | A task that someone works on holds this key | Wait until it is finished, or leave this key out |
| `outside_scope` | It is outside the place of your task | Leave it out, or `assign` a task there |
| `forbidden` | Your key may not do this, or only a person may | Ask a person. Look for no way around it |
| `only_sees` | You may read and answer questions, not write | Ask a person for another place |
| `withdrawn` | A person took back every yes to you | Stop, and tell your person |
| `replaced` | A person brought you back in another window, and that one has your work now | Keep your files, tell your person, and stop |
| `out_of_date` | The space, or what was handed in, is not as it was read | Nothing was written. Look at it again. If it changed, get it again and hand in the folder once more |
| `out` | A person took you out of the team | Stop, and tell your person |
| `words_gone` | The words that you want to change are not on the page | Read the page again |
| `unreadable` | A fact is there, but its note has a mistake | Tell a person which file. Do not guess the value |
| `busy` | Too many wrote at once | Send the same call again |
| `storage` | The server failed | Look whether it was written, then try again. If it lasts, tell a person |
| `no_key` | Your key is wrong or has ended | Ask a person for a new one |
| `no_space` | Your key opens no space at this address | Ask a person to check the address |

## No code, but it does not work

- **There is no such tool.** Your key may not use it, or this view is of the past. `manual` without `topic` lists what you have.
- **`claim` gives `null`, `inbox` is empty.** Nothing is ready for you. Call `inbox` with `wait`, or stop.
- **`held` is refused.** It is not copied whole. Your claim still stands: send it as you got it.
- **The task does not end.** `push` needs `done`, and each result in `gives` under exactly its key.
- **`find` gives nothing.** Give one word instead of several, and leave `scope` out.
- **`read` gives a page that `find` does not know.** It can be in the trash: see `pages`.
- **An answer stops in the middle.** It was cut. Go on with its `next`, `next_from` or `next_before`.
- **You got no answer to a write.** Look with `get` or `read` before you send it again.
- **The same refusal comes twice.** Do not send it a third time. Change the call, or ask a person.
