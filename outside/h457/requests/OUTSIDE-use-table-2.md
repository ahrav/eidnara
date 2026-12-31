OUTSIDE use: table 2, Pi sessions with source capture step by answer (a session's delete, a cited message, the same message in two projects, and the 30 days behind a moved clock)

## What I need

Nothing. This is an outside seat's result table for the lead (part 2 of 2; part 1 is `OUTSIDE-use-table-1.md`).

## What I have

Seat h457 (use, usability; statement O3.5). Build as in table 1 (`a0b06f5f818c57633a6afdde93d02b7b5226b084`, README install, x86_64). Pi 1.10.0 from npm, `eidnara setup --harness pi`, `"source_capture": {"enabled": true}` in the user file. The model is a scripted one on this host (seat h303's rig, taken from `origin/eid-outside/eid-1/outside-h303-ergonomics:outside/h303/rig/`, with its paths changed): it answers as Amazon Bedrock behind a proxy, names as a memory each typed sentence that holds a word of the form `qvxNNzed`, and answers "Noted." to a message. Persons: `p1` with ranked search set up (test-only admission records), `p2` and `p3` standard installations; each a HOME of its own. Projects `shop` and `depot` (two Git checkouts). Transcripts `~/research/outside/h457/rec/p1.transcript`, `p2.transcript`, `p3.transcript`; the sessions' records in `rec/p1-sessions/` and beside; on the branch `eid-outside/eid-1/outside-h457-usability` under `outside/h457/rec/`. One run a row.

"Object" is a file under `eidnara/context/kernel/artifacts/objects/`, whose name is the SHA-256 of its bytes; a typed message that source capture stored is one object. "Rows" are the Kernel's evidence rows for an object, read with `outside/h457/rig/evidence.ts` on a copy of the store.

**E. A session's delete and a memory's erase, ranked search set up (p1).**

| Step | What | Answer, word for word | Count |
| --- | --- | --- | --- |
| p01 | first session of the HOME (talk-a, `shop`), two marked sentences typed within 1 s | Pi: "This request went out without the project's memory: Eidnara's daemon is not up yet."; 2 memories | 0 of 3 messages stored as objects; both memories' records read `"citation":"descriptor_not_found"` |
| p02 | talk-b in `depot`, the first sentence again | 1 memory, `"citation":"cited"` | 1 object for the sentence |
| p05, p06 | talk-c in `shop` (sentences `qvx03zed`, `qvx04zed`), talk-d in `depot` (`qvx03zed` again) | 3 memories, each `cited` | the `qvx03zed` message: 1 object, 2 rows (two projects) |
| p07, p08 | `install-search-admission`; status | `installed`; 9 s later `current`, `admitted` | |
| p10 | talk-c deleted in Pi (`/resume`, Ctrl+D, confirm), `/eidnara-forget`, `yes` | "Eidnara: Deleted Session  Deleted: 1. <the session's file>" | |
| p11 | scan | both cited messages stand, as the README says | `store.db`: `qvx04zed` 1 to 0 |
| p14 | talk-e in `shop`: a marked sentence (`qvx05zed`) and "Please look at the tovrik file with me later today." | 1 memory | the `tovrik` message: 1 object, 2 times in the search family's log |
| p17 | talk-e deleted the same way | "Deleted: 1. <file>" | |
| p18 | scan at 5, 45, 90, 150 s | `tovrik` in its object and in `search-families/.../search.sqlite-wal` | 1 + 4, four times |
| p19 | `search status` | `current`, `"cause":"Registration"`, `rebuilds.completed` 1 | no rebuild came by itself |
| p20 to p22 | `search rebuild`; scan at 13, 40, 75 s | `recorded`; `tovrik none` | 0; digest 4 in `kernel.sqlite`, 2 in the new family's log |
| p24, p25 | erase of the `qvx04zed` memory (its session deleted) by the road; scan | `pending` `search_projection`, `recorded`, `current`, `done`; `qvx04zed none` | 0; digest 4 in `kernel.sqlite`, 1 in the rebuilt family's log |
| p26, p27 | erase of `shop`'s `qvx03zed` memory by the road; scan | `done`; the message's object stands (for `depot`) | 1 object, `depot`'s record and memory stand |
| p28, p29 | tool mode: `depot`; `shop` | `depot`: Find names its memory, Read `content`; `shop`: `results: []`, `missing` | |

**F. The 30 days, ranked search set up (p1).** The daemon stopped and `serve` started by hand with a clock moved for that process alone (see the request `OUTSIDE-use-ranked-search-keeps-uncited-messages-past-30-days.md`).

| Step | Clock | What | Seen | Count |
| --- | --- | --- | --- | --- |
| p32 to p34 | 32 days | 262 s of a running daemon; the start rebuilt (`CatchUpHoldLost`) | `Hello.` and `Noted.` of the live sessions stand | 14 of 14 objects |
| p36, p37 | 32 days | `search rebuild`, 120 s | the same | 14 of 14 |
| p39 | 32 days | tool mode on `depot` | Find names both memories, each Read `content` | |
| p41, p42 | 46 days | a second start, 188 s | the same | 14 of 14 |
| p43 | 46 days | rows | `Hello.`: 2 of 4 rows `ended=live`, `retain_until=2027-01-30`, `pins=2 held=1`; the cited messages `ended=live` | |
| p44, p45 | 46 days | `search rebuild`, 45 s | `Hello.` rows `ended=live`, `held=1`, `last_release` at the rebuild's minute | |
| p46 to p48 | 46 days | `search disable`, 75 s | rows `ended=86 at=2027-02-15T18:00`; the objects of `Hello.` and `Noted.` gone | 12 objects |
| p51 to p53 | 46 days | tool mode; rows; the files | 3 memories found and read; 3 cited messages `ended=live`; each file holds its sentence | 3 of 3 |

**G. The same on a standard installation (p2, p3).**

| Step | Clock | What | Seen | Count |
| --- | --- | --- | --- | --- |
| q01 to q04 | the host's | a session that typed nothing started the daemon; talk-1 (`qvx06zed`, and a `brenlok` message no memory cites); talk-2 (a `snarvik` message no memory cites) | every message 1 object | |
| q06, q07 | the host's | talk-2 deleted, `/eidnara-forget`, `yes`; scan at 5, 45, 90 s | "Deleted: 1. <file>"; `snarvik none` | 0 from 5 s on; digest 21 in the Kernel's log |
| q10 to q12 | 32 days | 55 s of a running daemon | rows of `brenlok`, `Hello.`, `Noted.` `ended=25 at=2027-02-01T18:10`; objects of `Hello.` and `Noted.` gone; the `brenlok` object stands; the cited message `ended=live` | 6 to 4 objects |
| q13, q14 | 47 days | 60 s | the `brenlok` object gone; `brenlok` 1 time in `store.db` (the live session's stored history) | 3 objects |
| q15 to q18 | 76 days | 120 s | the cited message `ended=live`, its file holds the sentence; the Find names its memory and the Read answers `content` | 3 objects |
| t01, t02 | the host's | a fresh HOME (p3): "Hello." at once, a marked sentence 20 s later, an unmarked one 40 s later, all in the session that started the daemon | 3 of 3 messages have a row, the memory `cited` | |

**What the table says for the statement O3.5.**

- Expiry during citation: met. A cited message is live and read behind its deadline and behind the sweep that took its uncited neighbours: 3 of 3 at 46 days with ranked search, 1 of 1 at 32, 47 and 76 days without.
- The expiry of what nothing cites: met on a standard installation (rows ended within 55 s of the first pass behind the deadline; the file 14 days later); not met where ranked search stands (live at 32 and at 46 days through two starts and two rebuilds; ended within 75 s of `search disable`).
- Deletion followed by a rebuild: a deleted session's uncited message leaves a standard installation's disk within 5 s; with ranked search it stands until a rebuild, which no sentence of the section tells the person to make and which did not come in 150 s; 13 s behind `search rebuild` it was gone.
- Identical bytes under two grants, with a citation on each side: met (p26 to p29).
- A memory can commit with no citation where its session ends before the daemon is up for a second request (p01); for a session that goes on, the messages are stored (t02).

**Limits.** One run a row; one harness (Pi); a scripted model whose extractor keeps a marked sentence whole; the clock moved by a preload for a daemon started by hand, minutes of running at each date; nothing was typed under the moved clock; no memory review and no OpenCode session was run.

**H. Added 18:41 UTC: second runs and one look at the agent's search (person p4, ranked search set up; `p4.transcript`).**

| Step | Clock | What | Seen | Count |
| --- | --- | --- | --- | --- |
| u05 | the host's | a new session's agent calls `eidnara_search` with words of an uncited captured message ("krelvun file") | "Memory: the fused ranking matched no current memory decisions. [...] No results found for \"krelvun file\" in the memories of .../p4/work/shop." | the search tool serves no uncited message |
| u07 to u11 | the host's | a session with an uncited message (`vostrel`) deleted, `/eidnara-forget`, `yes`; scan at 5, 60, 120 s | "Deleted: 1. <file>"; the text in its object, in the family's `search.sqlite` and its log, and in the seed | 1 + 3 + 5 + 3, three times |
| u12, u13 | the host's | `search rebuild`; scan 15 s later | `recorded`; `vostrel none` | 0 |
| u15 to u17 | 32 days | 150 s of a running daemon | rows of the `krelvun` message and of `Hello.` `ended=live`, `retain_until=2027-01-30T18:30`, `pins=2 held=1`; the message in its object and 8 times in the family's `search.sqlite` | |
| u19 to u21 | 32 days | `search disable`; 75 s | `{"kind":"disabled",...}`; rows `ended=41 at=2027-02-01T18:38`; the message's object still stands (the 14 days), and the disabled family's `search.sqlite` holds it 8 times | |

The second runs repeat rows p17 to p22 (2 of 2 with ranked search) and rows p34, p43, p47 (live and held at 32 days, ended behind `search disable`). Row p48's "objects gone" holds for texts that a deleted session had held too; a message that a live session alone held keeps its file for the 14 days, as in row q11.
