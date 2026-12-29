OUTSIDE explore: a delete killed between its commit and its hand-over leaves the deleted message's file, and the retry that answers `ok` does not take it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h227 (explore, system), host x86_64. Build: the product's own daemon, `packages/host-linux-x64-gnu/payload/bin/eidnara-host start` of the payload built from the default branch's tip `0ecf6da83` (`bun run inputs:fetch`, `bun run payload:release`), on a data root and a configuration directory of its own (`<S>/r7`), no search admission; OpenCode 1.19.6 with the built plugin and the e2e package's Anthropic mock; `{"source_capture":{"enabled":true},"memory":{"auto_capture":false}}` as the daemon's user file. Script `lab3/real4.ts`.

**What I saw.** On this daemon a clean delete takes the deleted messages' objects out of the artifact tree at once (see the finding on objects, shape A). When the daemon's process ends inside the delete, behind the Kernel's commit and ahead of the hand-overs, the object of the deleted message stays. The daemon is started again, the same `session.delete` is sent again and answers `{"deleted_rows":3,"ok":true}` or `{"deleted_rows":0,"ok":true}`, and the file still stands: the retry finds no live descriptor and no live capture of the session, so it names no artifact, and nothing asks for that digest again. The file then waits for the collector's own clocks, 30 days behind the capture. 8 of 21 kills ended so.

**The run.** 21 sessions of two messages each were typed (`h227rkNNplain1`, `h227rkNNplain2`), and 8 s later, with the claim consumer past every capture, each got the wire's `session.delete` (the plugin's body, on a route opened ahead) and a SIGKILL of the daemon's process (the pid of `eidnara/run/host-lifecycle.json`) 0 to 35 ms behind the send; three clean deletes ahead took 23, 23 and 15 ms. Behind each kill: a copy of the killed root, the launcher's `start` (`"ok":true,"state":"running","reason":"started"` each time), the delete sent again. At the end each session's first message was typed once more in a new session, the daemon was stopped, and the root was read with the tree's `KernelStore::read_artifact` and searched for each word.

| Kill behind the send | n | At the kill: evidence, Memory Store rows of the session, the two objects | The delete sent again | The object of the message that was not typed again, at the end |
| --- | --- | --- | --- | --- |
| 0 and 3 ms (rk00, rk01) | 2 | live, stand, stand | `{"deleted_rows":3,"ok":true}` | gone |
| 6 to 12 ms and 18 ms (rk02 to rk07, rk10) | 7 | ended, stand, stand | `{"deleted_rows":3,"ok":true}` | **stands, 7 of 7** |
| 17 ms (rk09) | 1 | ended, gone, stand | `{"deleted_rows":0,"ok":true}` | **stands** |
| 15 and 19 ms (rk08, rk11) | 2 | ended, gone, one of the two gone | `{"deleted_rows":0,"ok":true}` | gone; the other stood at the kill and was typed again later, so its end cannot be told |
| 22 to 29 ms (rk12 to rk16) | 5 | ended, gone, gone | `{"deleted_rows":0,"ok":true}` | gone |
| 30 to 35 ms (rk17 to rk20), the first try answered `{"deleted_rows":3,"ok":true}` | 4 | ended, gone, gone | `{"deleted_rows":0,"ok":true}` | gone |

Two lines of the run's log, word for word:

```
rk02: {"delay":4,"killedAt":6,"pids":[82630],"first":"no answer: HostCallError: connection generation retired (eof) after a p","restart":"0 {\"schema\":\"eidnara.daemon/v1\",\"command\":\"start\",\"ok\":true,\"state\":\"running\",\"reason\":\"star","second":"{\"deleted_rows\":3,\"ok\":true}"}
rk09: {"delay":16,"killedAt":17,"pids":[83206],"first":"no answer: HostCallError: connection generation retired (eof) after a p","restart":"0 {...}","second":"{\"deleted_rows\":0,\"ok\":true}"}
```

and of the final root: `rk02 plain2 refused:ReferenceUnavailable(ended@85) desc:ended@85 cited:[] object:stands files:[object:f19a7f06]`.

**What held in all 21.** Every capture of every killed session was refused by its evidence id at the end, and no table of the Memory Store held the session's id: the rows are as the tests of #2121 say ("a retry recovers a stop between stores"). Each message typed again was captured and read (`bytes:71`, 21 of 21), and `artifact_ingestion_reservations` held no row, so a kill inside a hand-over blocked no later publication of the same bytes.

**Count.** 21 kills: captures that should be gone and are read 0; files that hold a deleted word behind the retry's `ok`: 8 objects (and 2 more unknown).

**Where it stands.** The artifacts that a delete's pages name live in the handler's `ArtifactHandOver` (`crates/daemon/src/lib.rs`), whose drop makes the hand-overs; the comment at its drop in `delete_bound_session` names the case for a panic: "a retry would name no artifact of evidence that has ended". `retire_session_pages` (`crates/daemon/src/source_capture.rs`) on a retry lists live descriptors (none) and `captures_without_live_descriptor` (live evidence alone), and `hand_over` gets an empty set. The test of #2121 for the stop between the stores injects an error return, behind which the drop still runs, so it does not see this.

**What I would change.** Let a repeated delete find what an earlier try ended: beside the live captures without a live descriptor, the tail of `retire_session_pages` lists the ended captures that a retired descriptor of the session names and whose digest no live evidence row holds (the retired row keeps `artifact_digest`), and adds those digests to `artifacts`. The collector's own checks then decide as today (a live row, a pin, a consumer that has not passed). One change closes three cells: this kill, a delete inside the claim consumer's lag once the consumer has passed (the finding on objects, shape B), and an object whose hold a rebuild has let go (shape C). The plugin already sends the delete again where it had no answer, so the product's own retry would finish it. The cost is one more keyset pass over the session's retired descriptors at each repeat. The other way is a durable mark: the commit that ends a capture writes the digest into a small table of owed hand-overs, which the maintenance pass of every 30 s works off.

**The prototype.** Branch `eid-outside/eid-1/outside-h227-system`, commit `208260566`: the unit test `a_retried_delete_takes_the_objects_that_a_stopped_delete_left` in `crates/daemon/src/source_capture_tests.rs` lays the state without a kill, as the Kernel's step alone with the named artifacts dropped (`retire_session_pages`, then `drop`), behind a consumer that has passed; it sends the delete again and asks that the objects are gone. It fails at the tip in its last line: `left: [true, true]  right: [false, false]` (the retry answered `ok`; both objects stand). Command: `cargo test -p daemon --all-features --locked --lib a_retried_delete_takes`. The clean path beside it is the tree's own test (`session_delete_retires_captured_sources_and_a_retry_recovers_a_stop_between_stores`: "the bytes of this session alone go").

**Limits.** One run of 21 kills on one host; the two messages of a session are 71 bytes each, so a delete has two hand-overs and the window between the commit and the last of them was about 6 to 19 ms here. A power cut was not made (SIGKILL keeps the page cache). The 30 days were not waited for.
