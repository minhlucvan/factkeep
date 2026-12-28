# Design

The check stands in `Write::check`, beside the limit for the whole key, so every store has it and reading never asks. It is not in `Key::parse`, because then an old key could not be read any more.

**240, not 252.** A vault adds `.md`, and a file name takes 255 bytes. Artifacts get longer endings, such as `.folder` and two `_`, and a vault puts a number before a file that it keeps for a person. 15 bytes are enough for all of them.

**Its own error.** The text for a long key speaks of the whole key and would send people the wrong way.
