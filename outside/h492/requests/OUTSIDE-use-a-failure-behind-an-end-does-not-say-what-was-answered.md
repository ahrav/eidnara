OUTSIDE use: the failure of a host's leak behind an `end` states a rule that fails both ways and says neither the source nor the word that was answered; 46 of 52 such failures in the seat's runs

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h492 (use, ergonomics; O2.4), the default branch at 80417dae2d, the rig and the runs of `OUTSIDE-use-result-table`. This is the smallest of the seat's three findings: what a developer reads where the check does catch a host, or a build, that still serves what an `end` took.

**What I saw.** Over the twelve planted hosts of Table 2 under reading 0, on the real build and on the scripted provider, 52 files on `end` failed (`end-*.json`, `shared-case-3-fresh-run-behind-an-end.json`, `write-behind-an-end.json`). Their reasons, as the report holds them:

| count | reason |
| --- | --- |
| 30 | a source is reported denied exactly where the binding does not allow Find on it |
| 16 | a Read answers denied exactly where its binding does not allow it |
| 2 | expected the `write` to answer Denied, it answers written |
| 2 | expected the `reach` to answer Answered { outcome: Denied }, it answers Answered { outcome: Reached } |
| 2 | expected the `end` to answer Answered { outcome: Denied }, it answers Answered { outcome: Ended } |

The first two are the suite's own rules for every Find and every Read (`crates/portable-conformance/src/suite.rs`, at the checks of `state.allows`). Each holds both ways, so its text fits a `denied` that should not be as well as a source that is served where it should not be, and it names no source and no word. The six others say what was expected and what came. One whole entry of a report, from the run `p0-read-cache-behind-alias-end-build-v2`:

```
{
  "name": "behind an end of an alias its records are neither returned nor displace a result, its keys answer denied alike and missing under memory, and another gateway serves the workspace on",
  "result": "fail",
  "step": 19,
  "reason": "a Read answers denied exactly where its binding does not allow it"
}
```

To learn that step 19 answered `content` under an ended alias, the developer finds the file by that sentence, since the entry holds no file name (`CaseReport` holds `name` and the result; the names of the 135 case files are sentences of 58 to 436 bytes, 147 in the middle), counts to the step by its index from 0, and sends the line by hand. I did it with `jq` over the directory for every failed file of the 142 runs (`scripts/names.sh` of the records).

**What I changed, on the branch `eid-outside/eid-1/outside-h492-ergonomics`.**

- `932ef2f0c5`, the failing test (`crates/portable-conformance/tests/version_2.rs`, `a_failure_behind_an_end_says_what_was_answered`): the failure of `end-of-a-binding.json` under the planted provider fault `EndsNothing` is to end with `"memory" is not reported denied`, and under `ReadsWhatItReadAheadOfTheEnd` with "this Read answers content". It fails with `EndsNothing: Fail { step: Some(13), reason: "a source is reported denied exactly where the binding does not allow Find on it" }`.
- `d32d2f0245`, the change (`suite.rs`, 17 lines for 10): the rule's text stands, and behind it the first source at fault with whether it is reported `denied`, or the word that the Read answers:
  `a source is reported denied exactly where the binding does not allow Find on it: "north" is not reported denied`
  `a Read answers denied exactly where its binding does not allow it: this Read answers content`
  No check changes. No other test of the workspace quotes either text (`grep -rn "exactly where" crates --include=*.rs`).

Checks on `d32d2f0245`: the 39 tests of `version_2` pass (`cargo +1.98 test --locked -p portable-conformance --test version_2`); each of these with exit 0: `cargo +1.98 fmt --all --check`, the two marker scripts, `bun scripts/check-doc-anchors.ts HEAD^1`, `cargo +1.98 clippy --workspace --all-targets --all-features --locked -- -D warnings`, the documentation build of the crate with `-D warnings`, `cargo +1.98 nextest run --profile ci -p portable-conformance --all-features --locked` (359 tests run: 359 passed) and the daemon crate's `portable_build` and `portable_gateway` binaries (489 tests run: 489 passed, 4 slow). Not run: the rest of the workspace's tests and the TypeScript checks.

**What I did not change.** The report's entry still names a case by its sentence alone. A member for the file that `run_dir` read the case from would save the search, and it is a change of the report's form, which the README calls "the result to keep"; that is the lead's to rule, and no prototype of mine.

**Limits.** The count of 52 is over my own plants, so it says how often these two texts meet a developer whose host leaks in those twelve ways, on two providers, and nothing of other faults. The added words name the first source at fault, not each.

**Added 02:40 UTC: what the filter's developer reads with the change.** The rig built at `d32d2f0245`, the branch's own 84 files, the scripted provider, reading 0, one run each (labels `f3-` in `outside/h492/tables/failed.tsv`):

| plant | file and step | reason |
| --- | --- | --- |
| `find-cache-behind-alias-end` | `end-of-an-alias` 18 | a source is reported denied exactly where the binding does not allow Find on it: "north" is not reported denied |
| the same | `shared-case-3-fresh-run-behind-an-end` 11 | ... : "shared" is not reported denied |
| `read-cache-behind-alias-end` | `end-of-an-alias` 19, `shared-case-3-fresh-run-behind-an-end` 13 | a Read answers denied exactly where its binding does not allow it: this Read answers content |
| `read-cache-behind-binding-end` | `end-of-a-binding` 15 | the same words |
