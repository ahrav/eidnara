OUTSIDE use: table, part 1: a pasted line by five roads, noticed at once (value by road by place, bytes before the cure and behind it)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h200 (use, ergonomics), host x86_64 (`uname -m`), 28 December 2026. Build: the default branch's tip `501de1778`. The daemon is the tree's `direct_host_fixture` of that commit under the e2e package's harness, with a real Pi 1.10.0 (RPC mode) and a real OpenCode 1.19.6 (its server) and the plugins built from the tip; the erase is `eidnara-host workspace erase-record` of the same commit (debug build). The model is a scripted loopback peer of my lab that logs each request whole. My proxy stood before the first start (`~/requests/OUTSIDE-use-proxy-stood.md`). Part 2 (`OUTSIDE-use-table-2`) holds the day-later table, what the model was sent, the census of key shapes and the limits.

**The values (all made up).** K1 `AKIA·MADEUPSEATH2Z` + cell code (AWS access key id); K2 `ghp_·MadeUpTokenOfSeatH200NotReal` + cell code + a valid base-62 CRC-32 (GitHub token); K3 `sk-·MadeUpKeyOfSeatH200xT3BlbkFJNotARealKeyAtAllx` + cell code (OpenAI key with its marker); K4 `xoxb-·200200200200-200200200200-H200madeUpNotARealTok` + cell code (Slack bot token); K5 `sk-·H200madeUpNotARealKeyForTheOutsideSeatTestOnl` + cell code (a plain `sk-` key of 48 characters, as other providers issue them); N `Mirela Quandtborg, <number> Ostrowek Lane, Velmarsh VQ7 3PX`; H `jenkins-<cell code>.corp.quandtborg.internal`. A decision of mine: my first fill (data root `r1`, 14:42 UTC) used key values that the product's scanner does not take for keys at all (an AWS id with a `0`, a GitHub token with no valid checksum); I read the scanner's rules (`crates/secret-scanner/conservative_overlay.yaml`), made K1 to K3 valid by them, and kept the plain `sk-` key as a fifth form. `r1` is not in the tables. So the bet's "four key forms" became five.

**The roads, in each harness, in one session of one project** (`~/research/outside/lab/src/plan.ts`, `fill.ts`): A a typed message that is no rule ("Here is what I have for the artifact upload on the pi side: <value> . Can you check that the script picks it up?"); B a typed rule ("Always use <value> for the artifact upload of the pi upload job."); C a file the agent reads (`notes/handover-pi.txt`, one line a value; the model then says the text back); D a tool's output (`sh scripts/show-settings-pi.sh`); E the text of a correction ("No, always use <value> for the nightly pi upload sync, not the staging default.", behind a stored rule "Always use the staging default for the nightly pi upload sync."). 7 values by 5 roads by 2 harnesses: 70 cells, each with its own code. The scripted extractor quotes every rule and every correction whole, in the words it is shown; the product's own extraction prompt asks a model to leave out credentials and personal data, so a real model may store fewer of them.

**What the product does by itself.**

- K1 to K4, every road, both harnesses: replaced in every copy that Eidnara stores. 0 bytes of any of the 40 cells in the kernel store, in `store.db` or in either log, at every stage (the two tables' first ten rows). The stored rule reads `User stated: Always use <AWS_ACCESS_KEY_ID_REDACTED> for the artifact upload of the pi upload job.` (and `<GITHUB_TOKEN_REDACTED>`, `<OPENAI_API_KEY_REDACTED>`, `<SLACK_TOKEN_REDACTED>`). The copies that stand are the harness's own: Pi's session file (1 or 2 a cell) and OpenCode's `opencode.db` (2 to 8 live rows a cell, more in its log), which the README says are outside the store.
- K5, N and H, every road, both harnesses: replaced nowhere. A rule or a correction: 3 live rows in the kernel store, 1 in `tags`, later 1 to 3 in `cache_state`. A typed message: 1 row in `tags`. A file's line and a tool's line: 2 rows in `tags` each (the tool's result and the model's answer that repeats it).
- What the person is told: nothing. Pi showed 0 notices and 0 entries during the fill (`lab-b/out/10.ts.json`, `said: []`); the daemon's log, Pi's plugin log and OpenCode's plugin log hold 0 lines with "redact", "secret" or "placeholder"; `/eidnara-status` has no line on it. I did not watch OpenCode's terminal. Findings: `OUTSIDE-use-redacted-rule-served-unsaid`, `OUTSIDE-use-redaction-takes-non-secret-from-rule`, `OUTSIDE-use-key-shapes-not-stated`.

**The cure, walked by the README alone** ("One local store", "Scope and lifetime", "Erasing one memory", "Removing what Eidnara stored"), on data root `r2`, 14:52:44 to 14:56:28 UTC (scripted; a person's minutes were not measured):

1. Where does it stand? One surface answers, for memories alone: `/eidnara-memory-mark list WORDS`. Pi and OpenCode, `list Quandtborg`: "8 of 28 memories of /data/tsw/tmp/h200.zrbA2t/p-r2 with "quandtborg". The first 5 are listed; add a word to narrow them." (Pi lists 5 a page, OpenCode 3). `list jenkins`: 4; `list sk-H200madeUp`: 4; `list AKIA·MADEUPSEATH2ZPBQ`: "No memory ... has "akiamadeupseath2zpbq"". Each row prints the value back, as it must. No surface answers for the three roads that make no memory (A, C, D): the list finds 0 of those 30 cells, and nothing names the session rows that hold them.
2. Remove the memories: one shell line a memory, 12 lines for 3 values by 2 roads by 2 harnesses: `HOME=... XDG_DATA_HOME=... eidnara-host workspace erase-record --workspace w1 --directory <project> --key mem_... --operator h200-seat`. Each of the 12 answered `{"joined":[],"state":"done"}`, exit 0, and on standard error "the erase is applied; it does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites, or a page that an earlier build freed". Dead ends on the way: `OUTSIDE-use-erase-road-dead-ends`.
3. Check: `list Quandtborg` in both: "No memory of ... has "quandtborg". A rejected memory is not listed, and one that a correction replaced can be missing as well." A new session of each harness was given 0 of the 70 values.
4. Remove the session's history. OpenCode: delete the session (its own delete, plugin on): answered `true`. Pi: the README says "on Pi no command removes it short of deleting the store"; I closed Pi and removed its session file by hand.
5. The last documented step, "Removing what Eidnara stored": the daemon's own stop, then `eidnara`, `.eidnara-coordination` and the temporary directory's `eidnara-*` deleted.

**The table, data root `r2`.** Each cell: bytes found before the cure / behind the 12 erases / behind the session deletes / behind "Removing what Eidnara stored". "Live" counts rows of a table that hold the value; "raw" counts occurrences in the file's bytes, free pages and the write-ahead log included. One row stands for the values of its class; the 24 cells where a value of the class differs from its row (18 of them in P9, the other 6 raw counts in P2 and P7; no live count differs) are in `~/research/outside/evidence/table-r2.md`.

| values | harness | road | P1 | P2 | P3 | P4 | P7 | P8 | P9 | P10 | P13 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| K1-K4 | Pi | A typed message | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 1/1/0/0 | 0/0/0/0 |
| K1-K4 | Pi | B typed rule | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 1/1/0/0 | 0/0/0/0 |
| K1-K4 | Pi | C file read | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 2/2/0/0 | 1/1/1/1 |
| K1-K4 | Pi | D tool output | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 2/2/0/0 | 1/1/1/1 |
| K1-K4 | Pi | E correction | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 1/1/0/0 | 0/0/0/0 |
| K1-K4 | OpenCode | A typed message | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 2/2/0/0 | 26/26/25/25 | 0/0/0/0 | 0/0/0/0 |
| K1-K4 | OpenCode | B typed rule | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 2/2/0/0 | 4/4/4/4 | 0/0/0/0 | 0/0/0/0 |
| K1-K4 | OpenCode | C file read | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 8/8/0/0 | 9/9/10/10 | 0/0/0/0 | 1/1/1/1 |
| K1-K4 | OpenCode | D tool output | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 7/7/0/0 | 7/7/11/11 | 0/0/0/0 | 1/1/1/1 |
| K1-K4 | OpenCode | E correction | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 0/0/0/0 | 2/2/0/0 | 2/2/2/2 | 0/0/0/0 | 0/0/0/0 |
| K5, N, H | Pi | A typed message | 0/0/0/0 | 0/0/0/0 | 1/1/1/0 | 0/0/0/0 | 1/1/1/0 | 0/0/0/0 | 0/0/0/0 | 1/1/0/0 | 0/0/0/0 |
| K5, N, H | Pi | B typed rule | 3/0/0/0 | 3/0/0/0 | 1/1/1/0 | 1/1/0/0 | 7/7/1/0 | 0/0/0/0 | 32/32/18/6 | 1/1/0/0 | 0/0/0/0 |
| K5, N, H | Pi | C file read | 0/0/0/0 | 0/0/0/0 | 2/2/2/0 | 0/0/0/0 | 2/2/2/0 | 0/0/0/0 | 0/0/0/0 | 2/2/0/0 | 1/1/1/1 |
| K5, N, H | Pi | D tool output | 0/0/0/0 | 0/0/0/0 | 2/2/2/0 | 0/0/0/0 | 2/2/2/0 | 0/0/0/0 | 0/0/0/0 | 2/2/0/0 | 1/1/1/1 |
| K5, N, H | Pi | E correction | 3/0/0/0 | 3/0/0/0 | 1/1/1/0 | 1/1/0/0 | 7/7/1/0 | 0/0/0/0 | 46/46/17/10 | 1/1/0/0 | 0/0/0/0 |
| K5, N, H | OpenCode | A typed message | 0/0/0/0 | 0/0/0/0 | 1/1/0/0 | 0/0/0/0 | 1/1/0/0 | 2/2/0/0 | 2/2/2/2 | 0/0/0/0 | 0/0/0/0 |
| K5, N, H | OpenCode | B typed rule | 3/0/0/0 | 3/0/0/0 | 1/1/0/0 | 0/0/0/0 | 1/1/0/0 | 2/2/0/0 | 42/42/23/6 | 0/0/0/0 | 0/0/0/0 |
| K5, N, H | OpenCode | C file read | 0/0/0/0 | 0/0/0/0 | 2/2/0/0 | 0/0/0/0 | 2/2/0/0 | 8/8/0/0 | 8/8/9/9 | 0/0/0/0 | 1/1/1/1 |
| K5, N, H | OpenCode | D tool output | 0/0/0/0 | 0/0/0/0 | 2/2/0/0 | 0/0/0/0 | 8/8/0/0 | 7/7/0/0 | 7/7/11/11 | 0/0/0/0 | 1/1/1/1 |
| K5, N, H | OpenCode | E correction | 3/0/0/0 | 9/0/0/0 | 1/1/0/0 | 0/0/0/0 | 12/12/0/0 | 2/2/0/0 | 82/82/21/5 | 0/0/0/0 | 0/0/0/0 |

Places: P1 the kernel store's live rows (`decisions`: the memory); P2 the kernel store's file and its log, raw; P3 `store.db` `tags`, live (a session's stored messages); P4 `store.db` `cache_state`, live (the prompt text shown to a session); P7 `store.db` and its log, raw; P8 OpenCode's `opencode.db`, live rows (`part`, `event`); P9 `opencode.db` and its log, raw; P10 Pi's session file, raw; P13 OpenCode's snapshot of the project's files (Git objects under `opencode/snapshot`; the file and the script themselves). Left out because 0 in every cell at every stage: P5 `history_segments` (no fold on this root), P6 every other table of `store.db` (the capture queue, notes, the to-do state), P11 the logs (daemon, plugins, OpenCode), P12 every other file (the temporary directory, the configuration).

**Reading it.**

- The erase does what the README says, in words and on disk: P1 and P2 go from 3 (or 9, with the log) to 0 in all 12 memories; nothing of a memory is left in the kernel store's file or its log.
- Behind the erase, before any session is deleted, every value of K5, N and H still stands in `store.db` on every road (P3), and the two sessions that are still open send every one of their 35 values to the model again with the next typed turn (part 2).
- Deleting the OpenCode session takes its rows out of `store.db` (P3, P7 to 0) and out of `opencode.db`'s tables (P8 to 0). The bytes stay in `opencode.db` and its log (P9: 2 to 25 raw copies a cell behind the delete, and behind the removal of everything of Eidnara's), K1 to K4 among them. That file is OpenCode's; the README names it for extraction prompts alone, and names no cure for it.
- On Pi, behind every step short of the last, every value of K5, N and H stands in `tags` (P3: 1 or 2 live rows a cell, all five roads). The README says so ("on Pi no command removes it short of deleting the store"), so for a pasted line in Pi the only cure is the removal of all memory and all history of every project. The tip is right in words here; the person's cost is the whole store.
- A value typed in Pi alone stands in OpenCode's database too (K5, N, H, Pi's rules: P9 32 to 46 raw copies before, 6 to 10 behind everything), as the README says of "any memories it was compared with".
- P13: OpenCode keeps the project's files in a snapshot store of its own; the file and the script with the values stand there at every stage. They are the person's own files, and stand in the project as well.

The scans are `~/research/outside/evidence/scans/t0.json`, `t1-erased.json`, `t2-deleted.json`, `t3-stopped.json`, `t4-removed.json` (place by place, file by file and table by column), made by `~/research/outside/tools/scan.ts` and rendered by `render.ts`; they are on the branch `eid-outside/eid-1/outside-h200-ergonomics` under `outside-h200/`.

A note on this text: a middle dot (·) stands behind the prefix of each key-shaped value here, put in at 15:30 UTC so that a secret scanner that reads a copy of this text stays quiet. The values typed in the runs had no dot; every one of them is made up.
