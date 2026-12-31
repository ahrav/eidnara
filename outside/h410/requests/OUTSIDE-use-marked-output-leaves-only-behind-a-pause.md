OUTSIDE use: an output that the agent marks as spent leaves the request only behind a pause of the person's and past about two thirds of the window, on pinned and unpinned harnesses alike; the tool answers "Queued" and Pi's status has no line for it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h410 (use, usability; for the source's statement O5.2: history edits offered on their own). Build: the default branch at `3e3647d13c315b07269661fe9cf0387a148b221d`, installed by the README's Install block, x86_64, a scripted model. My bet expected history edits to be lost with the fold on a harness that gives the daemon no copy. That was wrong, and the run that showed it wrong showed when an edit takes effect at all. Rig and records: `eid-outside/eid-1/outside-h410-usability`, `outside/h410/` (`rig/edit.ts`, `bash rig/lane-edit.sh <lane> <port> <cell>`; `out/ed-*.json`; the long sessions `out/*-w.json`).

What the documents say. README: "With `compaction.edits` set to `true` in your own file, the agent keeps `eidnara_reduce` where Eidnara makes no summary, and the harness's own compaction stays the one that summarizes. A marked output leaves the request when Eidnara next rewrites it". The schema that the person's file points at: `execute_threshold_percentage`, default 65, "Context percentage that forces queued operations to execute"; `cache_ttl` is in the schema and in no sentence of the README.

What I did: one session; a command prints 400 lines (30,762 bytes of tool output in the request, with a sentence of the agent beside the call); the agent marks it with `eidnara_reduce` by its tag and is answered "Queued: drop §5§. User text is not eligible for a drop."; then turns, in three forms. Cells: Pi 1.12.0 and OpenCode 1.19.6 (pinned), Pi 1.9.1 and OpenCode 1.19.5 (no copy), each as set up, and Pi 1.12.0 and 1.9.1 with `compaction.enabled: false` and `compaction.edits: true`.

| form | cells | turns behind the mark | usage at the end, of 150,000 usable | the marked 30,762 bytes |
|---|---|---|---|---|
| 30 long turns of 40 KB, a second or two apart (`*-w`) | `pi12-off-w`, `pi91-off-w`, `pi91-no-w`, `oc195-w` | 17 or 18 | over 100 percent before the harness's own summary (a request of 711,452 bytes, at four bytes a token) | stand in every one of the 17 requests (Pi) and 18 requests (OpenCode 1.19.5) behind the mark; they leave with Pi's own summary at long turn 17, and never on OpenCode 1.19.5, whose 19th request the model refuses |
| 2 turns of 8 KB, a pause of 320 s, 2 turns (`ed-<cell>`) | 6 cells | 4 | 11 to 17 percent | stand in 4 of 4 requests in each of the 6 cells (24 of 24) |
| 4 turns of 40 KB, a pause of 320 s, 2 turns (`ed-<cell>-r2`) | 6 cells | 6 | 36 to 42 percent | stand in 6 of 6 requests in each of the 6 cells (36 of 36); OpenCode's status: "Pending: 1 drop, 20 tags", "Pass reasons: HARD first_render ×1, HARD ttl_expiry ×1, SOFT+ - ×8" |
| 10 turns of 40 KB, a pause of 320 s, 2 turns (`ed-<cell>-r3`) | `ed-pi12-off-r3`, `ed-pi91-off-r3`, `ed-pi91-no-r3`, `ed-oc195-r3` | 12 | 72 to 78 percent | stand in 10 of 10 requests before the pause and in 0 of 2 behind it, in each of the 4 cells: the first request behind the pause holds 63 bytes of tool output (the mark's own answer); OpenCode's status then says "Pending: 0 drops" |

On the pinned harnesses as set up (`pi12-w`, `oc196-w`) the marked output left with Eidnara's first summary (long turn 7 and 8), which took the unmarked turns beside it too, as seat h331 wrote on 30 December.

So, for the statement: the agent's edit does work alone, without a summary of Eidnara's and on a harness with no copy (3 of 3 such cells in the last row). What a person meets is the condition, which no sentence of the README names: the edit waits for a rewrite, a rewrite in a session without summaries came only behind a pause longer than the cache's time to live (320 s here; not in 17 turns a second or two apart, up to a request of 711,452 bytes), and the rewrite takes the output only past the threshold (not at 36 to 42 percent). A person who works without such a pause, with `compaction.edits` as the README offers it, pays for the spent output in every request until the harness compacts: 17 requests of 30,762 bytes here.

What the surfaces say meanwhile: the tool, "Queued: drop §5§."; Pi's `/eidnara-status`, "Eidnara makes no summary here; the agent can drop tool output, and Pi compacts." and "Reclaimable / eligible: 0.0% · 0 / 44,464 tok" with the drop queued (it has no line for a queued drop; OpenCode's has "Pending: 1 drop"). The schema's sentence that a run contradicts as a person reads it: "Context percentage that forces queued operations to execute" (65): in `pi12-off-w` and `pi91-off-w` the request passed 65 percent of the model's 200,000 tokens at long turn 13 (546,548 bytes, at four bytes a token) and grew to 711,452 bytes at long turn 17 with the operation still queued.

Where it stands in the code: `crates/daemon/src/transform.rs` (`classify_materialize_reason`: a hard pass by `ttl_expired`, a soft one by `reductions_pending`), `crates/daemon/src/boundary.rs` (`execute_threshold_percentage: 65.0`, `force_materialize_percentage`), the tool's answer in `packages/opencode-plugin/src/tools/eidnara-reduce/acknowledgement.ts` and `crates/daemon/src/lib.rs` ("Queued: {}. User text is not eligible for a drop.").

What I would change, smallest first: (a) say the condition where the README offers `compaction.edits`: the output leaves at the next rewrite of the request once the session has filled about two thirds of what it may fill, and a rewrite comes behind a pause of five minutes or with a summary; (b) give Pi's status the line that OpenCode's has ("Pending: 1 drop"); (c) in a session that Eidnara does not summarize, let the threshold force the rewrite as the schema's sentence says, since there the provider's cache is the only thing the wait protects and the queued bytes are paid in every request.

Limits: one kind of output (a shell command's, 30,762 bytes), one pause length (320 s), a scripted model that counts four bytes a token, one run a cell; the figures of usage are the status's own. Whether the threshold alone would force the rewrite at a slower pace than a turn every second or two, short of the cache's five minutes, was not run.
