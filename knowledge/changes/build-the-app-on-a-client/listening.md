# Listening to the app

**Nobody has done this yet.** It is for someone who knows a screen reader, before the first release (task 3.5). The steps are for VoiceOver on a Mac, about 20 minutes. First in Safari, then in Chrome.

Until the app has these parts itself, the trial has them:

```bash
pnpm --dir web run trial
FACTKEEP_LISTEN=1 cargo test -p factkeep --test server walk::trial::a_person_listens -- --ignored --nocapture
```

It prints two addresses, and a line with `"rule"` for each safety rule that the browser reports as broken. Control+C ends it.

1. Open the first address, ending in `parts.html`. Command+F5 turns VoiceOver on.
2. Press Tab until "More for this page". If Safari skips the button, press Option+Tab. **Is it said that it opens a menu?**
3. Press Enter, then the down arrow twice. **Is each entry said?** Press Escape. **Is it said that one is back on the button?**
4. Press Tab to "Who should know this" and type `ch`. **Is it said how many people were found?**
5. Press the down arrow, then Enter. **Is the name said that one is on, and then the one that was chosen?**
6. Open the second address, ending in `page.html`. The first Tab goes to the title, the next one into the text. **Is it said that one can write there, and that Escape and then Tab leaves it?**
7. Move through the text with the arrow keys. **Is it said which part is a heading and which is a list?**
8. Type a few words. With a Vietnamese keyboard, type "đường". **Is every letter there once?**
9. Paste formatted text from a website. **Is it said that the form was left out?**
10. Press Escape, then Tab. **Is "Ask a question" said?**
11. Command+F5 turns VoiceOver off.

What was heard goes into `verification.md`, with who listened, the date, the browser and its version.
