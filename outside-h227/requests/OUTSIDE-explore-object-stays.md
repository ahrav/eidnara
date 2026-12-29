OUTSIDE explore: whether a deleted session's text leaves the artifact tree at once hangs on five seconds and on the deployment; in 3 of 4 shapes the file stays

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h227 (explore, system), host x86_64, release builds of the default branch's tip `0ecf6da83`. Pull request #2121 says of a deleted session's capture that "its object goes at once where no other live row, pin or reservation holds the same bytes, a consumer is registered, each registered one has passed its descriptors, and its hand-over to the collector succeeds" (`handle_session_delete_value`, `crates/daemon/src/lib.rs`). I measured when those conditions hold. Every delete below answered `{"deleted_rows":N,"ok":true}` or OpenCode's `true`, and every uncited capture was refused by its evidence id (`ReferenceUnavailable`) right behind it; the question here is the file `eidnara/context/kernel/artifacts/objects/<2>/<62>`, which holds the message's exact bytes.

| Shape | Deletes | Object gone at the delete | What takes it later |
| --- | --- | --- | --- |
| A. The product's own daemon (`packages/host-linux-x64-gnu/payload/bin/eidnara-host start`, payload of the same commit, no search admission: its log says `search lifecycle admission closed: runtime-manifest.json is absent`), a session deleted 12 s behind its last message | 1 session, 2 captures | 2 of 2 | nothing left to take |
| B. The same daemon, a session deleted 6 ms behind its last turn | 1 session, 2 captures | 0 of 2 | the collector's own run, 30 days behind the capture |
| C. The release fixture with the production search route, projection `current` (data root r2) | 29 sessions | 0 | a rebuild lets go of the family's hold and "asks for no object"; then the collector, 30 days behind the capture (read on a copy with a clock 45 days ahead: `reclaimed_objects: 4`) |
| D. The release fixture without a search route, so that no outbox consumer is registered (data root r1) | 24 sessions | 0 | nothing: on a copy the tree's Kernel reclaims 0 objects with a clock 45 days ahead and 400 days ahead (`withheld_for_replay: 5`) |

**Shape A and B, the run** (`lab3/real.ts`; OpenCode 1.19.6 with the built plugin, the e2e package's Anthropic mock, `{"source_capture":{"enabled":true},"memory":{"auto_capture":false}}` as the daemon's user file, data root `<S>/r3/d`):

```
04:07:19.904 typed q1: ses_d4004d425ffe1VDa2DZKM43bCy     (two messages, h227q1plain1 and h227q1plain2)
04:07:32.066 deleted ses_d4004d425ffe1VDa2DZKM43bCy: true
04:07:32.217 typed q3: ses_d4004a01bffeA27NAJfxIazYRi     (two messages, h227q3plain1 and h227q3plain2)
04:07:32.223 deleted ses_d4004a01bffeA27NAJfxIazYRi: true
04:07:38.564 stop: {"command":"stop","ok":true,"state":"stopped",...}
```

The stopped root, read with the tree's `KernelStore::read_artifact` and searched for each word:

```
q1 plain1  refused:ReferenceUnavailable(ended@9)  object:absent  files:[]
q1 plain2  refused:ReferenceUnavailable(ended@9)  object:absent  files:[]
q3 plain1  refused:ReferenceUnavailable(ended@14) object:stands  files:[object:22310ada]
q3 plain2  refused:ReferenceUnavailable(ended@14) object:stands  files:[object:7cdd2500]
```

So the delete's promise holds on the product's daemon where the claim consumer has passed the capture's descriptor (A), and fails where the delete comes inside the consumer's lag (B): the claim-source runner idles for up to `SLICE_IDLE`, 5 s (`crates/daemon/src/search_lifecycle_owner.rs`), `has_unacknowledged_replay` (`crates/kernel/src/cas/gc.rs`) withholds an artifact whose descriptor was created behind the smallest consumer checkpoint, and `hand_over` (`crates/daemon/src/source_capture.rs`) makes one try: "a repeated deletion does not hand it over again". A person who sends a message and deletes the session while the answer still streams is inside that window, and so is every scripted run that types and deletes.

**Shape D, the run.** A copy of the stopped r1 root behind the clean delete (`obs/c2-after`), opened with the tree's Kernel, `expire_harness_captures(now+45d)` then `run_staging_maintenance(now+45d)`: `CaptureExpiry { retired: 4, retained: 1 }`, `ArtifactGcResult { reclaimed_objects: 0, reclaimed_bytes: 0, failed_candidates: 0, withheld_for_replay: 5 }`; the same at 400 days; 10 of 10 ended captures' objects stand. `SELECT * FROM outbox_consumers` answers no row. The cause is the same predicate: with no consumer `COALESCE(MIN(checkpoint),-1)` is -1 and every descriptor counts as not yet passed ("An absent consumer set gives no replay horizon, so descriptor evidence is kept"). This shape is the plain `direct_host_fixture`, which the repository's own end-to-end tests run; I did not find it on the product's daemon while it runs. It also is the state of every stopped root whose daemon was not admitted to search, since the claim consumer is released at shutdown (the stopped r3 root: no row in `outbox_consumers`), so a clock-ahead read of such a copy says nothing of the running daemon.

**Count over the four shapes:** 55 deleted sessions; deleted uncited captures read by their evidence id: 0; files that still hold a deleted session's plain word behind the delete's answer: 0 in A, 2 in B, 1 object a session in C and D (and the search files, see the finding on `payloads`).

**What I would change.** One of: (1) `hand_over` keeps the digests that came back withheld for an unpassed descriptor, and the maintenance pass that runs every 30 s (`kernel_slice`, `crates/daemon/src/memory_reviewer/lifecycle.rs`) asks for them once more behind the consumer's next checkpoint; a list in memory is enough, since a restart registers the consumer anew past every earlier descriptor, where the daemon's start can ask once for each digest whose every evidence row a delete ended. (2) Or the delete runs one claim-source slice ahead of its hand-overs, under its own five-second bound. (3) At the least the delete's answer says how many objects it left (`"objects_left": n`), so that a host can tell the person; today the line `hand-overs failed (f), not made (n)` goes to the log alone, and a withheld hand-over is neither.

**The prototype** is the measurement above and its script; a failing test of shape B needs the claim consumer held behind a delete, which `ClaimMaterializer` allows in the tree's own style (`workspace_lifecycle/evidence.rs`: capture, `delete_session` with no `materialize` ahead of it, then `assert!(!object(..).exists())`). I did not write it: the test below it (`a_deleted_sessions_object_stands_under_the_hold_of_a_current_projection`) already pins the neighbouring state as intended, so whether B is a fault is the lead's ruling.

**Limits.** Shape A and B: one run, one session each, two captures each, on the product's daemon without search admission and without a memory (no citation). The 30 days of B and C were not waited for; C's later collection was read on a copy with the clock ahead, B's could not be (see above). Shape C's "0 of 29" counts the sessions whose captures the projection had taken up or whose descriptors the consumer had not passed; I did not separate the two causes for each session.

**Added at 04:14 UTC, a second run of shapes A and B on the product's daemon** (`lab3/real2.ts`, data root `<S>/r4/d`, a fresh root and daemon; eight sessions of two messages, each deleted through OpenCode's API a set time behind the return of its last turn, 7 s apart; the stopped root read as above):

```
deleted 10 ms behind its last turn     both objects stand   (h227t0splain1 in object:9537ce53, h227t0splain2 in object:a279bb6c)
deleted 1016 ms behind                 both objects stand   (object:6011a256, object:1b8a69fd)
deleted 2005 ms behind                 both objects absent, the words in no file
deleted 3006, 4006, 6006, 8005, 12006 ms behind: both objects absent, the words in no file
```

All 16 captures were refused by their evidence id. So on this host the window lies between 1.0 and 2.0 s behind the last turn; `SLICE_IDLE` bounds it at 5 s. Over both runs: shape A 7 sessions, 14 of 14 objects gone at the delete; shape B 3 sessions, 0 of 6. The count of deleted sessions over all shapes is then 63.
