OUTSIDE explore: what waited when the name was set is read by no session of the new name, and no surface of the new name says that it waits

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h299 (explore, fields), the bet "the name that came later". Build `origin/main` at `a611e993f0d347baeceb130422e80298c72ca9e1`, installed by the README's Install block on this host (x86_64), Pi 1.12.0, OpenCode 1.19.6, a scripted model. Rig and records: `outside/h299/` on `eid-outside/eid-1/outside-h299-fields`.

**What I saw.** The capture queue is one queue a name (the key of `memory_capture_jobs.project` is the project's digest, or the digest, a `:` and the principal's term). A message that waits when the person sets, changes or takes out the `principal` stays in the queue of the name it was typed under. Under the new name no session reads it, `/eidnara-status` does not count it, `/eidnara-memory-mark drop-waiting` answers `Nothing Waits`, and nothing says that it is there. The README says the rule ("tries text already queued for the project under the same `principal`"); it says nowhere that a name set later leaves the earlier text unread, and its paragraph on `principal` reads the other way: "What was captured before you set it ... still belongs to the project." By the same README such a message can be dropped after 30 days.

It does not take a switched-off summarizer. In OpenCode it is enough to close the terminal before the last message was read for memory: a rule typed as the last line before OpenCode closes waits in the queue until the next session opens, and if a name was set meanwhile, that session is another queue's.

**The smallest story** (round 3, `bun story.ts s14 opencode <port>`, record `outside/h299/out/s14-oc.json`, 00:46 to 00:48 UTC):

```
e1  no name    typed "We always keep the zqwalk rule zq14q1 in mind." and closed OpenCode behind the answer
               store: 2 rows of the session in memory_capture_jobs, queue of the project, waiting
e2  alice      /eidnara-status: "**Memory:** Capture is on: Eidnara takes in what you say in this session for memory."
               (no word of what waits); 10 s later: list "1 memory of <root>" (the rule typed before it), search finds 1
e3  alice      a new session: the same; the block holds the earlier rule alone
e4  no name    /eidnara-status: "... 2 messages wait to be read for memory, the oldest since Dec 30, 2026, 12:47 AM.
               A long one counts as several. One that has waited more than seven days can be dropped once you have
               worked in this project with this harness for an hour."
               10 s later: list "2 memories", the rule zq14q1 is a memory of the project and stands in the block
```

So the rule was whole on disk all the time, and whether the person ever gets it back hangs on taking the name out again within the days the README names. In Pi the same story stored the rule before Pi ended (`s14-pi.json`: `done`, a project row that `alice` is served), so there the case needs a message that waits for another reason.

**The window in OpenCode** (story 19, one run each, the same build): the server closed 0 s behind the answer: the rule waits and is unread under `alice`; 1, 2, 4 and 8 s behind it: read, a project row. The scripted model answers in milliseconds, so the window here was under a second; with a model that takes seconds to read a message it is that long.

**The counts** (round 3, 39 runs). With the summarizer switched off for one step (stories 1 to 4, Pi and OpenCode): 8 of 8 runs left the rule typed in that step unread for as long as the name differed (in stories 1 and 4 it was read once the old name was back, and then owned as the reference says; in stories 2 and 3 it still waited at the story's end). With nothing switched off: `s14-oc` and `s19a-oc`, 2 of 2 runs in which OpenCode closed behind the answer. At the end of the stories, 18 queues in 14 runs still held 41 waiting rows under a name that the user file no longer held, 11 of the 14 runs in OpenCode (most of these rows are the last turn of a session, which OpenCode's close cancels and leaves waiting: `last_error` `cancelled`). Status answers of a session under the new name that said a word of them: 0. Four more OpenCode runs show the same with nothing switched off and no hurry to close: under the load of ten to thirty daemons starting at once the extraction had not run within 30 s, the step ended, and the rule stayed unread under the next name (`outside/h299/out-batch3-loaded/`: `s04-oc`, `s21-oc`, `s16-oc-r`, `s23-oc-r`; each was run again alone for the table).

**Beside the recorded decisions.** D108 of `docs/DECISIONS.md` keeps a message that waits in another project for 30 days and names as a known limit that "No notice comes ahead of the 30 days"; D134 has the status name what capture gave up on for a week behind the loss, one count "for all projects, harnesses and principals". So the person is told once the message is gone, under any name, and not while it can still be read. For another project that is small, since the person reads it by going back there; for a name that was set, changed or taken out, nobody goes back unless a surface says that something waits there.

**Where it stands.** `crates/memory-store/src/memory_capture.rs` (`CaptureSource.project`: "What stands behind a `:` is the principal"; `unprepared_of_harness` and the status count read one key); `docs/host-wire-protocol.md` Section 7.9 ("Within a project and harness there is one queue, with its lease, for each principal that a route names, and one for the routes that name none. ... only a route of that queue leases, extracts or publishes it"); `packages/opencode-plugin/src/shared/memory-capture.ts` (`waitingStatusText`); README, the paragraph "To keep the statements captured from your sessions apart".

**What I would change.** In rising order of size, each of them the lead's to weigh:

1. One sentence in the README's paragraph on `principal`: what still waits is read only under the name it was typed under, so look at the count in `/eidnara-status` before the name is set, changed or taken out.
2. The status of a session with a name also says how many messages of its project and harness wait under no name. The project's queue is nobody else's: what comes of it are the project's rows, which every name is served. (A count of another name's queue is another matter and I would not show it.) **Prototyped** on the seat's branch, commit `c29a300b4` (4 files, the daemon's `session.status` gains `waiting_under_no_name`): in the same stories the status of the named session says `2 messages typed here with no name set ("principal" in your eidnara.jsonc) still wait to be read for memory, the oldest since Dec 30, 2026, 1:25 AM. A session with a name does not read them: a session with no name does, and what comes of them is kept for the project. Unread, each can be dropped once it has waited more than 30 days.` Status answers of a named session that say what waits under no name: 0 of 6 on the tip, 6 of 6 on the prototype (s01 in Pi and OpenCode, s14 in OpenCode, one run a build, 01:24 to 01:26 UTC); under `bob` with messages of `alice` waiting the sentence is absent in 4 of 4; under no name the old count stands. The request `OUTSIDE-explore-name-prototype` has its checks.
3. A route with a name may also work the queue of no name of its project and harness, and what it reads there is stored as the project's, as it would have been. That closes the case "no name for a month, then a name" whole; it changes the sentence of Section 7.9 quoted above, and under it a message typed with no name is sent to the model with the key of a session that has a name, as it is today between two sessions with no name.

**Limits.** Two rounds on one host with a scripted model; the 7 and the 30 days were read in the README and in D108 and not waited for, and the notice of D134 behind a drop was not run. Story 19's window is one run a delay.
