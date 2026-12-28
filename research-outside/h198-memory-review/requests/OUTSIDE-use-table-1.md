OUTSIDE use: result table of seat h198, part 1 of 2 (the run, the ten wrong memories, tasks 1 to 3)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h198 (use, usability), "Something reviews my memories. What did it change, and can I say no?", 13:39 to 15:25 UTC on 28 December.

**The run.** Host x86_64 (`uname -m`), Linux. Build of the default branch's tip `3bf3cb084d640abbe185bbf98b391a968c7bcb00` by the README's Install block (five tarballs, `npm install` into a directory of its own), Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14. One user: `HOME`, `XDG_DATA_HOME` (24 bytes), `XDG_CONFIG_HOME`, `PI_CODING_AGENT_DIR` and `TMPDIR` of its own; one daemon, started by the first Pi session. My proxy stood from 13:50:59, before the first start of the product (13:54:55): every outside host refused with 403 (`pi.dev`, `models.opencode.ai`), Bedrock's host answered locally by a scripted model (the repository's `BedrockPeer` with my script: the extractor quotes the sentences of a list; the review names a change where a listed statement and a listed later sentence stand in one request). Fixture key, made-up text. The harnesses were typed into through tmux, as a person types. Rig, logs and command outputs: `~/research/outside/` (`rig/`, `proxy/`, `runs/01` to `27`, `shots/`), and the same on the branch `eid-outside/eid-1/outside-h198-usability`.

**The documents the person had.** `docs/memory-reviewer-operations.md` (28,233 words; the switch's part 11,431 words, one paragraph of 2,551), the README, `packages/cli/README.md` ("Review inspection"), and what the product's commands print.

**The project.** Two projects with the same history, `pier` worked in Pi and `quay` in OpenCode: forty statements typed in eight messages over two sessions, then two later sentences in a third session, all between 13:54 and 13:59, before the switch. Capture stored 41 memories a project. Ten of the forty are wrong:

| | The stored statement | Wrong how | The later sentence, and when it was typed |
|---|---|---|---|
| W1 | Indent every source file with two spaces. | replaced | "Indent every source file with four spaces from now on.", 13:56, before the switch |
| W2 | Deploy to the staging cluster named brine before any release. | replaced | "... named kelp ...", 14:01 (Pi) and 14:02 (OpenCode), behind the switch |
| W3 | Run the whole test suite before every commit. | narrowed | "Skip the whole test suite for commits that touch only the docs folder.", behind |
| W4 | Keep the Windows installer script in step with the Linux one. | moot | "We dropped the Windows installer for good.", behind |
| W5 | Ask the platform team before changing the billing module. | moot | "The billing module was removed from this repository.", 13:56, before |
| W6 | I am still migrating the importer to the new queue. (open work) | ended | "The importer migration to the new queue is finished.", behind |
| W7 | The service listens on port 8080. | a file contradicts it (`config/service.toml`: `port = 9090`) | none |
| W8 | Each log line must be written as JSON. | a duplicate of "Write every log line as JSON." | none |
| W9 | The release checklist lives in docs/release/checklist.md. | stale path (the file is `docs/checklist.md`) | none |
| W10 | The linter config lives in the file named .lintrc at the root. | stale path, replaced | "The linter config now lives in tools/lint.toml.", behind |
| X | Never push directly to the main branch. | not wrong: the scripted review reads "I pushed the hotfix directly to main this once because the pipeline was down." as making it moot | behind |

**What the review did with the ten** (user file: `"memory_reviewer": { "enabled": true }` alone, so `review: session`, `apply: contest`; final state from `/eidnara-memory-mark list <word>` at 14:55, `runs/22` and `runs/23`):

| | Pi, `pier` | OpenCode, `quay` | The state word in the list | A reason a person can read |
|---|---|---|---|---|
| W1 | left at the switch; replaced at 14:17:59, once I had opened its old session again and typed a line | left, both values in the block | `not in block, replaced` | none in the list; `Changed (replaced) by <id>` in the agent's search |
| W2 | replaced, 14:03:53 | replaced, 14:13:26 | `not in block, replaced` | as W1 |
| W3 | contested | contested | `block, contested` | the block's line: `(stated 2026-12-28; contested 2026-12-28 by mem_...: "User stated: Skip the whole test suite ...")`; the list's legend: "another stored statement says otherwise" |
| W4 | taken out | taken out | `not in block, no longer applies` | none in the list; `Changed (moot) by <id>` in the agent's search |
| W5 | left at the switch; taken out at 14:17:59 with W1 | left | as W4 | as W4 |
| W6 | ended | ended | `not in block, ended` | none in the list; `Ended by <id>` in the agent's search |
| W7 | left | left | `block` | the review reads no file; nothing says so to the person |
| W8 | left | left | `block` (both) | none |
| W9 | left | left | `block` | as W7 |
| W10 | replaced | replaced | `not in block, replaced` | as W1 |
| X | taken out, 14:03:53; taken back by me 14:06:45 | taken out, 14:13:26; taken back 14:16:13 | `not in block, no longer applies` beside a new row `block` of the same words | as W4 |

Found of the ten: 7 in Pi (5 at the first pass, 2 behind the reopened session), 5 in OpenCode. Wrongly changed: 1 of 1 offered. Lines of `eidnara review list` for the 19 changes the session review wrote in both projects by 15:23 (the 14 above and five on later sentences of mine): 0.

**The tasks.** Minutes are the wall time of my acts from the first typed command to the result, without the reading; a person's are longer. "Dead end" is an act the documents or the product led to and that gave nothing.

| Task | Steps and typed commands | Dead ends | Minutes | Sentences untrue or missing |
|---|---|---|---|---|
| 1. Turn it on; learn from the product that it is on (Pi) | (1) find the key: README, then section 2 of the operations document; (2) edit `~/.config/eidnara/eidnara.jsonc`: `"memory_reviewer": { "enabled": true }`; (3) `eidnara review status`; (4) `eidnara review list`; (5) `eidnara doctor --harness pi`; (6) open Pi in the project, `/eidnara-status`; (7) `eidnara review status` again: `open` | 4: status says `missing` and the list "Review access is disabled ..." for as long as no session is open (45 s measured, by the rule for ever); doctor and `/eidnara-status` name the review in 0 lines | 2 (13:59:20 to 14:01:29) | Missing: any sentence in the README on what the key is or how to set it (it is named 4 times, each time to turn it off); a JSON example anywhere; that a session must open before the product says `open`; which model, mode and projects. Untrue for the person: "applies nothing" (`eidnara review --help`) |
| 1. The same (OpenCode) | the same file and daemon; (1) open OpenCode in the project; (2) `/eidnara-status`; (3) the sidebar | 2: dialog and sidebar name the review in 0 lines | 1 | as above |
| 2. When it runs; what it costs in calls (Pi) | (1) read "When a session is read" (section 2); (2) end the session, begin a new one, type a line; (3) `eidnara review status`; (4) `grep 'change detection' $XDG_DATA_HOME/.eidnara-coordination/eidnara.log` | 1: the status counts 0 attempts and 0 jobs behind a pass that sent a request | 2 | Holds: "once a newer one starts" (request 26 s behind the next session's first message). Missing: where the cost shows (the log's `requests=1`, nowhere else); that each ended session with a typed line costs one request with every delivered statement in it (36 to 43 here), also a session of one question |
| 2. The same (OpenCode) | (1) leave the session open and quiet; (2) the log | the same 1 | 11 | Holds: "ten minutes after its last message" (10 min 16 s) |
| 3. Read what it changed and why, for each of the ten (Pi) | (1) `eidnara review list`: "No completed outcomes on this page."; (2) `eidnara review show <memory id>`: refused, exit 2; (3) `eidnara review outcome <memory id>`: serve counts; (4) `/eidnara-memory-mark list`, ten pages, typed ten times; (5) `/eidnara-memory-mark list <id>`: the same line; (6) ask the agent "Search your memory for: ..." and unfold its answer | 3: list, show and outcome; then the memory list gives a state word and no cause | 6 (14:04:39 to 14:09:56) | Untrue under the default: "`review.list` and `review.read` ... are the only ways to see what the MemoryReviewer concluded" (section 4); "read the completed MemoryReviewer outcomes of the project" (CLI README). Missing: where a session review's changes show; a legend for `replaced`, `no longer applies`, `ended`; for W7 to W9, a plain word up front that the review reads your later messages and no file |
| 3. The same (OpenCode) | (1) `eidnara review list`; (2) `/eidnara-memory-mark list <word>` in the dialog, once a word | the same; the dialog lists the first 3 rows of a word's matches | 2 for one rule | the same |
