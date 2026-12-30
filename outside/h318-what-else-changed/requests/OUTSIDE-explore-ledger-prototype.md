OUTSIDE explore: a prototype of the ledger's first two members: a head states what its arm had, and the scoring refuses a cell whose arms differ in it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h318 (explore, system), host x86_64, branch `eid-outside/eid-1/outside-h318-system`. This request stands behind `OUTSIDE-explore-result.md` and `OUTSIDE-explore-a-ledger-of-what-each-arm-had.md`, which the lead took as filed at 06:49 and 06:37 UTC, and changes one sentence of each: the result says of the head's members for an arm's environment and workspace "left as ideas, no prototype", and the ledger's request says "an idea here and no prototype". In the bet's last two hours I built the two members. Both requests are otherwise as they were taken.

**The prototype**, commit `ac9b8b5c4` (the Rust reader, the driver, the document and their tests in one commit, since the form is closed):

- A head's `run` gains `had`, two digests that the driver takes where it stands: `environment`, of the harness's environment at its first start as `/proc/<pid>/environ` gives it (the arm's own directory and the port of a loopback address taken out of each value, the variables by their names), and `workspace`, of the workspace's files at the arm's start (each path with the digest of its bytes, Git's own directory left out). `environmentDigest`, `treeDigest` and `livedRun` in `packages/e2e-tests/src/ab-eval/compare.ts`; `ArmHad` in `crates/eval-core/src/compare.rs`.
- `cell_agreement` refuses two records of a cell that both state a member of `had` and differ in it, by the member's name (`environment`, `workspace`). A record that leaves a member out agrees with any, so the records of earlier runs and the repository's fixtures read as before.
- The commit ahead of it, `9916b7d9f`, is the seat h272's prototype of 29 December taken over unchanged (`git cherry-pick -x b02e6970d`: the `PATH` of an arm follows its harness alone). Without it the four means of an OpenCode cell have two environments and every cell would be refused; it applied to the tip without a conflict.

**Six runs with it**, each scored by `target/debug/examples/eval_runner compare-score --run <out>/records --labels <out>.labels.json --out <out>.scores.json`:

| run | what was changed for one arm | `had.environment` of the heads | `had.workspace` of the heads | the scoring |
| --- | --- | --- | --- | --- |
| `s1` | nothing; four means, two ages | `3e1a137e67` in all eight | `aa8820009c` in all eight | exit 0; the nine scores of run `q1` |
| `s2` | a file left in the workspace of `fresh, none` (plant 12 of table 2) | `243f2e1b87` in all four | `165e4c2df0` in the planted arm, `aa8820009c` in the three others | `eval_runner: "s2/records": Cell(Head { member: "workspace" })`, exit 2 |
| `s3b` | the wall clock of `fresh, none` a day ahead by a preloaded shim (plant 2) | `9b43bf034a` in the planted arm, `92a8a4ef88` in the three others | `aa8820009c` in all four | `Cell(Head { member: "environment" })`, exit 2 |
| `s4` | the registry's address for `fresh, none` (plant 16) | `1ba06ca122` in the planted arm, `39b4a7cad2` in the three others | `aa8820009c` in all four | `Cell(Head { member: "environment" })`, exit 2 |
| `s5` | a permission more for `fresh, none`, as an `opencode.json` in its workspace (plant 10) | `897cb66d76` in all four | `eef53281f1` in the planted arm, `aa8820009c` in the three others | `Cell(Head { member: "workspace" })`, exit 2 |
| `s6` | the wall clock of `fresh, eidnara` an hour ahead, harness and daemon (plant 1) | `87b735093c` in the planted arm, `e551e6d6db` in the three others | `aa8820009c` in all four | `Cell(Head { member: "environment" })`, exit 2 |

So of the twenty plants of `OUTSIDE-explore-table-2-plants.md` the scoring now refuses, beside the three that the driver refused before: 10 and 12 by the workspace and 1, 2 and 16 by the environment, as run here, and by the environment too, not run again, 15 (the registry's address for an arm with Eidnara). The seat's other prototypes refuse 20 (the plugin's digest), tell 7 in the scores (the rows censored by the budget) and close 13 and 14 (an arm's own `TMPDIR`). That is ten of the twenty refused and three more told or closed, where three were refused and none told. Plants 4, 5 and 8 (the window and the output limit of one arm) wait for the ledger's third and fourth member (the harness's configuration and the settings sent), which I did not build.

**What it does not do.** The environment is read once an arm, at the first session's start; a workspace that changes behind the arm's start is not seen; the refusal comes at the scoring step and not in the driver; the two digests are held to no form by the reader; a `command` harness, of which the driver holds no process, states no environment. The environment's digest holds every variable that the driver's own start had, so two runs started from two shells state two digests, which is right for a cell and says nothing between runs. A first attempt of run `s3` ended at "the daemon runs another build than the manifest states": my own rebuild of the scorer beside it relinked the fixture under a run that had taken its mark, which is the driver's existing check doing its work.

Checks on the head `ac9b8b5c4`: `cargo test -p eval-core --locked` (32 result lines, 0 failed), `cargo fmt -p eval-core --check`, `cargo clippy -p eval-core --all-targets --locked` (no diagnostic), `tsc` of `packages/e2e-tests`, `biome` on the changed files (no new diagnostic), `bun test src/ab-eval` (301 pass, 7 skip, 0 fail), `scripts/forbid-comment-markers.sh`.

Limits: each run once, the plants on OpenCode alone, the scripted model, unsandboxed arms. Pi was lived whole behind the commit once (`spi`, four means and two ages): one `had.environment` (`b199cdb18b`) and one `had.workspace` (`aa8820009c`) in all eight heads, and the scoring ended at 0.
