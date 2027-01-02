---
id: D-a-tour-guides-the-first-day
type: decision
date: 2027-01-01
status: proposed
title: A five-step tour at /tour guides the first day before any seeded demo space
---

# A five-step tour at /tour guides the first day before any seeded demo space

## Decision

The first-day help is a five-step walkthrough at `/tour`, offered from **Get started** on a new Home and from a quiet link under the pages on an everyday Home. It explains pages, history and approvals with labelled static examples and ends at **Write your first page** or **Back to Home**. It adds no pages to the person's space. A seeded demo space with sample pages is not part of the 0.5 first-day slice; it would be a later change of its own.

## Why

- The owner asked for **Welcome to Factkeep / GET STARTED** back and allowed either a demo space or a walkthrough. A tour adds no invented content to the person's store, needs no cleanup, and works on the free, account-free desktop.
- Five short steps fit the three-minute aim: welcome, writing, history, helpers asking first, and making the space yours. A person can skip at any step and write straight away.
- The tour is a real page inside the app Frame, not a modal or a separate public demo. It can be linked to, uses the real side list, and needs no focus trap or new route server.
- The owner also asked for good UI/UX on the first day and every day. A new space gets the Get started card; an everyday space lists its pages first and keeps only a quiet tour link. Onboarding never becomes permanent clutter.

## What would reverse it

- People want to write, change and approve inside a sample without touching their own pages. Then add a clearly marked demo space with its own sample content and a way to remove it, and keep `/tour` as the introduction.
- People do not find or finish the tour, or a stored “seen” mark is wanted. Then record it per person, let the first-day card retire, and move the tour under Help while keeping the quiet link on Home.
- The static examples feel too passive. Then make one optional real action inside a dedicated demo space, not inside the person's own space.

## Amended, 2 January 2027 (owner comment C2)

The tour is now a guide to real features: six steps, each with a real screen picture, two to four sentences and a **Try it** action that opens the real feature (write a page, search, a page's history, bring in notes, hand work, make a space or open Settings). A reader sees the steps without the write or create actions. It still adds no page, sends no request on view and asks for no account, key or setup. See `teach-real-features-in-the-tour` and `D-one-page-one-click`.
