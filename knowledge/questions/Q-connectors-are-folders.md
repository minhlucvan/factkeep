---
id: Q-connectors-are-folders
type: question
date: 2026-12-25
status: open
title: Can a connector be only a program that fills a folder?
---

# Can a connector be only a program that fills a folder?

[[D-sources-in-surfaces-out]] names connectors for S3 and RSS as the next step after the first slice.

## Recommendation

Yes, and build none yet. `aws s3 sync`, `rclone` and `git pull` already fill a folder, and a tracked folder does the rest. Show this in the kit from data to report. Build the first connector when a real user has a source that no such tool can fetch.

This saves a protocol, keys and network code in the core. It costs disk space, and a second command before `refresh`.
