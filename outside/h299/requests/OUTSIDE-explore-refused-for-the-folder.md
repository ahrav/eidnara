OUTSIDE explore: a session opened again under a new name is refused for memory, and the person is told it is the folder

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h299 (explore, fields), the bet "the name that came later". Build: `origin/main` at `a611e993f0d347baeceb130422e80298c72ca9e1` (read 00:08 UTC on 30 December), built and installed by the README's Install block on this host (x86_64), Pi 1.12.0, OpenCode 1.19.6, the scripted model of the rig (`outside/h299/rig/peer.ts` on the seat's branch, after the peer of seats h225 and h288). One data root a story, the daemon stopped and the harness closed between the steps.

**What I saw.** A person works in a session with no `principal` (or under one), sets, changes or takes out the name in `~/.config/eidnara/eidnara.jsonc`, restarts the harness as the README says, and goes on in the same session (`pi -c`, or the session opened again in OpenCode). From then on no sentence typed in that session is queued for memory. The README says so in one sentence ("A session that was captured under one name, or under none, is not captured under another while what was captured of it is kept"). What the product tells the person is another cause, and one surface says the opposite:

- Pi, as a notice: `This session's memory belongs to another folder, so its messages are not queued for new memory here. Eidnara can still keep other records of the session for this folder. To save memory here, fork this session.`
- Pi, the footer's status: `Memory capture: refused, session of another folder`
- OpenCode, as a toast: `Eidnara memory: Another session goes on in a folder that its memory does not belong to, so its messages are not queued for new memory. To save memory in that folder, start a new session there.`
- `/eidnara-status` in the same session, asked ahead of the typed rule and 30 seconds behind it, in both harnesses: `**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.`

The folder is the same one. Nothing names the name. The footer of Pi says "refused" while the status command says "takes in what you say in this session": two readers of one session, two answers.

**The run that shows it** (round 3, 00:46 to 00:49 UTC; `bun story.ts s07 pi 18317` and `bun story.ts s07 opencode 18318` in `outside/h299/rig/`; records `outside/h299/out/s07-pi.json`, `s07-oc.json`):

```
s07-pi  e1 name none   new session 01a2c469-4f50   typed "We always keep the zqwalk rule zq7c1 in mind."   -> memory, owner project
        e2 file: alice, daemon restarted, same Pi  typed ... zq7c2                                         -> memory, owner project (Pi read no name at its start)
        e3 name alice  pi -c (the same session)    told: "This session's memory belongs to another folder, ..."
                                                   status line: "Memory capture: refused, session of another folder"
                                                   /eidnara-status: "Capture is on: Eidnara takes in what you say in this session for memory."
                                                   typed ... zq7c3: not offered to the extractor in 30 s; no row in memory_capture_jobs; no decision
                                                   /eidnara-status again: "Capture is on: ..."; list: zq7c1, zq7c2
        e4 name alice  new session                 typed ... zq7c4                                         -> memory, owner alice
s07-oc  the same four steps: e3 toast "Another session goes on in a folder that its memory does not belong to, ...";
        /eidnara-status "Capture is on: ..."; zq7c3 not offered, no row.
```

**The count.** In round 3, 8 of 8 runs in which a session was opened again under another name than it was captured under lost the rule typed there and were told the folder: stories s07 (none, then `alice`), s09 (`alice`, then `bob`), s11 (`alice`, a drop, then `bob`: the dropped rows keep the session out as well) and s15 (`alice`, then none), each in Pi and in OpenCode. In round 2 (00:36 to 00:40 UTC, the same build) 4 of 4 (s07 and s09). 12 of 12 in all; 12 typed rules, 0 stored, 0 notices that name the name, and 24 of 24 answers of `/eidnara-status` in those reopened sessions (12 ahead of the typed rule, 12 behind it) that say "Capture is on: Eidnara takes in what you say in this session for memory." The second pass of story 15 (01:51 UTC) gave 2 of 2 more, word for word the same. The same session opened again under its own name (s11, step e5) is captured again, so the rows are whole and the refusal lasts only while the name differs; by Section 7.9 of `docs/host-wire-protocol.md` it lasts at least 30 days after the session's last captured message where the name stays changed.

**Where it stands.** `crates/memory-store/src/memory_capture.rs`, the enqueue: `SELECT EXISTS(SELECT 1 FROM memory_capture_jobs WHERE session_id=?1 AND project<>?2)` answers `CaptureEnqueue::ProjectMismatch`; the column `project` holds the queue's key, the project's digest, a `:` and the principal's term, so another name in the same folder is "another project" to it. `crates/daemon/src/memory_capture.rs` answers `{"state":"project_mismatch"}` for both. `packages/opencode-plugin/src/shared/memory-capture.ts`: `foreignSessionNotice`, `FOREIGN_SESSION_ELSEWHERE_NOTICE` and `captureStatusText` (it reads `capture` of `session.status` and knows nothing of the refusal). `packages/pi-plugin/src/index.ts`: `restingCaptureStatus` ("Memory capture: refused, session of another folder").

**What I would change**, and prototyped on the seat's branch (the request `OUTSIDE-explore-name-prototype` holds the measured comparison): the daemon says which of the two keeps the session out (one read of the same table: a row of the session whose key begins with the same 64 characters of the project's digest), as a member `cause` beside `project_mismatch`; both plugins word the name's case apart ("This session's memory was taken under another name than the one you have now, or under none (\"principal\" in your eidnara.jsonc) ... start a new session"); and `/eidnara-status` says of a refused session that it is refused, in the place of "Capture is on: Eidnara takes in what you say in this session". A wire member is the lead's to rule on (one contract, one change with the document and every peer); the wording alone, "another folder, or another name", needs no wire change.

**Limits.** A scripted model, one host. Stories s07 and s09 reached this state in rounds 2 and 3 (and in round 1, whose fault of the rig's extractor did not touch this path), s15 in round 3 and in the second pass, s11 in round 3 alone. In the runs the OpenCode notice was read from the server's event stream by a client that is no terminal, so it is the wording for "a terminal that does not show the session". The session's own terminal was read once behind them, typed in a tmux pane (01:47 to 01:50 UTC, `outside/h299/out-tui/tui2/04-rule-under-alice.txt`): a session with no name, the name `alice` set, `opencode -c`, a rule typed, and the toast reads `This session's memory belongs to another folder, so its messages are not queued for new memory here. Eidnara can still keep other records of the session for this folder. To save memory here, start a new session.`; the stores hold no row of that rule. The 30 days were read in the document and not waited for.
