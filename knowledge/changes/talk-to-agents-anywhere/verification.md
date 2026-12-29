# Verification

Nothing is built. This is the proof of the gap that part 0 closes, on 29 December 2026.

## Red

Two tests, written into `crates/team/tests/talking.rs` only for this run and taken out again, so that no failing test stands in the branch. `with_walls` of that file closes the page to all but Ana. Run with `cargo test -p factkeep-team --test talking`, on the memory store and on SQLite, with the same result. The vault store was not run.

**An agent that may not read the page is named.** Ana names `agents/stock` on the closed page, and expects a refusal:

```text
an_agent_that_may_not_read_the_page::memory ... FAILED
the agent was asked about a page that is closed to it
```

The test beside it, for a person, passes: `a_person_who_may_not_read_the_page ... ok`.

**What a claim gives.** Ana asks about the marked words "42 shops", then the page is closed to the agent, and the agent looks into its inbox and claims. Shortened:

```text
what_a_claim_gives_of_a_closed_page::memory ... FAILED
inbox: [Line { title: "Is this right?", … }],
claim: Some(("Is this right?", [Input { key: Key("shop/launch"), version: Some(Version(1)), … }],
  Some("It is about these words: \"42 shops\"\n\n")))
```

## Whether it can happen today

`with_walls` is called in tests only, in `release/0.2.0` and here, so on a server each page of a space is open to everyone in it. This was read in the code, and not tried on a running server.
