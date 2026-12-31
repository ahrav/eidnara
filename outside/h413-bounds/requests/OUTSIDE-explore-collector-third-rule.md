OUTSIDE explore: a third rule for the prototype, a series that applies for another reader holds no pass back (34 lines, a commit of its own)

## What I need

Nothing. This is an outside seat's finding for the lead. The ruling on `OUTSIDE-explore-collector-prototype` takes the two clauses of `039e72244e` as the input of ticket T1 and names "a one-page series that is applying" as a stated limit. This request shows that limit by a run and offers a rule for it as a commit of its own behind `039e72244e`, so that the ticket's input stands as ruled; take it into T1 or leave it.

## What I have

Seat h413 (explore, system; statement O2.3), host x86_64, default branch at `408858314f`, branch `eid-outside/eid-1/outside-h413-system` at `1cf219c7d2`; the rule is the commit `abc1a330ba` (`crates/daemon/src/lib.rs` +34 −0, and its tests). The product lines alone stand in `outside/h413-bounds/runs/prototype-third-rule.patch`.

**What the limit is, by a run.** A whole series of one page goes from staged to applying at once (`stage`, `lib.rs:1931` on the default branch), and its lineage question is asked behind that, on the store's blocking pool. While the question waits, `check_unpaged_transform_pages` falls to its last arm (`lib.rs:5701`) for every unpaged pass of the session, the owner's among them. The test holds the store's one blocking thread by a job of its own, as a slow volume holds it, sends the foreign route's whole series of one page and polls it 200 times, and sends the owner's unpaged pass meanwhile (`bounds_census_a_foreign_series_of_one_page_and_the_owners_pass_while_its_question_waits`, for a second root with no names and for another person at the same root; both sites gave the same lines):

| step | default branch's `lib.rs` | with the third rule |
| --- | --- | --- |
| 1 the foreign series of one page, polled 200 times | `pending_transform_count=1 total_staged_bytes=653` | the same |
| 2 the owner's unpaged pass meanwhile | `authority_transform_page_in_progress: transform is blocked until all transform pages arrive`, at once | no answer in 100 polls: it waits for the store, as every pass does |
| 3 the foreign series, once the store answers | `session_unresolved: this session is not open on this route; start a new session.` | the same |
| 4 the owner's unpaged pass, once the store answers | a new pass: `"committed":true` | the pass of step 2: `"committed":true` |

So on the default branch, and with the first two rules alone, each refused turn of a second tenant whose request is paged takes the owner's pass for as long as the store takes to answer its lineage question: the milliseconds of a read on a quiet store, and as long as a slow volume makes them.

**The rule.** The collector notes the route whose last page set a series applying (`TransformPageSession::applying_route`, set in the two places of `stage` that set the phase). The unpaged check gets one arm ahead of its last: where that route still binds the session for another reader, the pass goes on. It leaves the series as it is. The lineage rule then ends the series, or lets it into the session's lane behind the pass.

**Measured before and after.** One whole run of the seat's 15 tests on the default branch's `lib.rs` (the branch at `a34beef33f` for that file) and on the head: 13 passed and 2 failed in 67.4 s, and 15 passed in 67.2 s (`outside/h413-bounds/runs/run-census-default-branch.txt`, `run-census-prototype.txt`). The two that fail on the default branch are the two that the prototype holds, with these words:

```
a_series_of_another_reader_takes_no_pass_from_the_sessions_own_route:
  the owner's pass behind a parked page: authority_transform_page_in_progress: transform is blocked until all transform pages arrive
a_series_that_applies_for_another_reader_holds_no_pass_of_the_sessions_own_route_back:
  assertion `left == right` failed: the owner's pass while a foreign series applies
  left: Some("authority_transform_page_in_progress: transform is blocked until all transform pages arrive")
  right: None
```

That run also closes what `OUTSIDE-explore-collector-prototype` left unbuilt ("I did not build the default branch a second time to see the test itself fail there").

**The tree's own tests under the three rules.** `cargo nextest run --profile ci -p daemon --all-features --locked --lib`: 5014 tests run, 5014 passed, 19 skipped, 110.8 s (the seat's 15 among them). `cargo clippy -p daemon --all-features --locked --all-targets -- -D warnings`: 0 lines. `cargo fmt -p daemon` changes nothing, and `scripts/forbid-comment-markers.sh` prints no line.

**What stays open behind the three rules.** The owner's own page, where its pass is paged, is still answered `authority_transform_page_in_progress` ("the final transform page is being applied", the arm of `stage` at `lib.rs:1969`) while a foreign series applies. The first paged pass behind a restart of the daemon meets a parked series as on the default branch. The 64 series and the 128 MiB are one count for the data root.

**Limits.** In process, on a debug build; the store is held by a job of the test and not by a slow volume, so the run shows the answer and no duration. The wire test was not run again for this rule: it does not reach a series that applies.
