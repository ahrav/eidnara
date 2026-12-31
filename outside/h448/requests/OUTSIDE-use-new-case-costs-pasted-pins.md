OUTSIDE use: one new shared case in the release's directory costs sixteen pasted numbers over five red rounds, and leaves twelve comment lines of hand counts stale

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h448 (use, ergonomics; O4.4), host x86_64, default branch at `0c8b9e4804`, debug build, one run a round. Part 3 of my bet (table `OUTSIDE-use-table-seams`, rows 1, 2 and 9): what the tree asks of a person who adds one well-formed shared case, by the red tests' own words. The case is `shared-case-2-corrected-twice.json` (14 steps; both runners pass it).

**What I saw, the release's directory** (`crates/portable-conformance/fixtures/`). The file, and nothing else, turns 8 tests red in two lanes. I made the edit that each red test asks for and ran the lanes again, six times:

```
round 1  8 red   behind_the_end.rs:219 (1, 50); through_client.rs:67 (109, 236, 151); through_program.rs:142 and :202 (476, 20, 0);
                 portable_build.rs:3733 51, :3531 (397, 6, 14), :3913 (394, 20, 3); shared_cases.rs:102, the list of file names
round 2  4 red   through_client.rs:68 (476, 6, 14, 0); through_program.rs:143 and :202 496; portable_build.rs:3914 417
round 3  1 red   through_client.rs:72  482  "the client's calls"
round 4  1 red   through_client.rs:73  490  "the provider's Bind, Find and Read calls"
round 5  1 red   through_client.rs:74  8    "the restarts the provider took"
round 6  green   350 + 58 + 377 + 44
```

Sixteen numbers on 13 lines and one list entry, in 5 files. A test stops at its first failed assertion, so `through_client.rs` shows its five pins one round at a time. Each failure prints the number that would pass as `left`, e.g.

```
thread 'the_release_set_gives_the_same_results_through_the_contract_s_client_on_the_scripted_provider' panicked at crates/portable-conformance/tests/through_client.rs:67:5:
assertion `left == right` failed
  left: (111, 239, 154)
 right: (109, 236, 151)
```

and that is what a person pastes. The comments over these assertions say where the numbers came from: "counts by route are those worked by hand from the case files: 496 Bind, Find and Read steps (109, 236 and 151)" (`through_client.rs:27`), "the filter's log holds the count worked by hand from the case files" (`through_program.rs:105`), "count worked by hand from the case files" (`portable_build.rs:3883`). Behind the paste the pins hold what the suite counted of itself, and the comments still state the old sums: 12 comment lines in three files (`through_client.rs` 27, 32, 34, 35, 36; `through_program.rs` 105, 111; `portable_build.rs` 3483, 3691, 3883, 3885, 3887), which nothing holds to the assertions under them.

The same chain starts at a change of an existing shared case: one Find more at the end of `shared-case-2-outside-a-repository.json` turns 5 tests red, each with a count one above its pin (row 9).

**What I saw, version 2's directory** (`fixtures-version-2/`, the same case with `"versions": [2]`). 6 tests red, and green behind one round of edits: three counts (`suite.rs:3179` 79, `version_2.rs:35` 83, `portable_gateway/version_2.rs:75` 83), the list entry, and one thing that is no number: `version_2.rs:1250`, `cases with no planted fault: {".../fixtures-version-2/shared-case-2-corrected-twice.json"}`. I gave the case a row of the table above that line, `(Fault::ReadsTheHeadAtAnyRevision, "shared-case-2-corrected-twice", 10)`, chosen from the test's list of faults by its comment ("A Read behind a correction answers the head's content, whatever revision it sent"); the case does fail under it at step 10. So version 2's directory asks a new case to be shown able to fail, and the release's directory asks 16 numbers and no such thing.

**For the statement.** In both directories the walk ends with the new shared case run by both runners: the scripted provider's lanes pass it, the real build's lanes pass it, and the joint lane compares the two runners' answers on it by its file name. The pins are also why no row of my table leaves a runner out in silence.

**Where it stands.** `crates/portable-conformance/tests/behind_the_end.rs:219`, `through_client.rs:27-36` and `:67-74`, `through_program.rs:105-112`, `:142-143` and `:202`; `crates/daemon/tests/portable_build.rs:3483`, `:3531`, `:3691`, `:3733`, `:3883-3887`, `:3913-3914`; `crates/daemon/tests/portable_build/shared_cases.rs:94-102`. The patches of both walks: `outside/h448/records/seams/1g-green-with-every-pin/pins.patch` and `2b-the-pins-of-round-1/pins.patch` on the branch `eid-outside/eid-1/outside-h448-ergonomics`.

**What I would change.** Nothing in what the tests hold; the counts are a second reckoning of the routes and they catch a lost step. Two small things in how they read. (1) The totals that follow from the files alone (the count of files, and of Bind, Find and Read steps) can be counted in the test from the files' JSON, which is the hand count done by a second, independent reading; then a new file moves them by itself, and the pins that stay are the ones that say something of the suite (6 refused, 14 raw, 20 by the filter itself, 3 unavailable, the restarts). (2) Where a test holds several pins of one run, compare them as one tuple, so that one run shows them all; `through_client.rs:67-74` is five assertions that this case moved in five rounds. Either leaves the comments' sums to be redone by hand once, and (1) lets most of them go.

**Limits.** One case of 14 steps with one restart; another case moves other pins (a refused call, a raw line). The rounds are mine: a person who reads the whole test first can change `through_client.rs`'s five numbers in one round if they work each out by hand. Rounds 4 and 5 ran the one target alone.
