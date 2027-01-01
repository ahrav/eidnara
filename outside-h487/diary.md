# Seat h487 (outside, use, usability; O6.2): diary

Host x86_64 (uname -m), 96 cores, 369 GB. Checkout /data/tsw/checkout at origin/main 103c6626f2 (detached).
Bun 1.3.14, Node v24.24.0 (/opt/node/line-24/bin first on PATH), opencode 1.19.6, cargo 1.98.1, cargo-nextest 0.9.143.
No passwordless sudo ("The no new privileges flag is set"), so every arm ran without the sandbox.
Start 23:26 UTC 31 December; bet written 23:29:56 UTC.

## Walk A: the README's own sentence (eval:ab)

A1 23:31 README "What the measurements say": "To compare a harness alone with the same harness and Eidnara on your
   own machine, run the comparison that packages/e2e-tests/README.md describes under 'Eidnara on/off evaluation'".
A2 `bun install --frozen-lockfile`: "Checked 282 installs across 297 packages (no changes)".
A3 `bun run --cwd packages/e2e-tests eval:ab --help`: exit 0; needs Bedrock credentials (eval-ab-help.txt).
A4 `bun run --cwd packages/e2e-tests eval:ab --plan`: "tier xs, seed 7: 3 sessions / 62 turns an arm, 16 of them probes".
A5 `cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked --release`: 1m 51s.
A6 `bun run --cwd packages/shm-native build:native`: 8.7 s.
A7 The seat's stand-in for Bedrock: prog/run-ab.ts calls the script's own `main` with `given.upstream` set to the
   repository's scripted model, told the world's probes and fact turns. 23:43:20 to 23:44:01 (41 s), exit 0,
   "pi-on: fulfilled, pi-off: fulfilled, oc-on: fulfilled, oc-off: fulfilled".
A8 `bun run eval:ab:report <out>`: exit 0, 5,962 bytes (ab1-report.txt). Headings: Accuracy by fact kind
   (correct/total; s=stale a=abstained w=wrong f=failed), Paired on/off, Delivery diagnosis for eidnara-on misses,
   Latency, Work-turn stalls, Model calls and tokens, Scripted turns, Context the model saw at probe time, Resources.

## Walk B: the comparison of memory means (eval:compare)

B1 packages/e2e-tests/README.md "A comparison of record": harness files, a workflow file, a file of the four fixed
   inputs, a labels file. "No command writes a workflow file or its labels file: splitPair ... buildPair".
B2 Wrote prog/make-files.ts (172 lines) for workflow.json (4,997 bytes), labels.json (1,101), inputs.json (925).
B3 `bun run eval:compare ... --plan`: "cell opencode, fresh: none, keyed, eidnara, eidnara_off / cell opencode,
   aged: ... / fresh: 2 sessions, 18 turns an arm, 8 of them probes / aged: 4 sessions, 22 turns an arm, 8 of them probes".
B4 Trial r0 with a person's guess of permissions.tools (each list empty): 23:36:49 to 23:38:59, exit 1, last line
   "eval:compare: the arm opencode-fresh-none: Error: turn 1:1 offered bash,edit,glob,grep,question,read,skill,task,
   todowrite,webfetch,write and the inputs state" (the line ends there; r0-guess.log).
B5 Trial r1 with the tools of each means: started 23:40:10; eight records by 23:43; then the isolation target.
B6 r1 ended 23:45:37, exit 0: "{"no_gate":["kind_not_stated"],"report":{...}}". report.md 29,207 bytes, scores.json
   12,734 bytes, eight records of 90,654 to 207,238 bytes (r1/report.md, r1/scores.json, r1/run.log).
B7 The page: all eight scores of O6.2 for each of the 8 arms; `lost` and `replaced_entered` as counts by stage.
   `grep -c 'task-0' report/report.md scores.json`: 0 and 0.
B8 `eval_runner --help`: of the comparison `compare-score` and `compare-report` alone.
B9 By hand for `opencode-fresh-eidnara`: jq over the record (task, answer), jq over the labels, by eye 003, 004, 005;
   one jq a miss over the five stage texts. 5 commands for 3 misses.
B10 prog/misses.sh (31 lines): 34 misses with task, answer, entry, stage; its counts by arm and stage equal the
    report's `lost` row in all 12 cells that are not zero (r1/misses.tsv).
B11 Behind a capture miss: the workflow file gives the turn (0:4 for 77431); work.json gives that turn's product
    calls (1 call, 131 tokens out, against 213 to 235 where a statement was quoted); the arm's directory holds the
    value in OpenCode's own opencode.db alone (grep -rl 77431).
B12 Behind a retrieval miss of `keyed`: results/<arm>/keyed-calls.jsonl holds the query and the turns returned.
B13 Starts 2 to 4 of the refusals (guess-loop.log): keyed 27 s, eidnara 48 s, eidnara_off 69 s.
B14 `buildPair` and `splitPair` as the e2e README names them: prog/pair-files.ts, 15 lines, worked at the first try:
    workflow.json 881,160 bytes, labels.json 2,093 bytes, 16 tasks; `--plan` with opencode.json and pi.json: 4 cells,
    "fresh: 3 sessions, 62 turns an arm, 16 of them probes / aged: 6 sessions, 80 turns an arm, 16 of them probes".
B15 r2 (the aged project hears 260 further statements between settling and asking): started 23:51:18.

## Walk A, the way back

A9 The eval:ab report names each miss of an arm with Eidnara by its fact id, 12 lines, each
   "initialContext=false afterTools=false". world.json in the run's directory gives the fact's session and turn and
   its value; results/<arm>/turns.jsonl gives the probe's row with `expected`, `answer` and `grade`.

## Walk B, run r2 and the prototype

B16 r2 ended 00:08:30, exit 0 (17 min 12 s; the aged arm with Eidnara lived 274 turns of history in about 13 min).
    Aged, eidnara: "stored memories ... aged project count 269"; correctness 2/8; lost "capture 2, ... selection 4";
    index_upkeep "processor_ms 138500, ... store (file 10694656, shm 65536, wal 8610864)".
B17 By hand, task-001 of that arm: capture text 38,643 bytes in 269 lines holds 41877; retrieval text 42,106 bytes
    holds it (line 276, behind the block, among the memories that `block_left_out` named); selection text 14,336
    bytes, the block with 75 memories (subsystems 186 to 260) and
    "<ALSO_IN_MEMORY note="Entries this memory holds that the block leaves out for room. `eidnara_search` returns
    them.">further statements of the user</ALSO_IN_MEMORY>", lacks it. So: lost at selection, as the page counts.
B18 prog/misses.sh on r2: 37 misses; counts by arm and stage equal the report's `lost` rows (r2/misses.tsv).
B19 docs/evaluator.md's thresholds table, written by hand for r1: `compare-score --thresholds` exit 0,
    {"quality":{"eidnara_answers":"met","eidnara_stale":"not_met"},"cost":{"eidnara_tokens_beside_none":"met"}}.
B20 Prototype (branch outside-h487-usability, first commit): `QualityScores.misses`, each miss as task, `lost` and
    `replaced_entered`; the report prints a row `misses`. `cargo build -p daemon --example eval_runner --features
    eval-runner --locked` 19 s. Scored r1 and r2 anew: the lists equal misses.sh's, 34 of 34 and 37 of 37 lines
    (cmp). r1's page differs from the tip's in 3 places: one sentence of "How to read" and one row a cell.
B21 Checks of the prototype: `cargo test -p eval-core --locked` all groups ok (2 tests changed: one expected object
    gains `misses`, one row count 14 to 15; 1 test extended by three rows worked by hand); `cargo test -p daemon
    --example eval_runner --features eval-runner --locked compare` 3 passed; `cargo fmt --all -- --check` clean;
    `cargo clippy --locked -p eval-core --all-targets --all-features -- -D warnings` clean;
    scripts/forbid-comment-markers.sh and scripts/forbid-tool-literals.sh exit 0.

## The second harness, and the generator's own pair

B22 Pi by refusals (prog/refusal-loop.sh, 00:21 to 00:25): four refusals after 27, 10, 20 and 33 s, at none, keyed,
    eidnara and eidnara_off, then exit 0 after 108 s (pi/five-starts.log). The page: 34 misses counted as the hand
    list counts them; 0 task ids.
B23 r4: the pair of `buildPair(7, "xs", 16, {sessions: 1, turns: 6, replaced: 1, others: 2})` with OpenCode, the
    scripted model told each probe and each fact turn's typed text (prog/pair-truth.ts). 00:25:29 to 00:32:30,
    exit 0. 16 tasks an arm; correctness none 5/16, keyed 9/16, eidnara 10/16, eidnara_off 5/16 at both ages.
    `lost`, eidnara: "capture 3, ... model_input 3"; keyed: "model_input 3, retrieval 1, selection 3". By hand: the
    three at capture are the tool_detail tasks (the value stands in a test's output alone), the three at the model's
    input are the repo_fact tasks (the value stands in a file that nobody read), the keyed three at selection are
    tool_detail tasks whose search answered the turn with a snippet cut ahead of the value. 70 misses; the hand list
    equals the page's counts; 0 task ids.
B24 The prototype over r4 and the Pi run: lists equal the hand lists, 70 of 70 and 34 of 34 (cmp).
B25 In r2, aged, eidnara: work.json sums 498 product calls with 3,231,999 tokens in and 121,024 out behind the 274
    turns of history; the page's index upkeep reads `product_calls 8` and `upkeep_tokens tokens_in 93984`, for the
    tasks alone, and says so in one line ("the product's calls behind the turns of history stand in no figure").

## A model that searches, and the whole command on the branch's head

B26 r5 (prog/run-compare-search.ts: the scripted model asks `eidnara_search` for the task's subject before it
    answers; `--means eidnara`; the aged project hears 120 further statements, 129 stored): 00:38:39 to 00:45:24,
    exit 0, on the branch's head 646e1580cf (manifest: checkout commit 646e1580cf..., clean true). Fresh and aged:
    correctness 5/8; `lost` "capture 2, final_action 1, ..."; each task one call of `eidnara_search`. Tasks 001, 002
    and 006, which the block of the aged project leaves out for room, are answered rightly from the search's result.
    The page, made by the whole command with the prototype in it, holds
    "| misses | (task-003 at capture), (task-004 at capture; a replaced value entered at capture), (task-005 at
    final_action) |" in both cells, equal to the hand list (6 of 6 lines).
B27 r6 (prog/run-compare-late.ts: the answer to task-007 is held 120 s, `task_deadline_ms` 5000, `--means none`):
    00:48:08 to 00:49:25, exit 1. The command's last lines: "opencode-fresh-none: 1 of 8 probes got no answer;
    task-007: stopped at the deadline" and the same for the aged arm. The page (by the tip's scoring and report
    steps over the run's directory): "tasks: 7 answered, 1 not answered", "1 of 8 tasks was stopped at
    `hard_deadline_ms`", `lost` "capture 6, final_action 0, indeterminate 1, ...", latency "p95 at least 5000 ms (8
    tasks, 1 stopped)"; 0 task ids. The row of task-007: answer null, censored hard_deadline_ms, model input 10,823
    bytes that hold the value, final_action unseen ("stopped at the deadline"). By hand: indeterminate. 14 misses.
B28 Over the six runs: 195 misses (34, 37, 34, 70, 6, 14); each count of a page equals the hand list; the tip's
    pages and scores name 0 of 195 tasks; the prototype's name 195 of 195 at the hand list's stage. All six cells of
    `lost` were met; a loss at retrieval under `eidnara` was not.
B29 The six hand lists by stage: capture 138, model_input 24, final_action 13, selection 10, retrieval 8,
    indeterminate 2; 195 in all. `grep -c 'task-0'` over the tip's page and scores of each run: 0 twelve times.
B30 Requests filed: bet, report-names-no-task, readme-leads-to-the-older-comparison, tools-of-a-means-by-refusal,
    behind-a-capture-miss, result-table-1, result-table-2, result. Each answer so far: "received".
B31 Every cell once more, by program: the `lost` counts of each run's scores (the tip's) against the hand list's
    counts by arm and stage: equal in r1 (12 cells that are not zero, 34 misses, 8 arms), r2 (12, 37, 8), the Pi run
    (12, 34, 8), r4 (18, 70, 8), r5 (4, 6, 2) and r6 (4, 14, 2): 62 cells, 195 misses, 36 arms.
