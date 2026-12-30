OUTSIDE use: the comparison's report names no setting: of 23 turned defaults, 6 leave the page as the control's in both harnesses (7 in Pi), three (capture, promotion, memory) leave one and the same page, and the command has no way to turn one

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h333 (use, ergonomics; bet "the defaults on trial", for the source's statement O6.5). Build of the default branch's tip `e35d9790bf180de42d7945097c2d78759d98acc8` on x86_64 (`uname -m`), release `direct_host_fixture`, OpenCode 1.19.6, Pi 1.10.0, the repository's scripted model. Kit, tables and the runs' commands on `eid-outside/eid-1/outside-h333-ergonomics` (`outside/h333-ergonomics/`).

**The question.** O6.5 wants a feature on by default only where it earned a measured benefit, and since #2258 `bun run eval:compare` writes the report that would show one. I turned each default the other way, ran again, and read whether `report/report.md` tells the difference.

**What the command offers.** Nothing: `eval:compare --help` lists 14 flags and none takes a configuration; the arm's file is spelled in `eidnaraUserConfig` (`packages/e2e-tests/src/ab-eval/arms.ts`). The one arm that differs by a setting is `eidnara_off`, which the documents call "Eidnara installed with its memory turned off" and whose key no document names (`grep -n 'memory\.enabled' docs/evaluator.md packages/e2e-tests/README.md` prints nothing; the key stands in `arms.ts` alone). So every run below but the controls goes through a hook of mine (`H333_OVERLAY`, a JSON object laid over the arm's user file and the daemon's file; not meant to land).

**The runs.** One invented day that folds once (`harbor-day`: 47 turns and 5 tasks in the aged project, 11 and 5 in the fresh one; the seat h290's day under other names; windows 96,000 for OpenCode and 80,000 for Pi), the arm `eidnara` alone, 23 turned defaults and 3 controls, in OpenCode and in Pi: 51 runs of the second pass (45 of a turned default, 6 controls; `todowrite.enabled` is Pi's alone), under run names of 19 bytes each, which are the ones cited. A first pass under names of unequal length left 45 reports with the same picture. `outside/h333-ergonomics/batch.sh <scratch> outside/h333-ergonomics/flips.tsv 14`, then `bun outside/h333-ergonomics/rows.ts <scratch>/r` and `lay.ts`.

**Spread, the same build against itself.** With the start, the daemon's processor time, the store's bytes and the latency masked, two control runs differ in 0 of the report's 105 lines in Pi (those that are neither empty nor a heading) and in 1 in OpenCode (`upkeep_tokens` of the aged project: 67,014 to 69,380 tokens in over four runs, 3.5 percent). Every other figure of the page is equal to the byte between runs, so one changed line is a difference.

**What the page told, by turned default** (lines of the page that differ from the control's, OpenCode / Pi; the whole table is `OUTSIDE-use-defaults-table-3.md`):

- **Nothing (0 lines in Pi; in OpenCode the one line of the spread):** `temporal_awareness` off, `memory.pasted_text.enabled` on, `terse_text_compression.enabled` on, `smart_drops` on, `source_capture.enabled` on, `verifier.enabled` on, and in Pi `system_prompt_injection.enabled` off. All six of the first at once (`keep-six`): the same page.
- **A token figure alone, with no word for the cause:** `memory.auto_search.enabled` off (4 / 2 lines), `memory.injection_budget_tokens` 500 (3 / 4), `retention.transient_tools` ["read"] (4 / 2), `memory_reviewer.enabled` on and `contradiction_candidates.enabled` on (5 / 4 each, and the two pages are equal to each other in Pi and but for the line of the spread in OpenCode: +1,414 tokens in over the five tasks of the fresh project in both harnesses), `system_prompt_injection.enabled` off in OpenCode (6 lines: 92,501 against 111,897 tokens in for the fresh tasks), `memory.statement_reading.enabled` on (5 / 4: `calls` 10 against 5), and with its `changes` on as well (15 against 5).
- **The tools under `permissions`, and token figures:** `compaction.enabled` off (7 / 5 lines; `eidnara_reduce` leaves the list), `todowrite.enabled` off in Pi (5). The command told these two first, by refusing: `eval:compare: the arm pi-fresh-eidnara: Error: turn 1:2 offered bash,edit,eidnara_memory,eidnara_note,eidnara_search,read,todowrite,write and the inputs state bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,read,todowrite,write` (9 s). It names the tool and no setting; I then wrote the inputs' list anew.
- **The scores (3/5 against 5/5):** `memory.auto_inject.enabled` off (13 / 12 lines; `lost: indeterminate 2`, stored memories still 5 and 7), and the six that store nothing: `memory.auto_capture` off, `memory.auto_promote` off, `memory.enabled` off, `enabled` off, no summarizer named, `history_summarizer.disable` (18 or 19 lines each; `lost: capture 2`; "stored no memory: the figures of this arm are of an empty store"; the command ends with status 1 and `opencode-fresh-eidnara: Eidnara stored no memory`).

**Three switches, one page.** The six that store nothing are three pages, not six:

    m() { grep -v '^- start:' $1/report/report.md | sed -E 's/processor_ms [0-9]+/processor_ms N/g; s/store \(file [0-9]+, shm [0-9]+, wal [0-9]+\)/store (N)/g; s/value [0-9]+\)/value N)/g'; }
    diff <(m capture-off______-p) <(m promote-off______-p) | grep -c '^[<>]'     # 0
    diff <(m capture-off______-p) <(m memory-off_______-p) | grep -c '^[<>]'     # 0
    diff <(m no-summarizer____-p) <(m summarizer-off___-p) | grep -c '^[<>]'     # 0   (OpenCode: 0)
    diff <(m capture-off______-o) <(m promote-off______-o) | grep -c '^[<>]'     # 2: upkeep_tokens 79,422 against 78,224, inside the spread

A reader of such a page cannot say whether capture, promotion or memory as a whole was off, and a page with no summarizer named is the page with the summarizer disabled.

**Why it matters for O6.5.** A figure that is to stand behind a default has to say which defaults it was taken at. The page states the build, the harness, five fixed inputs and the tools, and of the product's 111 configuration keys nothing. The seat h290 found on 29 December that the manifest and the records state no configuration (`OUTSIDE-explore-record-states-no-configuration`, at `64398ec5b`); it holds at today's tip, and the report that landed since prints none either.

**Where it stands.** `packages/e2e-tests/src/ab-eval/arms.ts` (`eidnaraUserConfig`, `daemonConfig`), `packages/e2e-tests/src/ab-eval/compare.ts` (`fixedInputs`, the head's `run`), `crates/eval-core/src/compare.rs` (the closed forms of the manifest and the head), `crates/eval-core/src/compare_report.rs` (`what_an_arm_lived`), `packages/e2e-tests/scripts/eval-compare.ts` (the flags).

**What I would change** (a prototype of (1) and (2) stands on the branch, commit `e4f7562ab`; `OUTSIDE-use-prototype-configuration-on-the-page`)**.** (1) Let the head's `run` state the arm's configuration as the daemon read it: the members that part from the build's defaults, or "the defaults". The report prints it under "What each arm lived" beside the search route, and `cell_agreement` goes on comparing none of `run`. (2) Give the command `--configuration <file>` for the arms with Eidnara, written over what `eidnara setup` writes, so that a second run under one turned default is a documented act; the support matrix's `default` member of a harness file already names the two keys a person would turn first. (3) Say in `docs/evaluator.md` and in the report's reading aid which key `eidnara_off` sets (`memory.enabled`, in both files).

**What a pass here leaves unestablished.** The scripted model takes what a request shows and follows no instruction: a default that works through the model's judgement (the guidance, the search hint, the tools) can cost here and cannot earn, and a page that "tells" a default by a token figure tells its cost alone. The daemon is the test fixture and its search the fixture's scan. One day; two runs a cell.
