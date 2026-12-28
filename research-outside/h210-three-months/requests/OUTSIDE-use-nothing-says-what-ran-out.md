OUTSIDE use: five things ran out while I was away, and no command, status, notice or log line of the product says so

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h210 (use, usability), bet "I have not touched this project for three months"; build `61e637ee4` installed by the README's steps, Pi 1.10.0, OpenCode 1.19.6, x86_64; the run is described in `OUTSIDE-use-gone-paths-given-as-current`. The task: "learn from the product what ran out while you were away, and what was lost for good."

**What ran out**, by a read-only look at the two stores before I left (the product's clock at 27 September, `runs/snap-d92-before-leaving.txt`) and after the first sessions of my return on 28 December (`runs/snap-d0-after-first-sessions.txt`, `runs/t2-what-ran-out.txt`):

| what | when I left | when I was back | the clock behind it | lost for good? |
|---|---|---|---|---|
| rejected approaches the agent had recorded | 5, found by search | 0 on every surface | 90 days, stated to the model alone | yes for the person: no list, search or read by id shows one (`OUTSIDE-use-rejected-approaches-lapse-unsaid`) |
| the stored text of my messages and of tool results (source capture on) | 150 live records | 89 retired within 41 s of the daemon's start (48 at 19:10:18, 37 at 19:10:23, 4 at 19:10:28, `harness capture retention expired`); 61 stay | 30 days (README: "the store of sources, which keeps it that long") | yes: the text behind 89 records can no longer be looked up |
| the record of which rules each session was given | 14 live serves | 0 of them; `eidnara review outcome` counts today's alone | 30 days | yes (`OUTSIDE-use-no-rule-age-no-last-given`) |
| messages waiting to be read | 74 (the status said 60 for Pi) | 0 waiting; 35 rules stored, dated today | 7 days stated, read at 92 | no, but turned into rules unasked (`OUTSIDE-use-waited-three-months-read-at-open`) |
| the to-do list of the Pi session | `Todos — 0/4 completed · 1 in progress · 3 pending` above the editor | `/todos`: `No todos yet.` | none | from view, yes; the typed line is still in the conversation |

**What the product said.** I asked every surface a returning person has, in this order, and searched each answer for a word of any of the five:

| typed | answer (the lines that could bear on it) | of the five |
|---|---|---|
| `eidnara daemon status` (daemon stopped) | `Daemon status: stopped (not_running)` | 0 |
| `eidnara doctor --harness pi` in the project | `Summary: PASS 9 / WARN 0 / FAIL 0`; `Last plugin log line: [2026-09-27T19:07:30.569Z] fact connection_let_go …` (the one date on the page, with no word that it is three months old) | 0 |
| `pi -c`, then `/eidnara-status` | `Counts: 0 history_segments · memories 90` … `Capture is on: Eidnara takes in what you say in this session for memory.` | 0 |
| `/todos` | `No todos yet.` | 0 (it does not say that there was one) |
| `opencode -s …` sidebar | `Memories 91, 1 by search alone` | 0 |
| `eidnara daemon status` (running) | `Capture queue: waiting 0, leased 0, retrying 0, paused 0, prepared 0` · `Capture outcomes: given up 0 that the store still holds; since the daemon started, stored 82, …` | 0 |
| `eidnara doctor --harness pi`, `--harness opencode` (daemon running) | `PASS 10 / WARN 0 / FAIL 0`, `PASS 11 / WARN 0 / FAIL 0` | 0 |
| `eidnara review status` | `MemoryReviewer store: ready`, counters at 0 | 0 |
| the daemon's log of the day (`.eidnara-coordination/eidnara.log`) | four start lines, then capture and pass lines; no line for the 89 sources, the 14 serves or the lapsed five | 0 |

Nine surfaces, five things, 0 mentions. The Kernel does write each expiry as a commit with a cause in words (`eidnara-kernel/harness-capture-expiry … harness capture retention expired`, `eidnara-kernel/use-outcome-expiry … use outcome retention expired`), so the facts are one read away from a status line.

**What I would change.** One paragraph, once, at the first session behind a gap of more than, say, seven days, in the terminal and in `/eidnara-status` and `eidnara doctor` until it is seen: `Last session here: Sep 27 (13 weeks ago). Since then: 5 rejected approaches lapsed, the stored text of 89 messages and tool results was retired (kept 30 days), the record of what earlier sessions were given was retired, 74 waiting messages were read and 35 rules stored.` Each clause can be counted from commits the Kernel already makes.

**Limits.** One run. The counts are of this project's fill; the stores were read with `sqlite3 -readonly`. h187 measured the 30 days of the source store and the seven-day notice on aged copies; this adds the return itself: what a person is told when all of it has run out at once.

Files on `eid-outside/eid-1/outside-h210-usability` under `research-outside/h210-three-months/`: `runs/t0-daemon-status-before-any-session.txt`, `runs/t0-doctor-pi-in-project.txt`, `runs/t2-daemon-status.txt`, `runs/t2-doctor-pi.txt`, `runs/t2-doctor-opencode.txt`, `runs/t2-daemon-log.txt`, `runs/t2-what-ran-out.txt`, `shots/t1-pi-old-status.txt`, `shots/t1-pi-old-todos.txt`.
