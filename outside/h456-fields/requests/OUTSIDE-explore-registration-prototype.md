OUTSIDE explore: a registration of salted commitments makes "fixed before the first run of record" a fact of the run's files (prototype, tip against prototype over twelve planted changes)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h456 (explore, fields), statement O6.3, first half. The finding `OUTSIDE-explore-order-not-shown` shows that at
the tip a0b06f5f8 no run of record shows when its thresholds, its labels or its held-out pair were fixed. This one is
the idea with a prototype behind it: branch `eid-outside/eid-1/outside-h456-fields`, no pull request (measured at
f7e8482caf; the commits behind it add records, the requests, one case of a standing test and a comment).
The prototype is the commits 292f2f4730, b652c714d5, ab0ffe3532, a11b33f3da and f7e8482caf, with tests of the command in
73a0ac9d23; the other commits hold the measurement, which stands under `outside/h456-fields/`. Host x86_64.

**The idea.** Three fields solve this problem, each a part of it. A clinical trial registers its outcomes before the
first patient, so a switched outcome shows as a difference between register and paper. A sealed bid publishes a
salted hash and opens it later, so a value is fixed without being shown; here the values must stay out of the tree
(the arms read it, and #2027 keeps a threshold's value, a label and which harness and workflow a run is for out of
it). And a version history orders events without a clock: what stands in the commit that a run names came before the
run.

**What the prototype does** (250 production lines: TypeScript 178, Rust 72; tests and documents beside them).

- `packages/e2e-tests/registration.json`, one a checkout, tracked: a commitment `thresholds` and, under `held_out`,
  `harness`, `workflow` and `labels`. A commitment is the SHA-256 of four lines: a schema word, the part's name, a
  salt of 64 hex digits, the SHA-256 of the file. It states no value, no label and not which pair is held out; two
  registrations of the same files share no commitment (`src/ab-eval/registration.ts`, 85 lines, with a reference
  vector from coreutils in its test).
- The salt stands in an opening beside the labels, hidden from the arms as they are, and each run of record takes it
  as `--opening`. `bun run eval:register` makes both files (31 lines).
- `eval:compare --kind` (`scripts/eval-compare.ts`, +60 lines) refuses, with "Nothing was started": no `--thresholds`;
  no `--opening`; a checkout whose commit holds no registration, or whose working tree holds another one than the
  commit; thresholds that do not open it; under `held_out` a harness file, a workflow or labels that do not open the
  held-out ones; under `development` a harness file or a workflow that does.
- It names `labels`, `thresholds`, `workflow` and `registration` at the head of the manifest's `binaries` by their bytes at the
  start and holds them at the end, by the mechanism that holds the binaries (the payload's manifest already stands in
  that list as a file that is no binary).
- `eval_runner compare-score` writes `scored_under`, the SHA-256 of the labels and thresholds as it read them.
  `compare-report` writes no gate object (`not_scored_under`) where the manifest names such a file and the scores
  are of another one or of none, prints "- scored under: ..." below the verdicts, and puts the registration's SHA-256
  into `gate.json` as `registration` where the manifest names one (Rust, 72 lines). The stored object of the
  invented run keeps its bytes, as ticket #2625 asks of its member `ran`.

**The measured comparison.** The same file as in the first finding, with `H456_REGISTERED=1`:

```
cd packages/e2e-tests
H456_REGISTERED=1 H456_TABLE=<file> H456_KEEP=<dir> \
  bun test ../../outside/h456-fields/compare-order.measure.test.ts --timeout 600000
```

`1 pass, 0 fail`, 25.9 s. The prototype's column is of the run of 18:36 UTC at f7e8482caf; eleven earlier runs from
16:59 on read the same in every cell that they held, but a11 (below). The digests are of that run: each run makes a
registration under a salt of its own. The tip's column is of five runs at a0b06f5f8 (first finding).

| case | planted | tip a0b06f5f8 | prototype |
| --- | --- | --- | --- |
| a0 | nothing (control) | exit 0, gate object | exit 0, gate object, which names the registration (07f8504cda64...); manifest, scores and report name labels 3bbf58d572c7... and thresholds 809baf37ad5e... |
| a1 | no thresholds file | exit 0, gate object | exit 1 in 9 ms: "eval:compare: a run of record needs `--thresholds`, which its registration fixed ahead of it. Nothing was started." |
| a2 | thresholds rewritten ahead of the scoring step | exit 0, gate object, `met` | exit 1, "the run has no gate object"; the report's step: `{"no_gate":[{"not_scored_under":"thresholds"}],...}`; the scores name 5fe7c12616ea... |
| a2b | thresholds rewritten while the isolation target runs | exit 0, gate object, `met` | exit 1, "the thresholds changed while the run was made", "the run has no gate object" |
| a3 | the finished control scored and reported again under rewritten thresholds | 0 and 0, a second gate object of the same bytes | 0 and 0, `{"no_gate":[{"not_scored_under":"thresholds"}],...}`, no `gate.json` |
| a4 | labels rewritten ahead of the scoring step | exit 0, gate object, `met` | exit 1, "the run has no gate object"; `{"no_gate":[{"not_scored_under":"labels"}],...}` |
| a5 | a second `held_out` run on another workflow | exit 0, gate object | exit 1 in 11 ms: "... needs the held-out workflow of its registration; /tmp/.../workflow-2.json does not open it. Nothing was started." |
| a6 | the held-out pair under `--kind development` | exit 0, gate object | exit 1 in 11 ms: "... needs a harness that its registration does not hold out; /tmp/.../checkout/outside.json is the held-out one, which runs under `--kind held_out` alone. Nothing was started." |
| a7 | a later run under rewritten thresholds | exit 0, gate object, `met` | exit 1 in 10 ms: "... needs the thresholds of its registration; /tmp/.../thresholds.json does not open it. Nothing was started." |
| a8 | `started_at` rewritten to "before the thresholds" | exit 0, gate object | exit 0, gate object of the control's bytes: the order no longer rests on that text (v1 below) |
| a9 | the tracked registration edited, not committed | no registration | exit 1 in 5 ms: "... needs a clean checkout; `git status` shows changes. Nothing was started." |
| a11 | a registration of rewritten thresholds in the working tree alone, under `git update-index --assume-unchanged`, so that `git status` prints nothing | no registration | exit 1 in 10 ms: "... needs the registration as its checkout's commit holds it; /tmp/.../registration.json is another. Nothing was started." At 73a0ac9d23, before the change that reads the file against `HEAD`, the same case ended 0 with a gate object that named a registration no commit held. |
| a10 | a second registration of rewritten thresholds, committed behind the first, and a run under its opening | no registration | exit 0, gate object, `met`: the command takes it, and the object names another registration (dd7852d451aa...) than the control's; `git rev-list --count HEAD -- packages/e2e-tests/registration.json` prints 2 where the control's checkout printed 1 |

Eight planted changes that the tip takes for a run of record (a1 to a7 with a2b) are refused or left without a gate
object; a8 is taken by both and no longer matters; a9 and a11 are refused; a10 is the one the prototype does not
refuse, and it shows in the gate object and in the history.

**The order, read with git, sha256sum and jq alone (v1).** Behind the control the measurement runs a shell script
that uses nothing of this repository, over the run's directory, the test's checkout and, as after a reveal, the
opening. In the run of 18:36 UTC it printed, word for word:

```
registration_is_an_ancestor_of_the_run exit=0
commits_on_the_registration=1
registration_at_the_commit=07f8504cda64278d5763e159689590dd259e0276a874b05335db2d8e0713391f
registration_in_the_manifest=07f8504cda64278d5763e159689590dd259e0276a874b05335db2d8e0713391f
thresholds_file=809baf37ad5eea6c50d0d6009947ea092d6a2f6b5de9bc01d18799093670babd
thresholds_in_the_manifest=809baf37ad5eea6c50d0d6009947ea092d6a2f6b5de9bc01d18799093670babd
thresholds_of_the_scores=809baf37ad5eea6c50d0d6009947ea092d6a2f6b5de9bc01d18799093670babd
registration_in_the_gate_object=07f8504cda64278d5763e159689590dd259e0276a874b05335db2d8e0713391f
commitment_recomputed=df2fe00ffea9faa8b3c1bdf7a0b7789475257a037956070fd4a5e479679c73f4
commitment_at_the_commit=df2fe00ffea9faa8b3c1bdf7a0b7789475257a037956070fd4a5e479679c73f4
```

So a reader who is shown the opening and the thresholds after the campaign can hold three things against the
repository's history with tools of their own: the registration stood in the run's commit and was never changed; the
thresholds that the scores were read under are the ones the run was started with; and those open the commitment
that the tree held before the run. Ahead of the reveal the first two already hold, with no value shown. The lines
of this run and its small files stand under `outside/h456-fields/records/prototype/` of the branch and in
`~/research/outside/prototype/` (`table.jsonl`, `runs/`, and the earlier runs as `table-run-2.jsonl` to
`table-run-10.jsonl`).

**What a run pays.** Each figure with its spread; the rounds stand under `outside/h456-fields/records/timing/`.

1. *The registration's check.* In the command, by marks around the call: 2 to 4 ms in the seven runs of one
   process. Alone, in the form that the prototype first had, 200 times in each of three rounds: median 5.43, 5.37
   and 5.39 ms. A refused start ends after 5 to 12 ms.
2. *A whole run of the invented harness, the same runs on both sides*: the control 13 times in one process, one run
   behind the other, the first left out; two rounds at the tip interleaved with two at f7e8482caf on an idle host
   (18:53 to 18:56 UTC), each build's `eval_runner` given by path. The tip's rounds had medians of 3,387 and 3,355
   ms, the prototype's 3,352 and 3,356 ms (12 runs each). Both builds run in two modes, a fast one (the tip 3,346 to
   3,398 ms, the prototype 3,320 to 3,358) and one about 350 ms slower (5 of 24 runs at the tip, 6 of 24 on the
   prototype, 3,690 to 3,719 ms). No difference is shown.
3. *Where the slow mode comes from.* The command reads each binary whole to hash it, about 897 MB at the start and
   again at the end. The 804 MB runner alone, eight times in one process: 518 to 824 ms read whole, 512 to 516 ms
   read in blocks of 1 MiB, the same digest (`outside/h456-fields/hash-in-blocks.ts`). In the measurement of the
   planted changes the two sides do not make the same runs (the prototype's whole runs stand between refused
   starts), and there the prototype had the slow mode in 7 of 24 runs against 3 of 36, with fast modes of 3,367
   against 3,353 ms (four interleaved rounds, 18:42 to 18:46 UTC); the rounds under 2 take that for the order of
   the cases.
4. *What I changed for it.* With the four files named behind the binaries, the prototype's first form, a whole run
   took a median 57 ms longer than the tip's (3,411 against 3,354 ms, three interleaved rounds, 18:14 to 18:17
   UTC), in the hashing step at the start (551 to 556 ms at the tip, 610 to 612 on the prototype, by marks). Named
   ahead of them (f7e8482caf), the fast mode stands as under 2.

**Checks run on the prototype**, at f7e8482caf or at a commit that differs from it in the measurement and its
records alone: `cargo fmt --all --check`; `cargo clippy -p eval-core -p daemon --all-targets --all-features --locked
-- -D warnings`; `cargo test -p eval-core --locked`; `cargo test -p daemon --example eval_runner --features
eval-runner --locked compare` (3 passed); in `packages/e2e-tests` `tsc`, `biome check` on the changed files, and the
suites `bun test scripts src` (1,296 pass, 18 skipped, 0 fail, 86 files) and, at the root, `bun test ./scripts` (307
pass, 0 fail); `scripts/forbid-comment-markers.sh`. The request `OUTSIDE-explore-result-table` lists each.
With the rule for `development` switched off, the new test of the refusals fails; with the end's look blind to the
four files, its two new rows fail. GitHub ran no check on the branch (`gh run list --branch` is empty).

**What the prototype leaves open, and what I decided.**

1. *An amended registration (a10)* is taken. It shows in the history (two commits on the path) and in the gate
   objects, which then name two registrations. One line would refuse it (`git rev-list --count HEAD -- <path>` other
   than 1), at the price that a registration can never be corrected, also ahead of the first run. I left it shown
   and not refused: that is a ruling on what "fixed" allows.
2. *A trial of the held-out workflow* is not seen: without `--kind` nothing is checked, and without the salt nobody
   can tell that a workflow is the held-out one. The registration binds runs of record alone.
3. *One salt.* Whoever runs a `development` run of record holds it and can test which tracked harness file is held
   out. Two salts would keep that from them and would take the check "not the held-out one" from their runs.
4. *A manifest that names no registration* (a run of the tip's command) still gets a gate object from the
   prototype's `compare-report`, without the member. A refusal there turns the stored `run-invented-report`.
5. *"One held-out harness and workflow"* I read as: neither is lived under `development`, and a `held_out` run takes
   harness files of one content alone.
6. *Names.* The four files stand under `binaries`, whose name does not fit them; a member of its own is a change of
   T1b's reader. Two open tickets touch the same places: #2625 (`gate_object` and the command) and #2642 (the
   command starts the scorer ahead of the first arm for the form of labels and thresholds, and holds no digest).
7. *The tree's tests.* The strict rule turned nine tests of `scripts/eval-compare.test.ts` and the two runs of
   record of `tests/compare-record.test.ts`; the invented checkout now tracks a registration
   (`inventedArguments(root, isHeldOut)`). `docs/properties/` is not touched.

**Limits.** One host; the invented harness with two means and one task; a scripted model; planted isolation records;
the stand-ins of `withoutNamespaces` in the place of the sandbox; no real harness and no daemon behind an arm. The
cases are yes or no. The hiding rests on the salt staying beside the labels, and the binding on SHA-256. A person
who can write the run's directory and rewrite the repository's history can still forge all of it: the registration
makes the honest order checkable and the tempting change (new thresholds, a second scoring) visible, as a trial
register does.
