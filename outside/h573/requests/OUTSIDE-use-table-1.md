OUTSIDE use: table 1, "the file I listed": step by answer for the kept copy of a listed project file, persons p1 to p3 (seat h573, for O3.5)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h573 (use, usability; for the source's statement O3.5). Build: `origin/main` at `e3c773141c3a555ed2e1fc34af4bdb7dab2ce98f`, installed by the README's Install block on x86_64 (`uname -m`); the payload's eight locked inputs came from the host tarball of the release `eidnara-2026.12.29` on GitHub, 8 of 8 by the lock's sums, and not by `bun run inputs:fetch`, which a person who follows the README would run. Bun 1.3.14, Node.js 24.24.0 of `/opt/node/line-24`, Pi 1.10.0, OpenCode 1.19.6. A scripted model of my own behind a proxy on this machine; no real model was asked. Each person is a `HOME` of its own with the documents' default places. Clock: where a row says "days on", the daemon alone ran under a moved clock (`rig/clockshim.c`, `LD_PRELOAD`); the host's clock stayed. Counts are `grep -a -o -F` occurrences by `rig/scan.sh` over the person's data root, harness directories, configuration and temporary directory; rows of the Kernel by `rig/evidence.ts` on a copy of its file. One run a row unless it says otherwise. Records and rig: `~/research/outside/h573/` and the branch `eid-outside/eid-1/outside-h573-usability`.

The README's paragraph under test (Configuration, line 2619): "Where `source_capture.enabled` or `memory_reviewer.enabled` is on together with `memory.enabled`, Eidnara also keeps the exact text of each listed file of at most 64 KiB in which it recognizes no secret, however old, but not from a session that names its person. That copy ends when a later composition finds the file gone, off the list, or with a newer text that it stores in its place, but not where a memory cites it. ... Its bytes can lie on the disk for some weeks more, as those of a deleted session can. Turning the switch off removes none: to remove them, empty the list while it and `memory.enabled` are on, start the harness anew, send a message in a new session of the project that names no person, and turn it off once that message is answered. The removal runs in the background and is left out where Eidnara is busy, so a second new session with a message, ahead of turning it off, makes it surer."

Verdict words: **holds** (the run bears the sentence out), **stops** (the path gives the person no next step or no sign), **misleads** (a sentence says other than the run), **wastes** (a step that does nothing).

### A. Person p1, Pi, one project, three listed files, a standard installation

| # | what I did | what I saw | verdict |
|---|---|---|---|
| A1 | first session of the installation, "Hello." and one typed rule | notice "This request went out without the project's memory: Eidnara's daemon is not up yet."; 2 requests, 0 `<project-docs>` blocks, 0 objects of the files; the rule's memory reads `"citation":"descriptor_not_found"` | stops: the session that starts the daemon gets no listed file and stores none for its whole life, and the notice speaks of memory alone (seat h457 found the same for messages) |
| A2 | second session, "Hello." | block with the 3 files; 3 objects under `eidnara/context/kernel/artifacts/objects`, each named by `sha256sum` of the file as it stands in the project; 3 live rows, `class=canonical`, no `retain_until` | holds ("keeps the exact text") |
| A3 | 11 places a person can look (6 commands, 2 in-session commands, the agent's search, 2 logs) | 0 lines that name a kept file | stops (finding `no-surface-shows-a-kept-listed-file`) |
| A4 | the agent's `eidnara_search` with the file's own sentence | 1 result, a typed memory at `score=0.13`; the file is not found | misleads: "for later lookups" (finding `for-later-lookups-names-no-reader`) |
| A5 | file 1 deleted, file 2 edited, file 3 off the list; a new Pi, a new session, "Hello." | block holds the edited file alone; the 3 rows `ended=20/21/22` in that minute; the new text has a live row | holds ("that copy ends") |
| A6 | scans at 0 s, 115 s, behind `eidnara daemon restart` + 45 s | the 3 objects stand (1 occurrence each) | holds ("can lie on the disk") |
| A7 | all 4 sessions deleted in Pi and forgotten (`/eidnara-forget`, `yes`), scans right behind the fourth and 50 s later | Memory Store: the files' words 4, 2, 2, 1 before, 0 after; 2 objects of a session's own message and tool result gone at the first scan, at most 75 s behind their session's delete (row E8 times it: 0.2 s); the 3 objects of the ended files stand | misleads: "as those of a deleted session can"; a deleted session's texts do not lie for weeks |
| A8 | daemon 13 days on, 80 s | the 3 objects stand (13 d 21 min behind the end) | |
| A9 | daemon 14 days on, 80 s | `zarnwick none`, `zarnholt none`, `zarnmere none`; the live file's object stands; each ended file's digest 4 times in `kernel.sqlite` | "some weeks" is 14 days and a running daemon (finding `listed-file-bytes-stay-14-days`); a second person brackets it: the object stands 14 days less 7 min 53 s behind the end and is gone 14 days and 2 to 3 min behind it |

### B. Person p2, Pi, two projects with the same `ARCHITECTURE.md` bytes (a clone), the default list

| # | what I did | what I saw | verdict |
|---|---|---|---|
| B1 | a session with a message in each project | 1 object, 2 live rows for the one digest | holds (O3.5: a row a holder) |
| B2 | the recipe to the letter in `shop`: list emptied, 2 new sessions with a message, switch off | `shop`'s 2 rows ended; `shop2`'s row `ended=live`; the object stands | holds for the twin; stops for the person (below) |
| B3 | switch off, list empty: 2 new sessions with a message in `shop2` | row of `shop2` `ended=live` | holds ("Turning the switch off removes none"); it is the recipe's own last step that closes the road for every other project |
| B4 | `workspace delete-memory --directory .../shop2` (a second run on person p5, one project) | `{"joined":[],"state":"done"}`, exit 0; 40 s later the row `ended=live`, the object stands; neither the command's line nor the README's "A delete does not reach" names a listed file's copy | stops, 2 runs |
| B5 | daemon 15 days on | `shop`'s un-twinned `STRUCTURE.md` object gone; the `ARCHITECTURE.md` object stands, held by `shop2` | holds for the twin; the person who did the recipe still has the bytes past day 14 |
| B6 | switch on again, list empty, 1 new session with a message in `shop2` (clock 15 days on) | row of `shop2` ended | the way out, which the README's "of the project" does not give |
| B7 | daemon 30 days on | the object gone; Memory Store still holds the file's sentence 2 and 1 times in the two sessions that were given it | holds (the sentence before the recipe says the sessions keep it) |

### C. Person p3, Pi, ranked search set up by the repository's test-only admission records (no documented road), two projects

| # | what I did | what I saw | verdict |
|---|---|---|---|
| C1 | first session (the daemon was started by hand before), "Hello." | block with the file at the first session; the file's text in the search family (`lexical.*`, `payloads.bytes`), its digest in `occurrences`; a pin `source_hold` of `search-projection` on the Kernel row | |
| C2 | the agent's `eidnara_search` with the file's own sentence | "the fused ranking matched no current memory decisions. No results found" | misleads, as A4 |
| C3 | file deleted, list emptied, new session with a message; 75 s and 5 min later, no restart (p6: 60 s later) | row ended, `pins=1 held=1`; `payloads.bytes 1 rows` holds the whole ended file; the lexical tables have let it go | stops: nothing of the recipe brings a rebuild (finding `ranked-search-keeps-an-ended-listed-file-until-a-rebuild`), 2 runs |
| C4 | `eidnara daemon restart` (a second run on person p6: `eidnara-host search rebuild`, `current` 5 s later) | the daemon rebuilds (`rebuild-search-projection-1`, `CatchUpHoldLost`; on p6 `OperatorRequest`); the rebuilt family: the text in no cell; the digest in `retirement_dispositions.artifact_digest` alone; the pin released | holds (O3.5: deletion followed by a rebuild), 2 runs |
| C5 | daemon 14 days on | the object gone 14 d 2 min behind the pin's release; the second project's file, whose pin that start released, stands | the 14 days count from the later of the end and the release of the hold |
| C6 | the checkout of a second project removed from the disk with its copy live | `eidnara projects`: `directory: gone  memories stored: 0  waiting: none`; the recipe in the other project leaves its row live | stops |
| C7 | an empty directory made at the old path, 1 new session with a message in it | the row ended | the way out; the README gives this trick for `erase-record` alone |

Sections D to G, the statement clause by clause, the sentences that a run contradicts and what a pass leaves unestablished stand in `OUTSIDE-use-table-2.md`.
