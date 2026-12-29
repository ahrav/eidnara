OUTSIDE explore: addendum to "a search rebuild's hold takes every captured text that is past its 30 days": the one-term change I named turns one test of the tree red, and where the finding applies

## What I need

Nothing. This is an outside seat's addendum to its own finding `OUTSIDE-explore-hold-renews-due-captures.md`, which the lead took at 05:19 UTC. It corrects one sentence of that finding and adds its scope. The runs and the failing test of the finding stand as filed.

## What I have

Seat h232 (explore, system), host x86_64, the default branch's tip `ba46d9455`, 29 December 2026.

**The sentence I correct.** I wrote under "What I would change": "In `EXPIRED_UNPINNED_SQL` that is one more term on the pin (`p.created_at <= e.retain_until`), which turns the test green as it stands". When I filed it I had not run the change. I have now, in the working tree and off the branch (the branch still holds the failing test alone, commit `b059f198c`), with that one line added in `crates/kernel/src/local_file.rs`:

```
$ cargo test --locked -p daemon --test workspace_lifecycle evidence::
test evidence::a_capture_past_its_deadline_ends_behind_a_rebuild_of_that_day ... ok
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 71 filtered out; finished in 1.26s

$ cargo test --locked -p daemon --test harness_sources
test harness_capture_expiry_keeps_held_and_cited_evidence_and_drains_in_pages ... FAILED
assertion `left == right` failed: held captures are skipped
  left: CaptureExpiry { retired: 63, retained: 1 }
 right: CaptureExpiry { retired: 0, retained: 0 }
test result: FAILED. 66 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.87s

$ cargo test --locked -p kernel local_file                              8 passed
$ cargo test --locked -p daemon --lib source_capture_tests::            92 passed, 1 ignored
$ cargo test --locked -p daemon --lib candidate_pass_tests::            43 passed
$ cargo test --locked -p daemon --lib memory_reviewer_switch_tests::    154 passed, 3 ignored
```

So the term does turn my test green, and it turns one test of the tree red. That test (`crates/daemon/tests/harness_sources.rs:4076`, the catalog's F12: "a live hold keeps an expired capture until the hold lapses") stamps its 65 captures at 1,000 ms of the epoch (`const NOW: i64 = 1_000`) and takes its hold at the host's clock, so under the term every hold of it reads as taken behind the captures' deadline, and the sweep at the fixture's deadline retires 63. The test's two clocks cannot be brought to one by a change of its constants alone: its hold lasts one day of the host's clock and its sweep runs 30 days on in the fixture's. So the term is not the small change I called it; it needs that test laid anew on one clock, and I did not do that.

**What that leaves of "what I would change".** The Kernel's rule that a live hold keeps a capture is one the tree holds by a test and a catalog entry, and I would leave it. The fault is one step up: the search lifecycle takes a new hold of 30 days over every live descriptor at each rebuild, the captures that are already due among them, and a restart always brings a rebuild ahead of the first sweep. Two changes there need no change of the Kernel's rule, and I prototyped neither:
- the daemon runs the sweep of due captures once ahead of the lifecycle owner's first slice of a start, and ahead of a rebuild that it records for `CatchUpHoldLost`;
- or the census of a seed leaves out a descriptor whose evidence is past its `retain_until` at the time of the capture, so that a due capture is neither written into the new family nor held.
Under either, my test as it stands would stay red, since it rebuilds first and sweeps afterwards by hand; a test of the first change runs the daemon's own start on a home with a due capture and reads the count of retired rows, as the labs d5 and d6 did on the real build (0 of 93 against 88 of 93).

**Where the finding applies.** The README says of the search index (l.507): the daemon "loads the embedding model when it finds the two admission records of the search index, or when a client asks for the model itself. A standard installation has neither". So a standard installation runs no search projection, takes no source hold, and its sweep is the one of lab d6: the finding is of a home on which an operator installed the admission records (`eidnara-host install-search-admission`) and turned `source_capture.enabled` or `memory_reviewer.enabled` on. The same holds for the finding `OUTSIDE-explore-removed-search-files-stay-gone.md`, and for the rows S and G of the table: they exist on such a home alone. My labs ran that widest configuration and no standard one.

Evidence on this host: `~/research/outside/evidence/tests/test-fix-evidence.log`, `test-fix-harness-sources.log`, `test-fix-kernel.log`, `test-fix-lib.log`.
