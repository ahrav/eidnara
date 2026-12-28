OUTSIDE use: a session three months old gives back its notes with no date, and Pi's to-do list is gone with the words "No todos yet."

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h210 (use, usability), bet "I have not touched this project for three months"; build `61e637ee4` installed by the README's steps, Pi 1.10.0, OpenCode 1.19.6, x86_64; the run is described in `OUTSIDE-use-gone-paths-given-as-current`.

**What I left open on 27 September** (the product's clock), in the Pi session: three notes written with `eidnara_note` (`Saved session note #3.`) and a to-do list of four written with `todowrite`, shown above the editor as `Todos — 0/4 completed · 1 in progress · 3 pending`. In the OpenCode session: a to-do list of three and one note. I closed the terminals without an exit and stopped the daemon.

**What came back on 28 December.**

| surface | typed | answer |
|---|---|---|
| Pi, the old session | `pi -c` | the conversation on the screen; no list above the editor |
| Pi, the old session | `/todos` | `No todos yet.` |
| Pi, the old session | `Show your notes.` (the scripted agent calls `eidnara_note` with `action: read`) | `## Session Notes` / `- **#3**: The release is planned for this Friday, 2 October.` / `- **#2**: Ask Mirela whether the golden file under fixtures/tides/golden covers leap seconds.` / `- **#1**: Harmonic table for station KLMAA is half converted; rows 1 to 400 are done in engine/tables/klm.csv.` / `To dismiss a stale note: eidnara_note(action="dismiss", note_id=N)` |
| Pi, a new session | `Show your notes.` | `## Notes` / `No session notes or conditional notes.` |
| OpenCode, the old session | `opencode -s ses_f1bb…` | the sidebar's `▼ Todo` with the three items as left: `[•] Port the fixture fixtures/tides/KLMAA.csv to the new export format` … (OpenCode's own list) |

Three things in it:

1. **The notes carry no day.** The tool's answer names "a stale note" and gives the agent nothing to tell one by: no date written, no age. Note #3 says "this Friday, 2 October" and is handed over on 28 December as it was written; notes #1 and #2 name `engine/tables/klm.csv` and `fixtures/tides/golden`, both gone from the tree. A to-do list of OpenCode's reads the same way. The product does know the gap and says it elsewhere in the same request: `<!-- +13w 1d -->` stands ahead of my first new message in both harnesses (default `temporal_awareness`), so an agent that reads the notes right after that mark can work the age out; one that reads them in a later turn, or behind a fold, has the notes alone.
2. **Pi's list is gone and the answer says there never was one.** `No todos yet.` (`packages/pi-plugin/src/tools/todo-view-pi.ts:299`). The typed line `Keep this to-do list: …` and the tool call are still in the session's conversation, and the request of my next turn carried them, so the agent may or may not pick the list up again; the person's view, the widget and `/todos`, shows nothing. Seat h196 walked the list across a reopened session; what this run adds is the return after months, where the list is the first thing a person looks for.
3. **A person cannot read or dismiss a note.** The README names no command for notes; the notes reach the person only through the agent (`Show your notes.` is my script's trigger, not a command of the product). To clear the three stale notes I would have to ask the agent three times, or once and trust it.

**What I would change.** (1) `eidnara_note`'s read prints the day each note was written and, behind a gap, its age: `- #3 (written Sep 27, 13 weeks ago): …`. The Memory Store's `notes` rows are stamped. (2) On resume Pi's list is rebuilt from the session's last `todowrite` result, or `/todos` says `This session had a list of 4 on Sep 27; it is not restored.` (3) A person's command for notes beside `/todos` (`/eidnara-notes`, `/eidnara-notes dismiss N`).

**Limits.** One run, one session a harness. The model is a script; I did not measure what a real model does with an undated note.

Files on `eid-outside/eid-1/outside-h210-usability` under `research-outside/h210-three-months/`: `shots/d92-p5-todo.txt`, `shots/t1-pi-old-open.txt`, `shots/t1-pi-old-todos.txt`, `runs/t1-pi-old-notes.txt`, `runs/t1-pi-new-notes.txt`, `shots/t1-oc-old-open.txt`, `runs/t1-pi-old-request.txt`.
