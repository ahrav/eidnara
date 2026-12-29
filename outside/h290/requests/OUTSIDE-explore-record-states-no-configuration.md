OUTSIDE explore: a record of the comparison states no configuration: runs at the defaults, at half the threshold, with folding off and with the guidance off leave one and the same `fixed` member

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h290 (explore, system), build of the default branch's tip `64398ec5b` on x86_64 (`uname -m`), the release `direct_host_fixture` and `eval_runner`, OpenCode 1.19.6, Pi 1.10.0. Branch `eid-outside/eid-1/outside-h290-system`.

**What I saw.** The source's statement O6.5 wants a feature on by default only where it earned a measured benefit, so a measurement has to say which defaults it was made at. The comparison's files do not. Its manifest and each record state the build's digest, the harness, the means, and five fixed inputs (`budget`, `evidence`, `model`, `permissions`, `time`), and nothing of the Eidnara configuration that the arm ran under.

**The run.** Four runs of my day through `packages/e2e-tests/src/ab-eval/compare.ts`, each with another user file (the defaults; `execute_threshold_percentage` 32.5; `compaction.enabled` false; `system_prompt_injection.enabled` false):

    for r in o01 o15 o14 o20; do jq -c '.fixed' <runs>/$r/records/manifest.json | sha256sum | cut -c1-16; done
    cec1b3e8bc5d4d90
    cec1b3e8bc5d4d90
    cec1b3e8bc5d4d90
    cec1b3e8bc5d4d90

    jq -c '.fixed | keys' <runs>/o01/records/manifest.json
    ["budget","evidence","model","permissions","time"]

The four runs differ by up to 2,024,102 bytes of the agent's requests and by 7 summarizer calls (my other requests give the figures), and `eval_runner compare-score` takes their records as of one fixed input.

**The second half: which file the arm runs.** The Eidnara arm does not run the file of a person who changed nothing. `eidnaraUserConfig` in `packages/e2e-tests/src/ab-eval/arms.ts` spells eight defaults by value (`enabled: true`, `execute_threshold_percentage: 65`, `protected_tags: 20`, `history_budget_percentage: 0.15`, `memory.enabled`, `memory.auto_promote: true`, `memory.auto_capture: true`, `memory.auto_search.enabled: true`) and a ninth that has no effect (`memory.git_commit_indexing.enabled: false`), because the helper that starts OpenCode lays the caller's file over a test's own (`packages/e2e-tests/src/opencode-runner/spawn.ts`: `execute_threshold_percentage: 40`, `context_researcher: { disable: true }`, `memory: { auto_capture: false, ...callerMemory }`). A file that names fewer keys runs another product: my first run handed the helper the daemon's place and the summarizer's model alone, and the file that OpenCode's plugin read was

    "execute_threshold_percentage": 40, "history_budget_percentage": 0.15, "context_researcher": { "disable": true }, ..., "memory": { "auto_capture": false }

so the arm folded at 40 and captured nothing. Today the spelled file and a file without these keys give the same day: my control `spelled` against `base` (3 and 8 runs in OpenCode, 2 and 6 in Pi) has the same 4 of 4, 120,775 and 78,430 estimated tokens of the tasks' requests, and 8,063,498 and 5,649,487 bytes of the history's requests in every run. But the eight values are copies: a release that moves a default would be compared at the old value, with green tests and no word in a record.

**Where it stands.** `packages/e2e-tests/src/ab-eval/compare.ts` (`fixedInputs`, the manifest), `arms.ts` (`eidnaraUserConfig`, and `daemonConfig` in `Arm.start`), `opencode-runner/spawn.ts`, `docs/evaluator.md` (the manifest's and the record's form).

**What I would change.** (1) Give the manifest a sixth fixed input, the configuration: the user file and the daemon's file of the arm as written (or their digests with the keys that part from the schema's defaults), so that a report can say "at the defaults of release X" and `cell_agreement` refuses two records of one cell that ran under two files. (2) Have the arm write what `eidnara setup` writes, the summarizer's model, and nothing else, and have the helper under it lay no test's file below; my branch's hook (`H290_USER_CONFIG` in `arms.ts`) shows that three keys of the helper then have to be taken back by hand. (3) Until then a figure of the comparison is a figure of "the arm's file", and my table says so beside each of mine.
