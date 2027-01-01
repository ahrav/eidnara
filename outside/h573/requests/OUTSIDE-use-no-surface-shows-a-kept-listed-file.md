OUTSIDE use: no surface says that a copy of a listed file is kept, which files, for which project, or that it has ended; the README's removal recipe has no result a person can see

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h573 (use, usability; for the source's statement O3.5), build `e3c773141c3a555ed2e1fc34af4bdb7dab2ce98f` by the README's Install block, Pi 1.10.0, a scripted model of my own. Person `p1`, project `shop`, `"source_capture": {"enabled": true}` and three listed files (`ARCHITECTURE.md`, `STRUCTURE.md`, `NOTES.md`) in the user file.

**The README's sentence (Configuration).** "Turning the switch off removes none: to remove them, empty the list while it and `memory.enabled` are on, start the harness anew, send a message in a new session of the project that names no person, and turn it off once that message is answered. The removal runs in the background and is left out where Eidnara is busy, so a second new session with a message, ahead of turning it off, makes it surer."

"Makes it surer" tells the person that the removal can fail to happen, and no sentence says how to see whether it happened.

**What I did.** With the three copies stored (three objects under `eidnara/context/kernel/artifacts/objects/`, three live rows in the Kernel), I ran every command that the README names for looking, as the person, and kept each whole output (`out/surfaces/p1-after-s2/`); then the same behind the end of all three copies.

| surface | lines that name a listed file, a document, a source or a copy |
|---|---|
| `eidnara daemon status` (19 lines) | 0 (two lines on the capture queue of messages: "Capture outcomes: ... stored 6") |
| `eidnara daemon doctor` (20 lines) | 0 (the same two) |
| `eidnara doctor --harness pi` (43 lines) | 0; it says of pasted blocks "no new one is kept" and nothing of `source_capture.enabled`, which is on |
| `eidnara projects` | `.../p1/work/shop  directory: here  memories stored: 1  waiting: none` |
| `eidnara-host workspace show --workspace any --directory .../shop` | `{"memories":1,"kept_for_one_person":0,"state":"open","root":"..."}` |
| `eidnara-host search status` | `"reason":"no_manifest"` |
| `/eidnara-status` in the session that was given the block | 0; "Capture is on: Eidnara takes in what you say in this session for memory." |
| `/eidnara-memory-mark list` | the one memory |
| the agent's `eidnara_search` for the file's own sentence ("zarnwick gateway owns every write to the ledger") | 1 result, the typed memory at `score=0.13`; the file is not found, though the README says the switch "stores ... the project documents for later lookups" |
| the daemon's log `eidnara.log` (37 lines) | 0 of a document; 2 of "source capture memory decisions" |
| the Pi plugin's log (268 lines) | 0 |

Eleven places, 0 lines that say a copy of a listed file is kept. Behind the end the same commands read the same: on person `p2`, behind the recipe done to the letter in one of two projects (`out/surfaces/p2-after-recipe/`), `eidnara projects` reads `memories stored: 0  waiting: none` for both projects, one with its copies ended and one with its copy live; nothing tells that a copy ended, and nothing would tell that one did not. A direct comparison on person `p5`: the six commands run with the copy live and again behind the recipe that ended it (`out/surfaces/p5-copy-live/`, `p5-copy-ended/`), times masked: `daemon status` 0 differing lines, `daemon doctor` 0, `projects` 0, `workspace show` 0, `doctor --harness pi` 2 (the size and the last line of the plugin's log), `search status` 2 (`"tip":211` against `"tip":216`). The one trace of the end is that the store's commit number went up by five. The one way I found to see either is not in the README: `ls ~/.local/share/eidnara/context/kernel/artifacts/objects/*/` and a `grep -a` for the file's words, or the object's name, which is the SHA-256 of the file (`sha256sum ARCHITECTURE.md` gives `d9865829...`, and the object is `objects/d9/865829...`).

**Where the path stops.** At the recipe's last step, "turn it off once that message is answered": the person is asked to turn the switch off at the moment at which a removal "that is left out where Eidnara is busy" may not have run, and behind the switch nothing is removed any more ("Turning the switch off removes none"). Without a sign, the careful person cannot know whether to turn it off.

**What I would change.** The smallest thing that gives the recipe a result: one line where the project is already listed, for example in `eidnara projects` beside "memories stored: 1", "listed files kept: 3", and 0 once they ended; or one sentence in the README that names the place to look ("a kept file is one object under `eidnara/context/kernel/artifacts/objects`, named by the file's SHA-256; `sha256sum FILE` gives the name"). The second costs no code, and it is true at this commit.

**Limits.** One person, one project, Pi alone; OpenCode's surfaces not run. The counts are of lines that match `zarn|ARCHITECTURE|STRUCTURE|NOTES\.md|document|project.docs|source|captur|evidence|artifact` without regard to case. Records: `~/research/outside/h573/out/surfaces/`, `out/walk-p1-s3-search.txt`, `out/walk-p1-s4-ends.txt`.
