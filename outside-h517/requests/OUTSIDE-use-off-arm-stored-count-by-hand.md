OUTSIDE use: the addition by hand to row 1113: an off arm whose record says that it stored six memories gives the same page, byte for byte, and the step ends at 0

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h517 (use, usability; O6.4). The addition that the lead's answer of 07:57 UTC to `OUTSIDE-use-whole-trial-seven-by-its-own-records` welcomes for row 1113. Build: the default branch at `04aa09b269c69e9422a0215b43b8c2c1ea6d8fc6`; the step is `target/debug/examples/eval_runner` of that commit. The records are those of the seat's whole TRIAL `t2` (scripted model, made-up labels).

**A control first.** A copy of `t2`'s `records/`, `isolation/` and `fault-cases.tsv` in a new directory, scored and reported by hand as `packages/e2e-tests/README.md` gives the two lines (`eval_runner compare-score --run <new>/records --labels <file> --out <new>/scores.json`, `eval_runner compare-report --run <new> --scores <new>/scores.json --out <new>/report`): both steps end at 0, and the page is the command's own page, byte for byte (sha256 `8a3a3bcde7a4a5b5327838307618c8cadd2ef3bfcf3eb3ea42cda70d96e8c6fc`, `cmp` silent).

**The plant.** A second copy in which one member of one head is changed: in `records/opencode-aged-eidnara_off.jsonl`, line 1, `run.stored_memories` reads `{"count":6}` in the place of `{"count":0}` (six is what the `eidnara` arm of the same cell stored). That is the record that an arm with Eidnara "off" would leave if it had stored what the arm with Eidnara on stored.

**What the steps did.** `compare-score`: status 0. `compare-report`: status 0, its line `{"no_gate":["kind_not_stated"],"report":{"path":"…/p1-off-stored/report/report.md","sha256":"8a3a3bcde7a4a5b5327838307618c8cadd2ef3bfcf3eb3ea42cda70d96e8c6fc"}}`. The page is the control's page, byte for byte (`cmp` silent): no line of it holds the count.

**What that shows and what it does not.** The page and the scores read no stored count of an off arm, so a record that says "off, and six memories stored" is reported as one that says "off, and none". It does not show a build whose off switch fails: the count was changed by hand in a record, and no arm was made to store with memory off. On the command's side the same holds by reading: `packages/e2e-tests/src/ab-eval/compare.ts:965` hands the closing lines `stored: null` for every means but `eidnara`, so `usage.ts:175` (`stored === false`) prints nothing for an off arm whatever it stored.

**What I would change** (as in the request above): the step prints "stored memories" for `eidnara_off` and says in words where the count is not 0; the command ends nonzero with a line "`<arm>`: Eidnara stored a memory with its memory turned off" where an off arm's count is above 0.

**Records.** `~/research/outside/runs/plants/p0-control/` and `p1-off-stored/` (each page and the step's line; the changed record); they go to the seat's branch under `outside-h517/`.
