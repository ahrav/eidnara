OUTSIDE use: what was typed while capture was off is read for memory on the new machine once its Pi session goes on there

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h212 (use, ergonomics), 28 December 2026, build of the default branch at `7622ca9cf` made and installed by the README's Install steps, Pi 1.10.0, Node.js 24.24.0, x86_64, a scripted model behind the seat's proxy, made-up text. One run, each cell once, Pi alone.

**What the README says.** Lines 1402 and 1412, on `memory.auto_capture`: "What is said while it is off is not read later either: once capture is on again, each session is read from the last change of your file on." and "So to keep an evening out of memory, turn capture off in your own file."

**The evening, on the old machine.** `"memory": { "auto_capture": false }` in the user file. In `~/work/tidewatch` (34 memories) I typed "Never deploy tidewatch on a Friday." and "Keep the tidewatch pager rota in the file ROTA.md." The proxy saw 2 conversation requests and 0 capture requests; `/eidnara-status` said "Automatic capture is off: it takes nothing from what you say in this session now." and still `memories 34`. So far as promised.

**The same session on the new machine**, whose own user file has capture on (it is a fresh install). Pi's session file was carried over, as a person carries `~/.pi/agent/sessions`. Three cells:

| The new machine's store | The project's path | The act | Capture request behind my first typed message | Outcome |
|---|---|---|---|---|
| a copy of the old `context` taken before the evening | another path (`~/src/tidewatch`) | `pi --fork <the evening's session file>`, one question | 1 request with 6 messages, the Friday sentence among them (`runs/152`) | `memories 34` became `36`; "block: User stated: Never deploy tidewatch on a Friday." and "... pager rota in the file ROTA.md." (`shots/nE-fE-list-friday.txt`, `nE-fE-list-rota.txt`) |
| a copy of the old `context` taken behind the evening (the old file still said off) | another path | the same fork, one question | 1 request with 2 messages, the question and its answer alone | `memories 0`; neither sentence stored (`shots/nE2-status.txt`) |
| fresh: no copy of the old store at all | the same path as on the old machine | `pi --session <the evening's session file>`, which opens it as `pi -c` or `/resume` would, one question | 1 request with 6 messages, the Friday sentence among them (`runs/156`) | "2 memories of .../work/tidewatch, page 1 of 1": the two sentences of the evening, each "block: User stated: ..." (`shots/nE5-list.txt`) |

No notice came in any cell. In two of three the evening that the person had kept out of memory is in the new machine's memory, sent to the model from there, and given to every later session of the project.

**Why.** The no is kept as one mark in the daemon's store (`docs/DECISIONS.md`, near line 735: "The daemon's store holds it as one mark, in a row of its own"; a mark in each session "was tried and is gone"). A store that does not hold that mark, a fresh one or a copy taken earlier, knows nothing of it, and Pi's adapter offers a session that goes on with its entries of the last 48 hours (`packages/pi-plugin/src/index.ts`, near line 1795). Pi's sessions lie under Pi's own directory and not under the data home, so they outlive a change of store: on a new machine, and on one machine under another `XDG_DATA_HOME` (README lines 208 to 209: "Pi keeps using its own paths for sessions and sign-in"; that case I did not run).

**Where the documents stand.** The README names the same effect for two other roads: a harness started with `"enabled": false` ("once it is back it can read what was said there in the last 48 hours", lines 1411 to 1412) and a way back to an earlier release ("it can read for memory what was said there while `memory.auto_capture` was off: the messages of the last 48 hours", lines 419 to 421). It does not name it for another machine or another data home, and the steps "To take the memory to another machine" say nothing of sessions that are opened there.

**Counts.** Sentences typed with capture off: 2. Stored as rules on the new machine: 2 of 2 with a store copied before the evening (fork), 2 of 2 with a fresh store at the same path (continue), 0 of 2 with a store copied behind the evening. Notices: 0 of 3.

**Limits.** A scripted model that states each scripted sentence it is shown. The session was minutes old; 48 hours is the bound the README and the code give, not run here. OpenCode was not walked: its sessions lie under the data home.

**What I would change.** (a) The smallest: in the README's two sentences on keeping an evening out, and in the steps for another machine, say that the no holds in the store that saw it, and that a Pi session of the last 48 hours which is opened under another store (a new machine, another `XDG_DATA_HOME`, a store put back from an older copy) is read there; the cure is to begin a new session, or to turn capture off there first, as the README already says for the way back to an earlier release. (b) Larger, and the owner's call since a per-session mark was tried and withdrawn: have Pi's adapter write into the session file that a stretch was typed under a no, so that a daemon that has no mark of its own passes over it.

Files: `~/research/outside/shots/oE-status0.txt`, `oE-e1.txt`, `oE-e2.txt`, `oE-status1.txt` (the old machine's evening), `nE-fE-status0.txt`, `nE-fE-status1.txt`, `nE-fE-list-friday.txt`, `nE-fE-list-rota.txt`, `nE2-status.txt`, `nE2-list.txt`, `nE5-open.txt`, `nE5-status.txt`, `nE5-list.txt`, `runs/152-new-capture-requests-behind-the-fork-of-the-evening.jsonl`, `runs/156-new-capture-requests-continue-evening-at-same-path-fresh-store.jsonl`, `shots/typed.log` from 20:45 UTC.
