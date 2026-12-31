OUTSIDE use: result table, part 3: a stale mark, a reject, a name and a typed correction in a Pi session, and the first prototype's line followed to an erase

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h439 (use, ergonomics), host x86_64 by `uname -m`, for the source's statement O3.1. The rig of part 2 (the pinned Pi, the fixture daemon and debug programs of the seat's branch, a scripted model peer), two more scripts, each once: `rig/roads5.ts` (Y, 14:05 UTC) and `rig/roads6.ts` (Z, 14:08 UTC), logs `out/roads5.log` and `out/roads6.log` on the seat's branch. By then the plugin was the first prototype's (commit `663a394c5a`) and `eidnara-host` the second prototype's (`3d9e3ff9b4`): the list's new line shows in Z03, and `show` ends with `"project":"…"` in every record. Nothing else of the two changes touches these cells. `list` is `eidnara projects`, `show` is `"memories"` of `workspace show --directory $W`, `mark list` is the first line of `/eidnara-memory-mark list --all` typed in Pi, `status` is the line of `/eidnara-status`, `Find` is one Find through a gateway bound to the project, `export` is the line of `workspace export` cut to the members that are not 0.

| Record | Event | list | show | mark list | status | Find | export | For O3.1 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Y01 | two rules typed in Pi and stored | `memories stored: 2` | 2 | `2 memories of $W.`, both `block:` | `- Memories: 2` | 2 | `"records":2,"revisions":2` | for |
| Y02 | `/eidnara-memory-mark mark_stale <id> --yes` on the first | 2 | 2 | `2 memories`, the first `stale, not in block:` | `- Memories: 2 (1 marked stale)` | 2, the first with `"label":"outdated"` | `"records":1,"revisions":1`, `"stale":1` | for: every line that shows it names it stale; the list and `show` count it as stored, which the README says of a stale rule ("Its text stays in the store") |
| Y03 | `/eidnara-memory-mark explicit_reject <id> --yes` on the second | 2 | 2 | `1 memory of $W.` | `- Memories: 1 (1 marked stale)` | 1 | `"records":0`, `"hidden":1,"stale":1` | as documented: "The count is of the memories stored, also those that you rejected" (README, line 875), now run; the shell says 2 and the harness 1, and here a sentence says why |
| Y04 | a Pi session that names `ann` types a third rule, its reading held | `memories stored: 2  waiting: 2 (Pi)` | | | | | | as README line 878 to 879 says: the count holds what waits under a name |
| Y05 | the answer released, 6 s later | `memories stored: 3  waiting: none` | 3, `"kept_for_one_person":1` | | | | | for |
| Z01 | one rule typed and stored | 1 | 1 | `1 memory of $W.` | `- Memories: 1` | | `"records":1,"revisions":1`, 1 line `live` | for |
| Z02 | its correction typed (`… prefix kw83.`), which the scripted reader names as replacing the rule | 1 | 1 | `1 memory`, the correction | `- Memories: 1` | | `"records":1,"revisions":2`, 1 line `corrected`, 1 `live` | **for**: a typed correction leaves every count at 1, and the file marks the earlier text |
| Z03 | a rejected approach with `Expires at` in 2023 seeded into the project | 2 | 2 | `1 memory of $W.` and the prototype's line: `1 rejected approach is past its expiry and not listed; its text stays in the store: mem_e76ff63c7e9c7fb9ab2dffb332298ab4.` | `- Memories: 1` | | `"records":2,"revisions":3`, 2 lines `live` | against, as X03; with the prototype the difference of 2 and 1 is named, with the id |
| Z04 | `workspace erase-record --workspace any --directory $W --key mem_e76ff63c… --operator opr-h439`, the id taken from that line: `{"joined":[],"state":"done"}`, exit 0 | 1 | 1 | `1 memory of $W.`, no line of an expiry | `- Memories: 1` | | `"records":1,"revisions":2`, `"erased":1` | **for**: the erase reached the expired text (its made-up word in 0 files under the data root), and the shell and the harness agree again |

A first try of Y waited 60 s for a notice behind each mark, which Pi's RPC mode does not send in the form that the rig read (`out/roads5-first-try.log`); the marks themselves took effect both times, as the looks behind them show. That is the rig's.

**What the three parts say together.** Eleven kinds of event were made, most of them twice or on two roads: a put, a correction, a retirement, an expiry, an erase, a delete, an archive, a move of the folder, a drop of what waits, a stale mark and a reject. For a put, a correction (seeded and typed), a retirement, an erase, a delete, a drop of what waits, a stale mark and a reject, each line that an operator or a person has either followed the event or says in its own words why it did not (retired, stale, hidden, erased), and a published sentence covers the difference. For an expiry no line of the shell follows and no sentence covers it. For an archive `show` and the export say it and the list does not. For a move of the folder the documents' words held, where the store kept the path. A rebuild of the search files was not reachable on an installed build.

**Limits.** As part 2: one host, each script once, the fixture daemon and debug programs, Pi alone, a scripted model.

**Added at 14:10 UTC: the list behind the delete of a session (`rig/roads7.ts`, `out/roads7.log`, once).**

| Record | Event | The list's line | For O3.1 |
| --- | --- | --- | --- |
| W01 | one rule typed in Pi and stored, the session closed | `$W  directory: here  memories stored: 1  waiting: none` | |
| W02 | the daemon sent `session.delete` for the project's one session, as a harness sends it behind a deleted session (the rig sent it; no person's road ran): `{"deleted_rows":9,"ok":true}` | `project:7e349120…  (no path is kept for it)  memories stored: 1  waiting: none` | for: the path went with the session's rows, and the memory stayed, as the README says of `/eidnara-forget`; the line that is left names the project by digits alone (the finding on the join) |
| W03 | `workspace delete-memory` of the project: `done`, exit 0 | `This data root holds memory for no project.` | **for**: behind both deletes no line, no path and no count stands. This also answers R12 of part 2: the line of a project without memory stays for as long as its sessions' rows stand |
