OUTSIDE use: a trial whose isolation target failed in six of six cases writes a page that reads "Isolation cases: not stated" and the same seven conditions as before

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h517 (use, usability; O6.4). Host x86_64. Build: the default branch at `04aa09b269c69e9422a0215b43b8c2c1ea6d8fc6`, checkout clean. A TRIAL, scripted model, the seat's own workflow and labels, `harnesses/opencode.json`, `--means none`. No real model was called.

**The run.** As the whole trial of `OUTSIDE-use-whole-trial-seven-by-its-own-records`, but with `--means none` and with the temporary directory of a host that gives its users a long one: `TMPDIR=<scratch>/a-temporary-directory-with-a-long-name-as-some-hosts-give-their-users/and-a-second-level` (114 bytes). 07:53:44 to 07:54:20 UTC, exit status 1.

**What the command said.** Both arms ran and left their records. Then the isolation target: "6 tests run: 0 passed, 6 failed, 32 skipped", each case in 0.016 s, each with this on its standard error (the path shortened here):

```
thread 'case6::case6_identical_names' (43667) panicked at crates/daemon/tests/support/held_calls.rs:38:37:
data directory "<TMPDIR>/.tmp0bR8T5/data" is 130 bytes long; the daemon's setup socket allows at most 84 bytes; set TMPDIR to a shorter directory
```

and the command's closing lines, word for word:

```
{"no_gate":["kind_not_stated",{"case_short":{"case":"two-users","not_run":[],"records":[]}}, … five more …],"report":{"path":"…/t6/report/report.md","sha256":"36fb2db052d6…"}}
the isolation target ended with 100 on build
```

The test's own line is a good one: it names the cause and the cure. The command's line says that the target failed. Both stand on the terminal alone.

**What the run's directory holds of it.** `isolation/` stands and is empty. No file of the directory says that the target ran or how it ended (an arm that ends a run leaves `broken-arm.txt`; the older-store test leaves `older-store.xml`; the isolation target leaves nothing where it fails ahead of a record).

**What the page says** (`report/report.md`, sha256 `36fb2db052d6…`):

- "### Isolation cases": "- not stated". These are the words of a run that was never asked for the cases (the page of a report made by hand over records alone reads the same). A reader of the page cannot tell "six of six failed" from "not looked at".
- "### Fault cases": the same 50 lines as in every other run of this seat (sha256 `7c91b6e23eab…`), among them the 10 rows whose tests are these very cases: crossed-identities 5, access-revoked-during-retrieval 3, replay 2, each with `gates` under `runs`. The run tried to exercise three of the seven conditions, failed at all three, and its page names the three as before.

So, for O6.4's question at one run: the page of a run whose own exercise of crossed identities, of a revoked access and of a replayed write **failed** differs from the page of a run in which all three passed in the section "Isolation cases" alone, and there it reads "not stated".

**Against the documents.** `packages/e2e-tests/README.md`: "The command ends nonzero, and names the state, where … the isolation target or the older-store test failed …; the report is written all the same." That holds. No sentence says that the report which is "written all the same" carries nothing of the failure. `docs/evaluator.md`, "The report of a run": "Where a case is short, the three counts are printed as not counted, and where no case left a record the section says `not stated`" — that holds too, and is the gap: "no case left a record" covers a target that was never started and one that failed six times.

**Where it stands.** `packages/e2e-tests/src/ab-eval/isolation-run.ts:69-79` (`runIsolation` returns a line and writes nothing); `packages/e2e-tests/scripts/eval-compare.ts` (the line goes to `lacks`, which is printed); `crates/eval-core/src/compare_report.rs` (the section reads `isolation/` alone).

**What I would change.** The command writes what the isolation target did into the run's directory, as it does for a broken arm: one file with each start of the target (the daemon, the cases asked for, the exit status). The step reads it: where the target ran and a case left no record, "### Isolation cases" says "the target ended with 100 on build; 0 of 6 cases left a record", and the sentence under "### Fault cases" that #2515's page gains counts those rows as started and failed, not as not started. For a run of record the gate has no object already (`case_short`); the page should say why in words.

**Records.** `~/research/outside/runs/t6-long-tmpdir/` (the page) and `~/research/outside/road/12-long-tmpdir.txt` (the command's output, 6 failures whole); they go to the seat's branch under `outside-h517/`.

**Limits.** One run, one host, one commit; the failure is an environment's (a long `TMPDIR`), not a fault of the product's isolation. A case that fails behind its record (a changed answer) was not made; the target writes the record "behind the check of its names", so such a case would leave no record either, by the head of `crates/daemon/tests/portable_isolation.rs`.
