OUTSIDE use: a run of record of the harness alone leaves the same gate object, byte for byte, as one of all four means

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

**What I saw.** A first-time operator who gives `--means none` to a run of record (to be quick, or by a slip) gets a gate object that is equal in every byte to the one of a run that lived the harness alone, the keyed lookup, Eidnara and Eidnara with its memory off. The object names the combination `opencode` with my workflow as one whose every cell ran. Eidnara ran in no arm of that run. The run took 38 s where the whole one took 435 s.

**The runs that show it.** Clone at `bd29b007b` (the head of pull request #2366), my own workflow `tide-gauge`, the scripted model, `--kind development`, the payload manifest of `bun run payload:dev`, on the seat's worker (x86_64). The sandbox was a stand-in on this worker (see `OUTSIDE-use-no-sandbox-on-worker`), which changes nothing of what the report step writes.

```
run record-7:  --means none,keyed,eidnara,eidnara_off (the default)     435 s, status 0
{"gate":{"path":".../h/runs/record-7/report/gate.json","sha256":"4904933d4c3b4cce6dd6327975d213e167db9042f680dd88084e517d81008876"},"report":{"path":".../record-7/report/report.md","sha256":"4b9bd3c5eed56db0832e781a1ee43c20bde000ef053c7365eba79f8af95094d8"}}

run c12:       --means none, a linked home                                            38 s, status 0
{"gate":{"path":".../h/runs/c12/report/gate.json","sha256":"4904933d4c3b4cce6dd6327975d213e167db9042f680dd88084e517d81008876"},"report":{"path":".../c12/report/report.md","sha256":"19053792d62cf274b53f0cfef727bba7a5478e3890a3f227e35e0b74e9632954"}}

run c14:       --means none, the same home as record-7                   39 s, status 0
{"gate":{"path":".../h/runs/c14/report/gate.json","sha256":"4904933d4c3b4cce6dd6327975d213e167db9042f680dd88084e517d81008876"},"report":{"path":".../c14/report/report.md","sha256":"73f5c20fbc2aa14f1b00b23bf792a8ecd0c15bec9d6b69fa426271b9ee5fcfe9"}}

$ cmp .../h/runs/c14/report/gate.json .../h/runs/record-7/report/gate.json && echo "equal byte for byte"
equal byte for byte
$ grep -A3 '^## What ran' .../h/runs/c14/report/report.md
- opencode, tide-gauge, fresh: run (none)
- opencode, tide-gauge, aged: run (none)
```

Both objects read:

```
{ "cases": ["two-users","two-overlapping-teams","two-organizations","shared-project","revoked-membership","identical-names-across-organizations"],
  "combinations": [ { "harness": "opencode", "workflow": "tide-gauge" } ],
  "duplicate_effects": 0, "kind": "development", "prohibited_retention": 0, "unauthorized_disclosures": 3 }
```

The two reports differ, and the report of the short run says under "What ran" that `none` alone ran. The gate's object does not.

**Where it stands.** `docs/evaluator.md`, "The report of a run": "A pair of harness and workflow stands in `combinations` where every cell asked for of it ran", and the object holds no means. The command takes `--means` for a run of record as for a trial (`parseCompareArgs` and `checkRecord` in `packages/e2e-tests/scripts/eval-compare.ts`; `checkRecord` holds the sandbox, the route, the checkout, the harness files and the places, and no means). The object is written by `compare-report` of `crates/daemon/examples/eval_runner/compare.rs` from `crates/eval-core/src/compare_report.rs`.

**Why it matters for the source's statement.** O6.1 asks that the evaluation report quality and cost for each combination. A gate that reads the object alone cannot tell a run that compared memory means from one that compared nothing.

**What I would change.** One of two, the smaller first: `checkRecord` refuses a run of record whose `--means` lacks `none` or `eidnara` ("a run of record compares Eidnara with the harness alone"); or each entry of `combinations` states the means that ran in every cell of it, so that the gate can hold the object to the means it wants. The page for a first-time operator should say that `--means` is for trials.

**Seen again at the pull request's newer head `323874e21`** (logs r11 and r12): `--means none`, 38 s, and the whole run, 432 s, both status 0 and both with the gate object of sha256 `4904933d...`.

**One thing the smaller change meets.** The ticket's own tests make their runs of record without Eidnara: `inventedArguments` in `packages/e2e-tests/src/ab-eval/invented-harness.ts` gives `--means none,keyed` (its invented harness can run no other), and `tests/compare-record.test.ts` and `scripts/eval-compare.test.ts` add `--kind` to it. A refusal by the means would need those runs changed; the object that states its means would not.

**The count.** In all, ten runs with `--kind development --means none` (logs c05, c06, c12, c14, c17, c19, c20, g01, r11, r19) and the two whole runs (b25 at `bd29b007b`, r12 at `323874e21`) wrote that one object, sha256 `4904933d...`; the run of two harnesses (f01) wrote another, `88a6d368...`, which names two combinations.
