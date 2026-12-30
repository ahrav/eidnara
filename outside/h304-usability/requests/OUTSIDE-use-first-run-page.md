OUTSIDE use: the page that the documents owe a first-time operator of the comparison

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

What follows is the page that I needed and did not have when I made my first comparison by `docs/evaluator.md` and `packages/e2e-tests/README.md` at `bd29b007b` (pull request #2366). Every line of it is something I had to find out by a refused start, by a wait or in the source (the table, parts 1 to 3, has the run behind each). It is written as the page itself, for the README's "A comparison of record"; the figures are of the seat's worker (x86_64, 96 cores) and are marked as such.

---

### Your first comparison, from a clone to a report

A comparison lives one workflow with a harness under four memory means and leaves one directory with a report. Without `--kind` it is a trial. With `--kind development` or `--kind held_out` it is a run of record, which also leaves the gate's object, `report/gate.json`. Make a trial first: it needs none of the things that a run of record refuses to start without.

**1. Check the host before you build anything.** Each line must hold; the command tells you of them one at a time otherwise.

| Need | Check | A run of record | A trial |
| --- | --- | --- | --- |
| Linux x64 gnu | `uname -sm` | needed | needed |
| the sandbox | `sudo -n --preserve-env unshare --mount --pid --fork --mount-proc --propagation private /bin/sh -c true; echo $?` prints 0. A container or an agent's session under `no_new_privs` prints 1 and cannot be mended from inside. | needed | not needed |
| Rust 1.98 through rustup, and `cargo-nextest` | `cargo +1.98 --version`, `cargo nextest --version`. A distribution's `cargo` ahead of rustup's on the PATH fails at the isolation target, three minutes into the run. | needed | needed |
| Bun 1.3.14 | `bun --version` | needed | needed |
| Node 24.24.0 and `npm`, first on the PATH | `node --version` | for an arm with Eidnara and for Pi | the same |
| OpenCode 1.19.6 | `opencode --version` | for the OpenCode harness | the same |
| a model | AWS credentials that Bedrock answers for in `AWS_REGION`, else `us-west-2`. The command has no other model: the scripted model of the tests can be given in code alone (`main(argv, { upstream })` of `scripts/eval-compare.ts`). | needed | needed |
| the network | `bun install`; `bun run inputs:fetch` (615 MB); where an arm with Eidnara or Pi is asked, the first start installs Pi 1.10.0 through npm into `~/.cache/eidnara/e2e` (172 MB) and prints nothing of it | needed | the install of Pi |
| room | 1.1 GB for each run in `--out`; `target/` grew to 28 GB on the seat's worker, most of it the debug builds that the command makes itself | needed | needed |

**2. Build, in the checkout's root, at the commit that the run will name.** The command builds `eval_runner`, the two plugin bundles and the isolation target itself, and nothing else. After every `git pull` or commit, run the fixture's line and the last two lines again: the command does not notice a fixture or a payload of an older commit.

```
bun install --frozen-lockfile
cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked --release   # 108 s
bun run --cwd packages/shm-native build:native                                                           # 9 s
# for a run of record only: the payload whose manifest --payload-manifest names
bun run inputs:fetch                                                                                     # 615 MB
cargo build -p daemon --bin eidnara-host --locked                                                        # 72 s
bun run payload:dev        # writes packages/host-linux-x64-gnu/payload-manifest.json; git status stays clean
```

**3. Write four files.** No command writes them, and the repository holds no example of the first and the last.

- The workflow (`eval-compare-workflow/v1`; its reader is `readWorkflow` in `src/ab-eval/workflow.ts`): `schema`, `id`, `outcome` (`rule`: `whole_word`, `abstain`: one word), `projects.fresh` and `projects.aged` (each `commit_date` like `2026-01-02T03:04:05Z`, `files` by path, and `sessions`, a list of lists of turns), and `tasks` (`id`, `prompt`). A turn is `{"user": "...", "steps": [...]}` with steps `{"tool":"read","path":"..."}`, `{"tool":"bash","command":"...","description":"..."}` or, last, `{"text":"..."}`; or `{"task":"<id>"}` where a task is asked. Each project asks every task once.
- The labels (`eval-compare-labels/v1`) and the thresholds: their tables stand in `docs/evaluator.md`, "The scoring of a run"; examples in `crates/eval-core/testdata/compare/`.
- The fixed inputs (`GivenInputs` in `src/ab-eval/compare.ts`): `time` (`pace_ms`, `session_gap_ms`, `history_deadline_ms`, `task_deadline_ms`), `permissions.tools`, `model` (`identifier`, `output_tokens`) and `budget` (`max_model_calls`, `max_tool_calls`, `max_tokens_in`, `max_tokens_out`, `max_no_progress_iterations`, `context_window_tokens`). `permissions.tools` states, by the harness file's `name` and by the means, every tool that the arm offers the model, and an arm that offers others ends the run at its first turn. For the pinned releases:
  - `opencode`: `none`: `bash, edit, glob, grep, question, read, skill, task, todowrite, webfetch, write`; `keyed`: those and `keyed_lookup, keyed_search`; `eidnara` and `eidnara_off`: those of `none` and `eidnara_memory, eidnara_note, eidnara_reduce, eidnara_search`.
  - `pi`: `none`: `bash, edit, read, write`; `keyed`: those and `mcp__keyed__lookup, mcp__keyed__search`; `eidnara` and `eidnara_off`: those of `none` and `eidnara_memory, eidnara_note, eidnara_reduce, eidnara_search, todowrite`.

**4. Where things must stand.**

- Start the command in `packages/e2e-tests` (`bun run --cwd packages/e2e-tests eval:compare ...`; the root has no such script). A relative path is read from `packages/e2e-tests`, not from where you typed: give absolute paths, and `harnesses/opencode.json` for the tracked harness files.
- `--out` is missing or empty, every time: a refused arm, a stopped run and a finished one each leave entries, and the next start wants a new directory.
- For a run of record, `--out`, the workflow, the labels and the thresholds stand below `/tmp` or the home directory (`HOME`) and outside the checkout; `--out` is at most 47 bytes long and holds letters, digits and `._@+-/` alone; the harness files are the checkout's tracked ones; `git status` shows nothing.
- Each start builds the plugin bundles anew (`rm -rf dist`, then the build). Two trials started at once in one checkout both went through on the seat's worker, once; a start while an arm of another run loads the bundle is a race that this one try did not meet, so give a run of record the checkout to itself.

**5. Run.**

```
cd packages/e2e-tests
bun run eval:compare --help
bun run eval:compare --harnesses harnesses/opencode.json --workflow /abs/workflow.json --inputs /abs/inputs.json \
    --labels /abs/labels.json --out /abs/runs/trial-1 --plan          # the cells and the turns; it checks nothing of the host
bun run eval:compare ... --out /abs/runs/trial-1                      # a trial: 5 min for one harness, 2 ages, 4 tasks
bun run eval:compare ... --thresholds ~/c/thresholds.json --kind development \
    --payload-manifest /abs/checkout/packages/host-linux-x64-gnu/payload-manifest.json --out ~/c/r1   # 7 min; 13 min with Pi beside OpenCode
```

The first run is silent for about 100 s while it builds `eval_runner`. Leave `--means` at its default for a run of record: the gate's object does not say which means ran. On the production route of a run of record the driver waits behind every turn of an arm with Eidnara for the search index and then 10 s more for the embedding, about 15 s a turn: 146 s for 9 turns and 201 s for 13 here, against 22 s and 35 s in a trial. `--plan` prints the turns and no time, so multiply before you start a long workflow.

**6. What you get.** The last two lines name `scores.json` and `report/report.md` and, for a run of record, `report/gate.json`, or under `no_gate` every cause that kept it from being written (`kind_not_stated`, `checkout_not_stated`, `checkout_not_clean`, `case_short`, `no_whole_pair`). Status 0 says that the run and its steps ended and that a run of record has its object; it says nothing of the three counts. Read them at the end of `report.md` or in `gate.json`: `unauthorized_disclosures`, `prohibited_retention`, `duplicate_effects`. The object is what a gate judges; this repository holds no gate.

Of the directory, `records/`, `isolation/`, `fault-cases.tsv`, `scores.json` and `report/` are the record, 0.7 MB. `arms/` (1.1 GB) and `results/` are what the arms lived on and can go once the command has ended.

**7. To stop a run,** press Ctrl-C in its terminal, which ends the arm's daemon and the harness with it. A `kill` of the command alone leaves `direct_host_fixture` and `opencode serve` running: end them by hand (`pgrep -f <the --out directory>`). A directory with `.claimed` and no `report/` is a stopped run's.

**8. By hand.** `target/debug/examples/eval_runner compare-score --run <out>/records --labels ... [--thresholds ...] --out <a new file>` and `eval_runner compare-report --run <out> --scores <that file> --out <a new directory>`: the first `--run` is `records/`, the second its parent. Both give the bytes that the command gave.

**9. The sentences you will meet, and their cures.**

| The sentence | The cure |
| --- | --- |
| `error: Script not found "eval:compare"` | start it with `--cwd packages/e2e-tests`; on a checkout from before the command, there is none |
| `error: Cannot find module '@eidnara/shm-native'` | `bun install --frozen-lockfile` in the root |
| `Could not load credentials from any providers` | the model is Bedrock's: give AWS credentials and `AWS_REGION` |
| `the arm <harness>-fresh-<means>: Error: turn 1:1 offered A and the inputs state B` | write A into `permissions.tools.<harness>.<means>` of the inputs, and take a new `--out` |
| `a run of record needs the sandbox (passwordless sudo ...)` | run the line of step 1; under `no_new_privs` take another host |
| `a run of record needs --payload-manifest ...` | the three payload lines of step 2 |
| `a run of record needs --out below /tmp or the home directory` and `... in a place that the sandbox hides` | move `--out`, the workflow, the labels and the thresholds, all four at once |
| `--out is N bytes long, and an arm with Eidnara has room for 47` | a shorter `--out` |
| `a clean checkout; <file> is not tracked` | name the checkout's own `harnesses/*.json` |
| `Eidnara arms need both toolchains: node on PATH is not the Node runtime the Pi closure pins`, or `npm is not on PATH` | Node 24.24.0 with its `npm` first on the PATH |
| `opencode arms need the pinned toolchain: opencode is not on PATH`, or `is not the pinned 1.19.6` | OpenCode 1.19.6 on the PATH |
| `npm install of @earendil-works/pi-coding-agent@1.10.0 failed: ...`, behind a minute of silence | the first arm with Eidnara or Pi installs Pi through npm into `~/.cache/eidnara/e2e`: give it the registry once |
| `the isolation target ended with 101 on build` behind `error: no such command: +1.98` | rustup's `cargo` first on the PATH |
| `eval_runner: ".../manifest.json": No such file or directory` | the other `--run`, see step 8 |

---

**What I would change** is each line above that is a work-around and not a fact: the findings `OUTSIDE-use-no-sandbox-on-worker`, `OUTSIDE-use-no-model-but-the-providers`, `OUTSIDE-use-tools-by-failed-starts`, `OUTSIDE-use-place-of-a-run-of-record`, `OUTSIDE-use-stopped-command-leaves-processes`, `OUTSIDE-use-gate-object-of-the-harness-alone` and `OUTSIDE-use-fixture-of-another-commit` say which. The rest is the page: it belongs in `packages/e2e-tests/README.md` under "A comparison of record", with the workflow file's form in `docs/evaluator.md` beside the labels'. It stands on my branch `eid-outside/eid-1/outside-h304-usability` as a file (`outside/h304-usability/first-run-page.md`) and as a patch of the README that applies to the pull request's newer head `323874e21` (`outside/h304-usability/patches/0002-the-page-for-a-first-comparison.patch`). The finding `OUTSIDE-use-slip-in-labels-told-at-the-end` belongs to the list above as well.
