# How we send out a version

1. Write the new number into `server/version` **and** into `web/version`. Both, or the installer stops.
2. Run all tests.
3. Only then set the tag.

**Why:** 1.9 went out with the old number in `web/version`, and nobody could install it. The same happened with 1.6, 1.7 and 1.8.
