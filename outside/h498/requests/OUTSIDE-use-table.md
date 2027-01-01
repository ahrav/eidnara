OUTSIDE use: the result table of seat h498 ("off for a while, and what I deleted meanwhile"), each cell with its count against the source's statement O4.5

## What I need

Nothing. This is an outside seat's result table for the lead, filed ahead of the result note.

## What I have

Seat h498 (use, usability; O4.5: "a timeout, a mismatched version, a late reply, a source deletion and a restart each leave an explicit gap and no duplicate effect, and deleted content stays absent once the integration is enabled again"). Build: `origin/main` at `f8c23f1c8b2cf32543630809d4ba10b9f052c248`, built and installed by the README's Install block on x86_64 (`uname -m`); the payload's eight locked inputs came from the host tarball of the release `eidnara-2026.12.29` on GitHub, 8 of 8 by the lock's sums, and not by `bun run inputs:fetch`, by which a person who follows the README takes them. Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14. The model was a scripted peer on this host; each typed sentence with a word `qvxNNzed` is one rule to it. Five persons, each a HOME of its own: `p1`, `p2`, `p3` (Pi), `o1`, `o2` (OpenCode). Every step stands by its label in `~/research/outside/h498/rec/<person>.transcript`, and each request that the model was sent in `rec/peer-<person>/<label>.jsonl`; the same on the branch `eid-outside/eid-1/outside-h498-usability` under `outside/h498/`.

"Met" below says whether the cell kept the statement; "doc" says whether the documents state what I saw.

### 1. The off time by "Turning Eidnara off" (`"enabled": false`), and the return by an edit of the file

| Cell | What I did (label) | What I saw | Count | Met | Doc |
|---|---|---|---|---|---|
| typed while off, Pi | one sentence in a session from before, two in a new one (`a2-off`, `e1-off`); both opened again behind the return (`a3`, `e2`) | the capture requests offered the new message alone | 0 of 3 read, 0 memories | yes | yes |
| typed while off, OpenCode | one sentence, session went on behind the return (`y1-off`, `y2-on`) | `No memory of … has "qvx96".` | 0 of 1 | yes | yes |
| rules from before | four memories from two sessions (`a1`, `b1`) | each in the list once and in the block of `f1` | 4 once, 0 twice | yes | yes |
| a sentence that waited in a session that I kept | `d1`, read at the first opening behind the return | `User stated: The license file is kept at qvx25zed.` | 1 memory, once | yes | yes |
| what says that there was a gap | three Pi openings, one OpenCode start, `/eidnara-status`, `eidnara doctor`, the list | nothing; Pi's one notice names tools | 0 of 7 surfaces | no | yes ("no notice tells of that") |
| the same return from `memory.auto_capture` alone | `j1` | `Eidnara takes what you say into memory again. It was off, … Capture passes over what you said while it was off.` | 1 notice | yes | yes |
| `/eidnara-status` typed while off | `a2-off` | Pi has no such command then: the line went to the model, which answered `Noted.` | 1 line sent to the model | - | partly ("Pi loads none of its tools and commands") |

### 2. A source deleted while the integration was off, and the return

| Cell | What I did (label) | What I saw | Count | Met | Doc |
|---|---|---|---|---|---|
| Pi, session with two waiting sentences deleted in Pi while off | `c1`, `pi-delete-C-while-off`, `f1` | both sentences sent to the model 1.4 s behind the first opening and stored; in the block of the first request | 2 of 2 read, 2 memories | no | yes, in another section |
| Pi, the documents' way (`auto_capture` off in the edit that turns Eidnara on, `/eidnara-forget`, `auto_capture` on) | `g1` to `j1` | `ended by a delete of their session 6`; the kept session's sentence read at the next opening | 0 of 2 read; 1 of 1 kept sentence read once | yes | yes; four steps that "Turning Eidnara off" does not name |
| Pi, `/eidnara-forget` for sessions deleted while off | `forget-C`, `forget-G`, `forget-D`, `forget-B2` | each was listed; each was deleted when chosen; the session's own rows in `store.db`: 0 behind it, looked at for three of the four | 4 of 4 listed, 4 of 4 deleted | yes | yes |
| Pi, which memories came of the deleted session | `/eidnara-memory-mark list <session id>` (`m1`) | `No memory of … has "01a2cf39-9306-73f3-846c-002cb8cb556b".` | 0 of 2 found; no command lists by session | path stops | no |
| Pi, session deleted while the package was out (`pi remove`, `pi install`) | `o1-wait`, `pi-delete-while-removed`, `o2-back` (`p3`) | the waiting sentence read at the first opening; `/eidnara-forget` shows the session | 1 of 1 read, 1 memory | no | as the first row |
| OpenCode, two sessions deleted with `opencode session delete` while off | `oc-delete-x1-while-off`, `oc-delete-x2-while-off`, `x4` | the waiting sentence read and stored; rows of both sessions stand in `store.db`; `Error: Session not found` at a second delete | 1 of 1 read; 3 rows; 0 commands reach them | no | no: two sentences say the opposite |
| OpenCode, the control with the plugin on | `x5`, `oc-delete-x5-while-on` | `total rows that hold qvx95zed: 0` | 1 row before, 0 behind | yes | yes |
| OpenCode, deleted from another folder with the plugin on | `z1`, `oc-delete-z1-from-another-folder` | `total rows that hold qvx97zed: 0` | 0 rows | yes | yes |
| OpenCode, session deleted while the plugin's entry was out of `opencode.json` | `t1`, `oc-delete-t1-while-out`, `t2-back` | the waiting sentence read and stored; its `tags` row stands | 1 of 1 read; 1 row | no | no |
| a memory erased while off (`workspace erase-record`, `{"joined":[],"state":"done"}`) | `erase-12-while-off`, `f1`, `a3` | absent from the list, the block and the memories that capture is shown; not read again when its session went on; its words stood in 2 stored rows (its own session's message, and the block that one other session had been shown, until that session was forgotten) | 0 memories behind the return | yes | yes |
| a project's memory deleted while off (`workspace delete-memory`, `done`) | `delete-memory-while-off`, `q1`, `a4` | `Memories: 0`; the sentence that waited was not read; a session from before offered its new message alone | 0 of 9 memories back, 0 of 1 waiting read | yes | yes |

### 3. A restart

| Cell | What I did (label) | What I saw | Count | Met | Doc |
|---|---|---|---|---|---|
| `eidnara daemon stop` while off, start by the first session behind the return | `daemon-stop-while-off`, `f1` | `stopped (not_running)`, then served | nothing lost, nothing twice | yes | yes |
| `eidnara daemon stop` while a capture call waited for its answer (15 s) | `k1`, `l1` | the open session started the daemon again; the sentence went to the model twice (the first answer found no reader) | 2 requests, 1 memory | yes | - |
| a session's file put back behind `/eidnara-forget`, opened and its rule said again | `pi-delete-D`, `forget-D`, `put-D-back`, `d2-back` | the old messages were not offered; `1 of 9 memories … with "qvx25"` | 1 memory, not 2 | yes | yes |

### 4. A timeout and a late reply

| Cell | What I did (label) | What I saw | Count | Met | Doc |
|---|---|---|---|---|---|
| Pi, the model answers a capture call 100 s late | `t1`, `t2` (`p2`) | at 90 s: `Eidnara could not read your last messages for memory: the model's provider gave no answer. What still waits is tried again. `/eidnara-status` says how many.`; the late answer found no reader; read at the next opening | 1 notice, 1 memory | yes | yes |
| Pi, the daemon hangs for 27 s (stopped and continued by signal; it is the seat's own process) | `s1-hang` | the request waited 5 s and went out with `This request went out without the project's memory: Eidnara's daemon is not up yet.`; later `Eidnara's daemon is up: this request carries the project's memory again.`; what was typed meanwhile was offered once | 2 notices, 1 memory | yes | yes |
| OpenCode, a session deleted from a shell while its capture call waited (20 s) | `race1`, `race2` | the call was dropped; `ended by a delete of their session 4` | 0 memories, 0 rows | yes | yes |

### 5. A mismatched version (the release of 29 December updated to the tip without step 3, the stop)

| Cell | What I did (label) | What I saw | Count | Met | Doc |
|---|---|---|---|---|---|
| `eidnara doctor` and `eidnara daemon status` of the tip beside the release's daemon | `doctor-force-tip`, `daemon-status-tip-cli-old-daemon` (`p3`) | `WARN This build of Eidnara has not started or stopped a daemon here yet, so it cannot tell whether one runs. …`; `Daemon status: unknown (native_probe_unavailable)` | 1 warning | yes | yes |
| Pi under it | `u1` | `Eidnara is off in this process (incompatible_daemon). The daemon that runs is not confirmed as this install's, as after an update. Close every harness, run `eidnara daemon stop` …` | 1 notice at the opening | yes | yes |
| Pi behind the stop | `v1`, `u2` | two memories of the release once each; the sentence that waited under the release read once; the sentence typed under the mismatch read when its session went on | 4 memories, 0 twice | yes | - |
| OpenCode under it | `m3-mismatch` (`o2`) | `/eidnara-status`: `Session status is unavailable: The daemon that runs is not confirmed as this install's. …`; over the server's events one toast: `Eidnara memory capture: Capture incomplete. Some facts are not confirmed saved. See Eidnara logs.` (the terminal was not looked at) | 1 toast, which names no daemon | partly | - |
| OpenCode, two sessions deleted under it, then the stop | `oc-delete-m1-during-mismatch`, `oc-delete-m2-during-mismatch`, `m4` | two notes under `eidnara/context/deletions`; behind the stop 0 rows of both, the waiting sentence sent 0 times, the notes gone | 0 rows, 0 sends, 1 memory once | yes | yes |

### 6. The ways of turning on again at the user's file (`p2`, and the edit of `p1`)

An edit: 0 of 3 read. A kept copy moved back with `mv`: 0 of 1. A symbolic link pointed back: 0 of 1. Two settings directories exchanged by name: 1 of 1 read, 1 memory (not met, not in the documents). The project's own file: 1 of 1 read (not met, in the documents). The rows are in `OUTSIDE-use-settings-directory-put-back-reads-the-off-time`.

### Each case in which the statement was not met

1. A session deleted in Pi while Eidnara was off, or while the package was out: its waiting text is read and stored at the first opening (3 of 3 sentences in two runs). `OUTSIDE-use-deleted-while-off-read-at-return`.
2. A session deleted in OpenCode while Eidnara was off, or while the plugin's entry was out: the same (2 of 2 sentences), and its stored rows stay with no command that reaches them. `OUTSIDE-use-opencode-session-deleted-while-off-stays`, `OUTSIDE-use-opencode-deleted-while-taken-out`.
3. The off time by `"enabled": false` leaves no explicit gap on any surface (0 of 7). `OUTSIDE-use-return-from-enabled-false-says-nothing`.
4. A settings directory put back in place of another, and a project's own file: the sentence typed while off is read (1 of 1 each). `OUTSIDE-use-settings-directory-put-back-reads-the-off-time`.

### Each sentence of the documents that a run contradicts

1. README, "Erasing one memory": "on OpenCode deleting that session removes that history" (not for a session deleted while the plugin is off or out: 3 rows and 1 row stayed).
2. README, lines 901 to 903: "the words stay in that session's stored history, until the session is deleted in OpenCode" (the same runs).
3. README, "Turning Eidnara off", step 2: "What you type while it is off is not read into memory when you turn Eidnara on again", with its pointer to "two more cases", for the way of two directories (1 of 1 read).

### Where the path stops, misleads or wastes a step

- Stops: OpenCode has no way to delete what Eidnara stored of a session that OpenCode no longer has. In both harnesses no command names the memories that were made of one session.
- Misleads: the question of `/eidnara-forget` says "A message that still waits to be read for memory goes with them" at a moment at which the opening of that very Pi has read them (0 waited, 2 memories stood). "Turning Eidnara off", step 4, says "check what each host resolves" and nothing of what waits. While off, `/eidnara-status` is answered by the model.
- Wastes a step: the way round for a deleted session costs two more edits of the user's file and one Pi opened for a command before the first working session. `eidnara doctor --harness opencode` prints while off "What you type while it is disabled is not read into memory when you turn it on again by changing your user file …"; `eidnara doctor --harness pi` prints no such line (`doctor-off`). The doctor's line on waiting messages repeats the age of a sample and not its time: it said `has waited for 9 s` when `eidnara daemon status` said `sampled 25 s ago` (`doctor-off`, `daemon-status-off`).

### Limits

One run a cell, two for the first row of section 2 (over `"enabled": false` and over `pi remove`) and for OpenCode's (off, and the entry out). A scripted model; no real provider. Pi's typed turns went over its RPC mode, its deletions and `/eidnara-forget` over its terminal; OpenCode's turns over a server of its own, its deletions by `opencode session delete`. Off times of minutes: the documents' rules of 48 hours, seven days and 30 days were not reached. Not run: ranked search, memory review, source capture, a principal, a named daemon, the gateway's tool mode. A pass of a cell leaves open what another order of the same steps would show.

A correction to my own second request (`OUTSIDE-use-opencode-session-deleted-while-off-stays`): its sentence that both Pi sessions deleted while off "were both listed and deleted by `/eidnara-forget`" was written when one of them was deleted (03:16 UTC) and the other stood at the command's question, which my key script had not answered; I answered it at 04:10 UTC (`forget-B2`), and the session's row is gone since. The sentence holds from then on.

### 7. The prototype for the first row of section 2 (added 04:35 UTC; `p4`, commit `fd84d7d833`)

| Cell | What I did (label) | What I saw | Count | Met |
|---|---|---|---|---|
| Pi, the same steps as the first row of section 2, on the plugin of the prototype; `/eidnara-forget` typed first | `c1`, `pi-delete-C-while-off`, `forget-first`, `f2` | the opening told `Pi has no file any more of a session of this project. …` and claimed nothing; the command deleted | 0 of 2 read, 0 memories (tip: 2 of 2, 2) | yes |
| the same, a message typed first and no command | `k1`, `pi-delete-K-while-off`, `l1-held`, `l2-later` | told once; 0 requests in 5 s; both read behind the first message; the next opening reads as before and tells nothing | 2 of 2 read behind the message, as the notice says | as told |

The whole is in `OUTSIDE-use-prototype-first-opening-behind-a-deletion`. In `rec/p4.transcript` the labels `g1` to `h2-later` are a control set up wrongly (the deleting Pi had Eidnara on and read the queue first); `k1` to `l2-later` counts.
