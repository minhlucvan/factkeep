# How we send out a version

Today 1.9 went out with the old number in `web/version`, and nobody could install it. That was the fourth time.

1. Write the new number into `server/version` **and** into `web/version`.
2. Run all tests.
3. Only then set the tag.
