---
id: L-openspec-init-writes-to-home
type: lesson
date: 2026-12-25
status: absorbed
title: OpenSpec's setup installs skills for the whole computer
---

# OpenSpec's setup installs skills for the whole computer

## What happened

`openspec init --tools claude`, run in a trial folder, put seven skills in the home folder, where every project would load them. They were removed.

## Step changed

`knowledge/config.yaml` sets `skillsScope: project`, and the skills are committed in `.agents/skills`.
