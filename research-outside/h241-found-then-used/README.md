# Outside seat h241 (explore, fields): an answer that was right when it was found

Research of an outside seat of campaign eid-1. It stands on the seat's own branch and lands in no ticket's tree.

**The question.** A database knows the anomalies between a query and its use. For one stored rule and one question
that finds it, each change the product knows is put between the finding and the use, on every road that holds a
result for later. The two moments are held apart by the order of calls; the one wait is that of the expiry's row,
whose change is the passing of an instant.

**The build.** The default branch's tip `ca939d8c9`, built and installed by the README's steps (`cargo build --release
-p daemon --bin eidnara-host --locked`, the packages, the payload, five tarballs, `npm install`) on x86_64 Linux, 96
cores. Real Pi (RPC mode) and real `opencode serve` 1.19.6 with the installed plugins, the daemon the first OpenCode
message starts, `eidnara-host gateway` of the installed payload, and the repository's scripted Bedrock peer as the
only model. The rig (`rig.ts`, `grammar.ts`) is seat h237's, with this seat's additions at its end.

**Files.**

- `table.ts`: the driver. Setup, then one row a change (found, changed, used), the grant's row, and the two fold
  sessions opened again behind every change. Evidence: `OUT/cells/<row>.json`, `OUT/fold-before.json`,
  `OUT/fold-after.json`, `OUT/driver.log`.
- `cells.ts`: the letter and the words of each cell, from one run's evidence. `matrix.ts`: the letters as one table,
  and two runs side by side.
- `held-probe/`: the contract crate's client over a gateway it spawns, a package of its own (`cargo build --offline
  --release --manifest-path held-probe/Cargo.toml`, with `CARGO_TARGET_DIR` in the scratch).
- `ask.ts`: the question a block could ask for the session that reads it (which rows captured from its own messages
  no longer stand, and what took each out), asked with the reads the daemon serves today. Evidence: `OUT/ask.json`.
- `lag.ts`: the ranked search behind a correction while the search projection is behind the store, with the tests'
  fixture admission installed; `H241_NO_ADMISSION=1` is its control. Evidence: `OUT/lag.json`.
- `note-oc.ts`: the note's road in OpenCode, which the table runs in Pi alone.
- `long.ts`: one session that typed two rules, folded, behind the rejection of one: 80 further requests, each searched
  for both rules (`H241_SUMMARY_PAD` makes each summary longer, so that the summaries pass their budget). Evidence:
  `OUT/long.json`.
- `cache.ts`: two open sessions behind a `mark_stale` and an `eidnara daemon stop`: whether a plugin's own copy of
  the block outlives the change (it did not: the first request starts the daemon again and is served the store).
- `smoke.ts`, `probe-fold.ts`: the first runs of the rig on this host.
- `env.sh`, `run.sh`: the environment of a run, with a home, a cache and a data root of its own under the scratch.
- `evidence/`: `r4` and `r5` are the first runs the findings quote (the tip, and the tip with the first prototype's
  plugins); `r8` and `r9` are the same pair with the crate's client among the roads; `r16` is the table behind both
  prototypes, and `r17.cells.json` its second run; `r10`, `r11` are `ask.ts`; `r12` the table's rows `b`, `c`, `d1`,
  `f`, `i` with a search admission; `r13`, `r15` `lag.ts` and `r14` its control; `r18`, `r19` `note-oc.ts` behind the
  prototypes and on the tip; `r20` `cache.ts`; `r21` to `r24` `long.ts` on the tip's daemon (`r22`, `r24` with longer summaries), `r25`, `r26` behind the
  third prototype's first form and `r29`, `r30` behind its form on the branch; `r28.cells.json`, `r31.cells.json` the
  table behind all three prototypes. `*.cells.json` are the cells of a run of the table.
  `checks/` holds what the checks of the three prototypes gave on this host: the plugins' tests, the OpenCode plugin's
  smoke, the daemon crate's unit tests on the branch and on the tip `ca939d8c9` (the same eleven fail in one plain
  `cargo test` run of all, and pass alone), the same unit tests and three integration tests under the repository's own
  runner, nextest, a process a test (4,432 pass, 0 fail), clippy over the daemon crate, and four end-to-end tests that fold a session which holds rules.

**To run it again** (the install directories are the seat's; `build-rest.sh` of seat h237 makes one):

```
research-outside/h241-found-then-used/run.sh table <root> [H241_INST=<install>] [H241_PROBE=<held-probe>] [H241_ROWS=b,d1]
bun research-outside/h241-found-then-used/cells.ts <root>/out
```

**The changes** (rows): `a` the agent's `revise` of a claim the tool wrote; `b` the user's later statement, typed in
another session and captured with `replaces`; `c` `/eidnara-memory-mark explicit_reject`; `d1` `mark_stale`; `d2`
`mark_disputed` with a file as evidence; `e` a rejected approach whose `Expires at` passes; `f` `eidnara-host
workspace erase-record`; `g` the deletion of the OpenCode session whose message the rule cites; `h` the agent's
`archive` of a claim the tool wrote; `i` `eidnara-host search rebuild`; `j` `eidnara daemon restart`; `k` an `end` of
a reached alias under version 2.

**Limits.** One store a run, eleven rules, a scripted model: the table says what each road gave, and nothing of what
a model then does with it. The fold's summary is the seat's script, written to the History Summarizer's prompt for
an open item. An install made by the README's steps admits no search projection (`search status`: `admission:
refused, no_manifest`), so row `i` changes nothing there and the plugin's own scan answers every search.
