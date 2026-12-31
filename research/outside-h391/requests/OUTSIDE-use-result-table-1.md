OUTSIDE use: result table, part 1: the path to the list, the ways of naming, and what stood between two sessions

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h391 (use, usability; for the source's statement O3.2). Target: the project files that a user's message named and the agent then opened, of which the product keeps a path and no text and which a later session is given "while the file exists" (README, "What it does", first item), with the lines for changed documents beside it. Build: the default branch's tip `74b2e19ffc` (read 01:47 UTC on 31 December), host x86_64 (`uname -m`), 96 cores, Bun 1.3.14, Node 24.24.0 first on the path. Unless a row says "installed", a row is from a real Pi 1.10.0 in RPC mode with the built plugin over the repository's `direct_host_fixture` (the tip's daemon library, debug), with a scripted model behind the repository's mock provider; the model's tool calls are given beside the prompt and never inside it. The rig, every record and these requests stand on `eid-outside/eid-1/outside-h391-usability` under `research/outside-h391/` (no pull request). Part 2 holds what is kept, the sight and the ways out, who else is given a path, the installed build, each sentence held against a run, and what is for and against the statement.

**A. The path, as the README gives it (part 1 of the bet).** From an open Pi in the project's root to a later session that is given the path:

| Step | What the person does | Typed lines | What says that it worked |
| --- | --- | --- | --- |
| 1 | types a sentence that holds the file's path from the root | 1 | nothing |
| 2 | (the agent opens the file with `read`, or names it in a `bash` command) | 0 | the agent's answer, which says nothing of memory |
| 3 | waits for "saved in the background" | 0 | nothing: 0 notices in 36 of 36 first sessions of the walk of the ways. The wait itself is short: with Pi closed at once behind the answer (under one second from the typed line) and a new session opened at once, the record stood and the line was given in 10 of 10 projects (`records/quick/quick.json`) |
| 4 | opens a new session of the project | 1 | nothing: the list is in the model's first request and on no screen |
| 5 | asks the agent what its memory lists | 1 | the model's answer (not run: the model here is a script) |

Three typed lines and no screen of the product at any step. The stops, each a place where the README does not say what is needed: (1) what "named" takes (a dot or a slash, the spelling of the agent's call, the message that the agent answers; the finding on the ways); (2) no sign that a file was recorded; (3) no sight of the list (0 of 4 surfaces; the finding on the sight); (4) how many are given and which (7 of 8; the finding on the bound); (5) what the list hangs on (a summarizer model at its provider's own address, `memory.auto_capture`; the finding on the installed build); (6) what the second element is (the finding on changed documents). On an installed build the path did not reach step 4's result at all in this cell (part 2, table I).

**B. The ways of naming (part 2 of the bet).** 36 ways, each in a project of its own, two runs equal in every count and path. The 36 rows stand in `OUTSIDE-use-a-file-named-as-people-name-it-gets-no-line.md`. In sum:

| | Ways | Cases |
| --- | --- | --- |
| A line in the next session | 19 | 01 to 06, 08, 12, 15, 16, 21, 27, 28, 29 (7 of 9 files), 30, 32 to 35 |
| No line, and the README's sentence says so | 11 | 10, 11, 13, 17, 18, 19, 22, 23, 24, 26, 31 |
| No line, and the README's own words hold the case | 2 | 09 (`Makefile`), 14 (17 parts, 33 bytes) |
| No line, and the README misleads or is silent | 4 | 20 (named one message earlier), 07 and 36 (another spelling than the agent's), 25 (a link to a file of the project) |

The README's two bounds of recording held (`records/many/many.json`): twelve files named in one message and read by twelve calls of one answer of the model left 8 records (the first eight) and 4 files unrecorded; seventy files named over nine messages of one session left 64 records and 6 unrecorded. Of the 64 a later session was given 7.

Three more ways, each twice (`records/ways-more/`, `records/ways-more-run2/`), on what a path may hold: a file whose name has the form of an AWS access key id ("Read keys/AKIA….txt and tell me its date.", the agent's `read`) gave no line, 2 of 2, which is the one guard on the metadata that I found: the recorder passes over a path that the store's scan for secrets would rewrite (`is_stored_as_written`). A name that looks like a token and has no form that the scan knows, and `secrets/prod-passwords.txt`, gave their lines, as `.env.local` did in case 30. No record of mine holds the two made-up names whole; the rig builds them from two parts.

The order of the lines (`records/twice/`, twice): a file that two sessions used stands first, "src/a.rs (the agent used it in 2 earlier sessions, …)", then the one used last by one session, then the other; a session's own uses count for nothing in its own block.

**C. What stood between two sessions (part 3 of the bet).** One project, eight files, each named and read once in a first session. A row is one file in one new session; "given" is the line of that session's first request, cut to its last clause; "opened" is what the scripted agent's `read` of that path answered in the same session. The commits carry made-up committer times (November 2026 for the first, January 2027 for the later ones) so that the minutes can be told apart; no clock was changed. Two runs, equal but for the one minute that is the hour of the run (`records/between/between.json`, `records/between-run2/between.json`).

| What stood between | Given | Opened | Right or wrong |
| --- | --- | --- | --- |
| nothing (eight files, the first new session) | 7 lines, each "last changed 2026-11-02T09:15Z"; `docs/same.md`, named first, has none | 7 of 7 the file's text | 7 right; 1 file that stands is not given, with no word |
| the text changed on disk, not committed (modification time 2026-12-22T12:40Z) | "last changed 2026-12-22T12:40Z on disk" | the second text | right |
| the text changed and committed (committer time 2027-01-05T10:20Z) | "last changed 2027-01-05T10:20Z" | the second text | right |
| the text as committed, the modification time alone moved three days ahead | "last changed 2026-11-02T09:15Z" | the first text | right: the commit's time, not the touch |
| removed from disk | no line | "ENOENT: no such file or directory" | right |
| moved by `git mv` and committed | no line under the old name; the new name comes in as a changed document, `docs/renamed-to.md (changed 2027-01-06)` | "ENOENT" under the old name | right by the rule; the file's use is forgotten |
| mode 000 | "last changed 2026-12-31T02:10Z on disk" | "EACCES: permission denied" | **wrong for its reader**: a path is given that cannot be opened |
| replaced by a link to a file outside the project | no line | (Pi's `read` follows the link and answers the outside file's text) | right |
| replaced by a folder of the same name | no line | "EISDIR: illegal operation on a directory, read" | right |
| the removed file written again with its first text (modification time 2026-12-24T14:00Z) | the line is back, "last changed 2026-11-02T09:15Z" | the first text | right: "again when it is back" |
| mode 644 again | "last changed 2026-11-02T09:15Z" | the text | right |
| the folder a file again, with a second text, not committed | "last changed 2026-12-23T13:50Z on disk" | the second text | right |
| another branch checked out, on which one file has a second text (2027-01-07T15:10Z) and one is removed | the first: "last changed 2027-01-07T15:10Z"; the second: no line | the second text | right |
| back on `main` | the lines of before | the texts of `main` | right |
| the third text of one file, committed (2027-01-09T17:30Z) | "last changed 2027-01-09T17:30Z" | the third text | right |

In all, over the seven new sessions of one run: 35 lines given, 34 of them for a file that the agent could open and whose text it then got as it stood, 1 for a file that could not be opened; 0 lines for a file that was gone, moved, a link or a folder at that moment (17 of 17 such file-sessions); and 4 sessions of 7 in which a file that stood, `docs/same.md`, had no line, because the other lines, and from the second session on two changed documents, filled the room.

**D. A session that stays open, a daemon that starts anew, a session opened again** (`records/between/open-session.json`). A session was given five lines; then two of those files were removed and a third was committed with a new text, with the session open.

| Request of the open session | Lines | What they say |
| --- | --- | --- |
| turns 1 to 4 behind the change | 4 | the two removed files are gone from the first request on; the committed one reads "last changed 2027-01-09T17:30Z"; `docs/same.md`, left out before, has come in |
| turn 1 behind a restart of the daemon | no block at all (0 bytes), no notice | the first request behind a daemon's start goes without memory; the restart's own behaviour is other seats' ground (h163, h176), and I name it only because the list goes with it |
| turns 2 to 6 behind the restart (four seconds apart) | 4 | as before |
| the same session opened again in a new Pi, 2 turns | 4 | as before |

So the look at the files is taken at each composition of the block, also in a session that is open: 4 of 4 turns followed the change at once.

What an open session does not follow is a change of a listed file's text alone (`records/open/open.json`, twice, equal). A session was given three lines, each "last changed 2026-11-02T09:15Z". Then `src/a.rs` got a second text, committed (2027-01-05T10:20Z), with nothing else changed: the line read "last changed 2026-11-02T09:15Z" in the next three requests, in the request in which the agent opened the file and got the second text, in the one behind it, and in the one behind a third text on disk, 6 of 6. Only when another listed file was removed was the block made anew, and the line then read "… on disk" with the minute of the third text. So in a session that stays open the time on a line is that of the block's making and not that of the file as it is; the text that the agent reads is always the file's own. `docs/host-wire-protocol.md`, 7.9, says so for an engineer ("as the composing pass reads it"); the note to the model says "A line here ends with when the file last changed" and has the model order a statement and a file by these times.

**E. How many of eight are given** (`records/budget/budget.json`; the whole table stands in `OUTSIDE-use-eight-files-named-seven-given.md`): at the default budget 7 of 8 for paths of 9 bytes and 5 of 8 for paths of 84 bytes; 6, 5 and 5 with one, two and three changed documents; 0 of 8 and no block at a budget of 500 or 1000; 8 of 8 from a budget of 6000 on.

**Limits of this part.** One build (debug), one host. The fixture daemon's consent to capture stands as the repository's end-to-end tests have it, and it has no summarizer model, so no statement of the user stood in any block beside the lines. RPC mode: what Pi's terminal adds to a typed line (an attached `@file`) is not in these messages. A scripted model: whether a real model opens a listed file before it relies on what it remembers is not measured. The walk of the ways twice, of the changes twice (and once more with real commit times, `records/between-run0/`, in which every change fell into one minute), the bounds and the budget twice.
