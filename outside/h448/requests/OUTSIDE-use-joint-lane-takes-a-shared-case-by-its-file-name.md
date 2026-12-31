OUTSIDE use: the joint lane takes a shared case by the first twelve bytes of its file's name, and a shared case under another name is left out of it with no word

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h448 (use, ergonomics; O4.4), host x86_64, default branch at `0c8b9e4804`, one run. A small one, row 5 of `OUTSIDE-use-table-seams`.

**What I saw.** The one test that holds the two runners to each other on the shared cases, `the_shared_cases_answer_alike_on_the_scripted_provider_and_a_real_build` (`crates/daemon/tests/portable_build/shared_cases.rs`), takes the files whose name begins `shared-case-` (line 29, `starts_with(b"shared-case-")`). I put my new shared case into `crates/portable-conformance/fixtures/` twice, once as `shared-case-2-corrected-twice.json` and once as `shared_case-2-corrected-twice.json`, the case's own name ("shared case 2, corrected twice: …") unchanged:

```
file name                                 the joint lane
shared-case-2-corrected-twice.json        FAILED: left and right are the lists of file names, and the new name is the one that differs
shared_case-2-corrected-twice.json        ok: the file is not compared, and nothing says so
```

Under the second name each runner's own directory lane still runs the file (`records/seams/5-file-name-with-another-prefix/`: `portable_build` has 3 red tests of counts where the first name has 4). What is lost is the comparison of the two runners' answers step by step, which is the lane that a shared case is named for.

Beside it, of the 11 files that do begin `shared-case-`, the lane compares 7 and passes over 4 in silence, by `carried` (lines 38 to 52): the files with a `caution`, a `hide`, a `reach`, an `end`, a `write` or a store put behind. The list of the 7 is pinned by name; the 4 are named nowhere in the test.

**What I would change.** In `shared_cases`, take a file also where its case's `name` begins `shared case`, so that the two spellings of "shared" are held to each other and a file that has one and not the other fails with its name; and print the files that `carried` passes over beside the count of those compared, in the line that the test already could print. A test's own change, a few lines, and the lead's to give or leave.

**Limits.** One arrangement, one run. No file of the tree is named so today.
