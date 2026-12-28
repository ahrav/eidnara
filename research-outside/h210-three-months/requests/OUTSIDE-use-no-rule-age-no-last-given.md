OUTSIDE use: no surface shows a person when a rule was stated or when it was last given to a session, though the store holds both and shows the second for a file

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h210 (use, usability), bet "I have not touched this project for three months"; build `61e637ee4` installed by the README's steps, Pi 1.10.0, OpenCode 1.19.6, x86_64; the run is described in `OUTSIDE-use-gone-paths-given-as-current`. Two tasks of a person who comes back: "tell which rules were stated in the first week and never used since" and "see when each rule was last given to a session". In my project 52 of the 60 rules were stated on 31 July, 2 August and 4 August (the first week), the rest on 30 August and 19 September; sessions of 31 July to 27 September were given them.

**What each surface shows of a rule's time** (each line typed on 28 December, the answers in `runs/`):

| surface | typed | a time of stating | a time of last giving |
|---|---|---|---|
| the list, Pi and OpenCode | `/eidnara-memory-mark list`, `list <id>` | none: `- mem_275a… / block: User stated: Document every command line flag in the file docs/FLAGS.md.` | none |
| the list by day | `/eidnara-memory-mark list 2026-07-31` | `No memory of …/saltmarsh has "2026-07-31". …` | |
| the list's order | `/eidnara-memory-mark list 23` | newest first, the stale ones last; the order is the one hint, and what waited three months stands on top of it (`OUTSIDE-use-waited-three-months-read-at-open`) | |
| the agent's search | `Search your memory for: …` | none: each row ends in `{"anchor":…,"message":"8587a242","model":…,"quote":…,"session":"019fb98a-…","source":"memory_capture","speaker":"user"}` | none |
| the agent's read by id | `eidnara_memory {"action":"get",…}` | none (the same fields, `knownAsOf` a commit number) | none |
| `<project-memory>` | (the agent's request) | none in the first three sessions of my return; `[2026-08-30T19:01Z]` on each listed line once a named file is listed, to the agent alone | none |
| the status, the doctor, the daemon's status | `/eidnara-status`, `eidnara doctor`, `eidnara daemon status` | none | none |
| the review command | `eidnara review outcome mem_012ce8cda47fa47a51165d9359f1e244` | none | `Unretired serves: 2 / Disputed after serve: 0`: a count, no day, one id a line |

So both tasks are "no way" for a person. The nearest thing, `eidnara review outcome`, stands in `docs/memory-reviewer-operations.md` alone (the README does not name it), takes one id a line (60 typed lines for 60 rules) and counts the serves that are not retired: a serve is kept 30 days. When I came back, the 17 serving records of 31 July to 27 September had all run out: 3 had been retired while I still worked (their 30 days ended on 30 August and in September) and the other 14 were retired at 19:10:18 on the day of my return, 31 seconds after the daemon started (commit 291 of `eidnara-kernel/use-outcome-expiry`, cause `use outcome retention expired`; `retain_until` 29 September to 27 October), so the `2` I was shown were my own two sessions of that evening. For a person away longer than 30 days the answer to "never used since" is always "used today", by the act of asking.

The agent is hardly better placed. The block's minutes are there only beside a named file, cover only the lines the block lists, and in my run the 21 lines left out for room were first-week rules (9 of 31 July, 10 of 2 August, 2 of 4 August), so the question "which rules are from the first week" could not be answered from that block either.

**The store has it.** `commit_log.recorded_at` holds the minute of each memory's commit (the block's `[…]` is read from it, `crates/daemon/src/canonical_memory.rs:1208`). `use_outcomes` (`recorded_at`, `last_transform_at`, `session_id`, `harness`) with `use_outcome_decisions.object_id` holds each serve by rule: on 27 September it held 17 serves over 824 rule rows. And for a file the product keeps and shows exactly this: `README.md (the agent used it in 1 earlier session, last on 2026-12-28; last changed 2026-12-05T10:00Z)` in `NAMED_FILES`.

**What I would change.** (1) The list shows the day beside each row (`recorded 2026-07-31`) and takes `--before DAY` or `--oldest`; for what waited, the day it was typed. (2) One stamp a memory, "last given", kept past the 30 days of the serving record (a day, a harness; no session text), shown in the list and by `eidnara review outcome`, which could also take no id and print a page. (3) The README names `eidnara review outcome` where it speaks of what a session was given, with the 30 days.

**Limits.** One run. I read the Kernel store with `sqlite3 -readonly` for the counts above; no row was written by me. Nearest earlier seats: h183 (from a rule back to its typed sentence) and h187 (stated keeping times); neither asks for a rule's age or its last use.

Files on `eid-outside/eid-1/outside-h210-usability` under `research-outside/h210-three-months/`: `runs/t5-pi-list-one-id.txt`, `runs/t5-pi-list-by-day.txt`, `runs/t5-pi-list-oldest.txt`, `runs/t5-pi-get-live.txt`, `runs/t6-review-outcome.txt`, `runs/t6-use-outcomes.txt`, `runs/t5-pi-block-with-named-file.txt`.
