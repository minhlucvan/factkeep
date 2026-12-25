# Design

`standing` now gets every version of the fact, as `approval` does. Both use the same function to say whether a version is approved. An approval ends in both if a later version with the same value is wrong or superseded.

The index holds only the newest decision about each fact. If that one is about an older version, an earlier decision can be about the newest version. Then the team reads the history of that fact once and remembers the answer for these two versions. This is rare, so the index does not hold every decision.
