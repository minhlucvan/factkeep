---
id: D-accounts-stay-separate
type: decision
date: 2026-12-25
status: active
title: Accounts stay separate
---

# Accounts stay separate

## Decision

An account is a wall. A program opens a store for one account and cannot name another. There are no permissions on single facts. Sharing happens inside an account, between spaces.

## Why

- The owner chose this over permissions on each fact.
- One rule at the door is easy to test. A rule on each fact can be forgotten in one query.

## What would reverse it

Two accounts have a real need to share live facts, and a copy will not do.
