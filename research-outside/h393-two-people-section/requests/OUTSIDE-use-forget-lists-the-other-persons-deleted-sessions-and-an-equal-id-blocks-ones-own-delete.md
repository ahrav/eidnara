OUTSIDE use: under a `principal` each, `/eidnara-forget` shows one person the deleted sessions of the other with their file paths, and a second person's file of an equal session id keeps the first person from deleting her own session

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h393 (use, ergonomics; O2.3). Build: default branch at `74b2e19ffc`, made and packed by the README's Install block on this host (x86_64), Pi 1.10.0, a scripted model. Two cases in which the source's statement O2.3 was not met although each person had set a `principal`, which the README's section "Two people on one machine" names as the one means by which Eidnara tells two people of one store apart.

**The sentences.** README, "Two people on one machine": "Eidnara tells them apart only by a `principal` that each sets". "Configuration": "A session that Eidnara served under one name is refused under another, and so is its deletion: set the earlier name, or none, to go on with it." "Deleting what is stored of one Pi session": "What it lists: each session of this project whose file is gone from every place where Eidnara has seen it."

**The arrangement (run N1, then N1d).** One login, one data home (`$S/sn`), one user file with `"principal": "{env:EIDNARA_WHO}"` (mira, otto; `/eidnara-status` said `Name: mira (from .../eidnara.jsonc, ...)` and `Name: otto (...)`), a `PI_CODING_AGENT_DIR` each, the same folder `$S/work/harbor`. Mira worked in `pi --session-id standup-n1` (two rules, a note, a memory by the tool). Otto opened `pi --session-id standup-n1` in the same folder and was refused (`session_unresolved`); his Pi keeps a file of that id in his own directory all the same. Both also had sessions with ids that Pi made.

**Case 1: the first person cannot delete her own session.** Mira did what the README says for one Pi session: in another session `/resume`, chose `standup-n1`, Ctrl+D, Enter (her file was gone: 0 files named `standup-n1` under `pi/mira/sessions/`), then `/eidnara-forget`. The answer, word for word (`~/research/outside/shots/n1d-mira-forget.txt`):

`Eidnara knows no session of this project whose file is gone. It cannot show one that you deleted before the release that brought this command, nor one that ran with --no-session. It leaves out one whose folder is missing too, as on a disk that is not mounted.`

None of the three reasons it names was hers. The store then kept 63 rows under `standup-n1` (cache_state 1, block_identities 18, memory_capture_jobs 12, pass_trace 1, tags 15, user_hints 6, overlay_frontiers 1, temporal_marks 6, notes 1, transform_session_roots 2; `~/research/outside/rig/sesrows.sh mira standup-n1`).
Control: she deleted another session of hers by the same steps (id `01a2c9dc-d7df-723a-b7c7-fb43f715a05a`, a file that only she had); `/eidnara-forget` offered it at once (`shots/n1d-mira-forget2.txt`: `Pi has no file any more at: 1. .../pi/mira/sessions/.../2026-12-31T02-10-23-328Z_01a2c9dc-...jsonl`), and `standup-n1` still was not offered.
Cause shown: otto then deleted his own file of `standup-n1` in his Pi (`/resume`, Ctrl+D, Enter). Mira's next `/eidnara-forget` offered the session (`shots/n1d-mira-forget3.txt`):
`   2. /data/tsw/tmp/h393.sltjlF/pi/otto/sessions/--data-tsw-tmp-h393.sltjlF-work-harbor--/2026-12-31T02-00-06-008Z_standup-n1.jsonl and`
` /data/tsw/tmp/h393.sltjlF/pi/mira/sessions/--data-tsw-tmp-h393.sltjlF-work-harbor--/2026-12-31T01-59-25-403Z_standup-n1.jsonl`
and her `yes` was answered `Deleted: 2. ...` with 0 rows left under the id. So for as long as the other person keeps a session file of the same id in the same folder, which Eidnara refused to serve him, she is told that there is nothing to delete.

**Case 2: the second person is shown the first person's deleted sessions.** Otto's `/eidnara-forget`, typed in a session that reads as `otto` (`shots/n1d-otto-forget.txt`):

` Pi has no file of these sessions any more. Which one is to be deleted in Eidnara too?`
` → 1.`
` /data/tsw/tmp/h393.sltjlF/pi/mira/sessions/--data-tsw-tmp-h393.sltjlF-work-harbor--/2026-12-31T02-10-23-328Z_01a2c9dc-d7df-723a-b7c7-fb43f715a05a.jsonl`
`   2. /data/tsw/tmp/h393.sltjlF/pi/otto/sessions/.../2026-12-31T02-00-06-008Z_standup-n1.jsonl and`
` /data/tsw/tmp/h393.sltjlF/pi/mira/sessions/.../2026-12-31T01-59-25-403Z_standup-n1.jsonl`

Entry 1 is a session that only mira ever had. He chose it; the question named its id (`The session's id is 01a2c9dc-d7df-723a-b7c7-fb43f715a05a.`) and what a yes deletes. He typed `yes`. The answer (`shots/n1d-otto-forget-yes.txt`):

`Not confirmed: 1.` / `.../pi/mira/sessions/.../2026-12-31T02-10-23-328Z_01a2c9dc-d7df-723a-b7c7-fb43f715a05a.jsonl` / `Eidnara's daemon did not say that it is deleted. Nothing is sent again by itself. Run /eidnara-forget again to see whether it can still be shown. One that is not shown can still be stored.`

The rows of her session were the same before and after (11 rows in 9 tables), so the Configuration's sentence held: the deletion under another name was refused. But he was not told that it was refused or why, and the advice ("Run /eidnara-forget again") leads in a circle.

**Counts.** Entries of otto's list that are mira's alone: 1 of 2; entries that hold a path of mira's: 2 of 2. What he was given of hers: for each deleted session its id, the second it began, and the path of her Pi directory; text of hers: 0 of her 25 made-up words. Sessions of her own that mira could not delete while his file stood: 1 of 2 tried (the one with the equal id). Words on any surface that name the other person's file as the cause: 0.

**Where it stands.** `packages/pi-plugin/src/opened-sessions.ts`: the notes under `<data root>/eidnara/context/opened-pi/` hold `sessionId`, `projectRoot`, `sessionFile` and no name; `goneSessions(projectRoot, current)` (line 78) groups them by the id alone and lists a session when every noted file is gone (`places.every(... isGone(place))`, line 92), whoever noted it. The question and the answers are the forget command's in the Pi plugin.

**What I would change.** A note records the name that its route read as (or none), and `goneSessions` takes the reader's name: it lists the sessions whose notes under that name are all gone and leaves the notes of other names out of both the list and the "every place" test. A refused deletion says that the session is kept under another name, in the words the README has ("set the earlier name, or none, to go on with it"), in the place of "did not say that it is deleted". With no name set, the list stays the project's, as the section says of such people that they are one user.

**Limits.** Pi alone (OpenCode has no such command); one run of each step on one host; two people as one uid. The refusal of otto's deletion was read from the store's rows and from his screen; the daemon's log of it was not read.

Screens: `~/research/outside/shots/n1d-*.txt`; every typed line with its second in `shots/typed.log`.
