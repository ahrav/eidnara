OUTSIDE explore: the table of a session deleted under faults, part 1 of 2 (the runs and the rows)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h227 (explore, system), 03:01 to about 07:00 UTC on 29 December, host x86_64 (`uname -m`), 96 cores, 369 GB. The tree is the default branch's tip `0ecf6da83` (pull request #2121 is `a4bb49ee7` in it). Every text is made up; each planted message holds one word that stands in no other message (`h227<state><kind>`).

**The five data roots** (all under `/data/tsw/tmp/h227.VVhLF8`, each with a daemon and a configuration directory of its own):

- r1: the release `direct_host_fixture` (`cargo build --release -p daemon --example direct_host_fixture --features direct-host-fixture --locked`), no search route, so no outbox consumer is ever registered. A real OpenCode 1.19.6 with the built plugin, the e2e package's scripted Bedrock peers (the extractor quotes each planted rule, so a stored memory cites that message's capture: the daemon logs `decisions_cited (1)`), `source_capture.enabled`. Two workspaces (two repositories).
- r2 and r5: the same fixture with the production search route over the payload of the same commit (`bun run inputs:fetch`, `bun run payload:release`), projection `current` and `admitted`. r2 also ran one Pi session (Pi's RPC mode, the built Pi plugin).
- r3 and r4: the product's own daemon, `packages/host-linux-x64-gnu/payload/bin/eidnara-host start` of that payload, no search admission, OpenCode with the plugin and the e2e package's Anthropic mock, no memory (so no citation).

**How each cell was read.** "Answer": the wire's `session.delete` with the plugin's own body (`{"method":"session.delete","session_id":...}`) on a route bound as the plugin binds it, or OpenCode's `DELETE /session/<id>`, behind which the plugin sends it. "By its evidence id": a copy of the root (the daemon ended by SIGTERM, which is the README's road for a backup; or the process held by SIGSTOP for about 18 ms, where the daemon must go on), opened by the tree's own `kernel` crate; every row of `evidence_meta` is read with `KernelStore::read_artifact` (`~/research/outside/evprobe`). `bytes:N` is a read whose SHA-256 the Kernel checked against the digest of the typed text, so it is the exact bytes; `refused` is `ArtifactErrorKind::ReferenceUnavailable`. "Files": `grep -rlaF <word>` over the copy (the stores and their logs, the artifact tree, the search families and seeds, the daemon's log), and each table of a database read for live rows. The Memory Store's rows of a session: every table read for the session's id.

**The rows.** n is the count of sessions deleted in the state. "object" is `eidnara/context/kernel/artifacts/objects/<2>/<62>` of the deleted uncited message; "family" is `search-families/<generation>/search/search.sqlite` (and its `-wal`), "seed" is `eidnara/lifecycle/generations/<generation>/search.sqlite`.

| # | State (root) | n | The delete answered | The deleted session's uncited capture, by its evidence id | Its cited capture | Files that hold the deleted plain word | What finished it |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | Clean, by the wire (r1) | 1 | `{"deleted_rows":29,"ok":true}`, 21 ms | refused | `bytes:74`, exact | object | |
| 2 | Clean, by the wire, projection current (r2) | 1 | the same, 21 ms | refused | `bytes:74`, exact | at the answer: family, seed, object; behind the next rebuild: object | |
| 3 | Clean, by OpenCode's own delete (r2: x05 to x10, b1, w1) | 8 | OpenCode `true`; the plugin's delete was in within 2.5 s (live descriptors 3 to 0) | refused | exact | object; and the family's `payloads` where the projection had taken the capture up (x08, b1, w1) | |
| 4 | The product's daemon, deleted 2 s or more behind the last turn (r3, r4) | 7 | OpenCode `true` | refused | no memory | none: 14 of 14 objects gone | |
| 5 | The product's daemon, deleted 10 ms to 1.0 s behind the last turn (r3, r4) | 3 | OpenCode `true` | refused | no memory | object, 6 of 6 | nothing asks again; the collector, 30 days behind the capture |
| 6 | SIGKILL ahead of the Kernel's step (r1: k07, k19; r5: kk01) | 3 | none (`connection generation retired (eof)`) | `bytes` until the delete was sent again, then refused | exact | after the start: object, `store.db` (and family on r5); after the resend: object | the resend, `{"deleted_rows":15,"ok":true}` |
| 7 | SIGKILL between the Kernel's step and the Memory Store's (r1: 8; r5: 2) | 10 | none | refused from the kill on | exact | after the start: object, `store.db` (the session's rows stand in 8 tables), family on r5; after the resend: object | the resend, `{"deleted_rows":15,"ok":true}`; a start alone leaves the Memory Store's half |
| 8 | SIGKILL behind the Memory Store's delete, ahead of the answer (r1: 4; r5: 7) | 11 | none | refused | exact | killed root: object, `store.db-wal` (family on r5); after the start: object (family on r5 until its rebuild) | the start (the store's log is written back at its open); the resend answers `{"deleted_rows":0,"ok":true}` |
| 9 | SIGKILL behind the answer (r1) | 7 | `{"deleted_rows":15,"ok":true}` | refused | exact | object | nothing was left |
| 10 | Deleted in OpenCode while the daemon was ended, then the daemon started (r2: d1) | 1 | OpenCode `true`; no daemon to reach | live (3 descriptors) behind the daemon's start; refused behind one later turn in another session | exact | | the plugin's own retry at the end of a later turn |
| 11 | Deleted in OpenCode 15 to 64 ms into a turn of the same session (r2: x01 to x04) | 4 | OpenCode `true`; the turn's prompt answered `UnknownError ... Unexpected server error` | refused; the turn's own message was never captured (2) or captured and ended (2) | exact | object | |
| 12 | The wire's delete 21 ms to 1.0 s behind `search.lifecycle.rebuild` (r2: z6 to z10) | 5 | `{"deleted_rows":15,"ok":true}`; the lifecycle read `intent/Rebuilding` at 2 of the deletes | refused | exact | z6 to z9: object; z10, whose rebuild was over: object, family `payloads`, seed with its `lexical` rows | |
| 13 | Delete, then the citing memory erased to `done` (r1: m2; r2: m2) | 2 | `{"deleted_rows":15,"ok":true}`; the erase `{"joined":[],"state":"done"}` | refused | **the erased rule's own message: `bytes:74`, no live row cites it** | the object of the rule's message | on r1 a second `session.delete`, which OpenCode never sends; else the expiry at 30 days |
| 14 | Erase, then delete (r1: m3) | 1 | erase `done`; delete `{"deleted_rows":15,"ok":true}` | refused | refused, as it should be by then | objects | |
| 15 | Equal bytes in a second session of the workspace and in a session of a second workspace (c2 on r1 and on r2) | 2 | as rows 1 and 2 | the victim's own evidence of those bytes: refused | the keeper's of the same workspace `bytes:67`, the keeper's of the other workspace `bytes:67`, 4 of 4 | the shared objects stand, as they must | |
| 16 | The session gone on with behind the wire's delete (r2: g1) | 1 | `{"deleted_rows":15,"ok":true}` | the deleted captures stay refused (`units_replayed` 0 to 3); the new message is captured under the deleted id (`bytes:68`, live) | exact | the Memory Store holds the deleted message's text again (`store.db-wal`; the session's rows are back in 7 tables), since the harness sends every earlier message with the new one; behind a start also 2 rows of `memory_capture_jobs` | by the wire's design (the handler's comment); OpenCode cannot go on with a session that it deleted |
| 17 | A fork made ahead of the delete and gone on with behind it (r2: f1) | 1 | OpenCode `true` | the original's: refused; the fork's own captures of the same bytes: `bytes`, 5 live descriptors | exact | as the fork's own | the fork is a session that OpenCode shows |
| 18 | The root restored from a copy taken ahead of the delete (r2: b1) | 1 | OpenCode `true` ahead of the restore | `bytes:68` again, 3 live descriptors | exact | all back | the README says so ("return and stay") |
| 19 | Release 1's pinned build started on a copy of r1 behind 24 deletes, stopped, then the tip's Kernel | | `start`: `"state":"running","reason":"started"`; `status`: `healthy` | 81 of 81 evidence rows as before, 0 changed, 0 missing; 69 rows added of class `canonical`, release 1's own claim sources | exact | as before | |
| 20 | A Pi session (r2: p1) | 1 | Pi sends no delete (README); the wire's delete on a route of the harness `pi`: `{"deleted_rows":16,"ok":true}` | refused | `bytes:74`, exact | object, family `payloads` | |

Part 2 holds the counts, what was not run, the sentences of the documents beside the runs, the limits and the places of every file.
