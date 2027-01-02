OUTSIDE explore: a host that lost its session's name is refused every offer while the lost name's parts wait, and eight such readers stop capture in every workspace of the daemon

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h716 (explore, fields), for the second clause of the source's statement O4.2, "capture keeps what a host handed in". Filed 13:11 UTC on 2 January 2027. Every answer below is one that `docs/portable-contract.md` allows; the run shows where its sentences leave a host with no act, and a reader's words are not taken for as long as that lasts. I cannot see whether an earlier seat filed the same (h340, h501 and today's h706 are nearest by their lines); the lead knows.

**The run.** Default branch at `41390cbc6598192a1b0969810e7de421b24ae880`; the host program is the tip's own build (`eidnara-host`, sha256 `470c5607…576f4`, release profile with debug assertions, kept aside); the test program is my branch's (`eid-outside/eid-1/outside-h716-fields`, file `crates/daemon/tests/portable_build/h716_fields.rs`). Real processes: daemon and `gateway` under a data root of the run's own, a made-up host, no model (the host's model is a few lines of the test). Host x86_64. Commands, each one run:

    H716_ARM=tip H716_HOST_BIN=<the tip's eidnara-host> CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test --release --locked -p daemon --all-features --test portable_build h716_q_ -- --ignored --nocapture --test-threads=1
    (the same with h716_r_, h716_k_ and h716_l_)

Rows: `~/research/outside/records/tip-q-run1.tsv`, `tip-r-run1.tsv`, `tip-capture-run2.tsv`, and the log of `h716_l_`; on the branch under `outside/h716/records/` at my end.

**What holds (for the statement).** One binding of version 2 (`capture`, `infer`, `find`, `read`; workspace `ws-h716`, principal `reader-1`, session `s-1`), three parts, of which two are the user's. Word for word:

    first-offer                 offer=accepted  pieces=1 messages=3  results=taken,expired  kept=harbor=1[c17689@1],ledger=1[9358f6@1]
    all-again-same-session      offer=accepted  pieces=0                                    kept=harbor=1[c17689@1],ledger=1[9358f6@1]
    half-again-same-session     offer=accepted  pieces=0                                    kept (the same)
    all-again-behind-a-restart  offer=accepted  pieces=0                                    kept (the same)
    same-text-new-ids           offer=accepted  pieces=1 messages=2  results=taken,expired  kept (the same)
    all-again-new-session       offer=accepted  pieces=1 messages=3  results=taken,expired  kept (the same)

A host that restarts with no list of what it offered, one that lost half of it, one whose answer was lost (`results=taken,expired`: the same `result` sent again takes no second effect) and one that hands the same words in under two names (new ids, or a new session name) each leave one record a statement, the same key at revision 1. Under two names the host is handed the work again, one piece each, so it pays its model twice and the store keeps once. A host that dies with a piece in its hands: the next host of the same session name is answered `idle` at 0 s and `work` at 10 s (the lease said `lease_ms=180000`), and the statement is kept once.

**What does not hold.** A session that handed in parts and asked for no work, and whose name the host then lost:

    lost-session-fills            accepted_parts=1024  then=unavailable
    next-session-same-reader      offer=unavailable    work=idle
    next-session-offers-again     offer=unavailable
    next-session-behind-a-restart offer=unavailable                      (the daemon stopped and started in between)
    another-reader-same-workspace offer=accepted  pieces=1 messages=1 results=taken,expired

The 1,024 parts of `s-lost` wait (32 offers of 32 parts, about 60 bytes each). The host's next session for the same reader, `s-next`, is answered `unavailable` to its `offer` and `idle` to its `work`, also behind a restart of the daemon. Nothing that this reader says from then on is taken by `capture`. An explicit `write` of `memory` is `written` meanwhile, and another reader of the workspace is served. Then seven more readers lose their session names the same way:

    another-lost-session  reader-3 .. reader-9   accepted_parts=1024 each  then=unavailable   all=8192
    a-reader-of-another-workspace   offer=unavailable  pieces=0  then=idle  kept=harbor=0[]

At 8,192 waiting parts a reader of another workspace (`ws-h716-far`, `reader-far`), who never handed in a part, is answered `unavailable` to a first `offer` of one part. A principal is a name that the host states at Bind, so one host program of one workspace can reach that count alone, with eight names and about half a megabyte.

**How long, and what ends it.** By the document: "A part that has waited more than seven days for extraction can expire unread." I did not wait seven days and no test of mine moves the clock. Short of that, in the run `h716_r_`, by a host that still knows the lost name:

    lost-name-cancels-a-piece   work taken   offer-next=unavailable
    lost-name-refuses-a-piece   work taken   offer-next=unavailable
    lost-name-reads-a-piece     work messages=1 taken   offer-next=accepted

Handing a piece back as `cancelled` or as `refused` gives no room. Reading a piece with a model does, by the parts of that piece, and behind a `refused` a piece holds one part, so the host pays up to 1,024 calls of its model to clear what it never wanted read. The operator's one act that takes waiting parts is `workspace delete-memory`, which takes the workspace's memory with them.

**The sentences.** None is contradicted; together they leave this host no act. "At most 1,024 parts wait for one workspace and principal, those of all its host sessions and of the product's integrations together, and 8,192 for all workspaces of one daemon. An `offer` that meets either bound has handed in its parts up to it and answers `unavailable`." The action for `unavailable`: "where parts of this host session wait, ask for `work` and hand back its results ahead of sending the `offer` again", which says nothing to a session none of whose parts wait. "To ask for work on parts it handed in before, a host that comes back binds to the same store, workspace and principal with the same `host_session`." "No request withdraws a part." By the first sentence the product's own integrations share both bounds; I ran no Pi or OpenCode session against a full queue, so whether their capture stops too is not established by a run (the route's code answers `queue_full` from the same `enqueue`, `crates/daemon/src/memory_capture.rs`, `CaptureEnqueue::Full`).

**Against O4.2's second clause:** what the host hands in under its next session is not kept, and what it handed in under the lost name is kept and never read. A host gets there without any fault of the build: a session name made of a process id or a random number, a transcript offered whole at each start (which is safe under one name, since a part handed in again takes no effect), and a few ends ahead of the first `work`.

**How other fields hold a queue whose consumer forgot its name, and what I would change, small.** A message queue gives a dead consumer's messages to the group's next member behind a visibility timeout; a kernel's listen queue under load drops the oldest half-open entry to admit a new one; a job scheduler expires what nobody claimed. Each of three would end the dead end; the first is the smallest.

1. Admission: where a bound is met, an `offer` takes the new parts and gives up as many of the oldest waiting parts of sessions of that reader that no binding holds (for the daemon's bound: of any reader). The fresh words of a session that is there are worth more than unread words of a name that nobody binds. The answer stays `accepted`; the contract already says of it that it "does not say which parts were queued".
2. Or a shorter life for a part whose session no binding has held for an hour than the seven days, stated with the other times of the build.
3. Or one sentence and one act for the host: the action for `unavailable` says that parts of another session name of the same reader can hold the bound, and the operator gets an act that drops the waiting parts of one session name without the workspace's memory.

Whichever is taken, the daemon's bound of 8,192 should not be reachable from one workspace: a share a workspace, or the first change applied across readers.

**Limits.** One run of each; one host; parts of about 60 bytes; the bounds were reached with no work asked, which is the worst case and not the common one. Not run: seven days; Pi's and OpenCode's capture at a full queue; the tool mode (it has no `capture`); a build other than the tip's.
**Added 13:32 UTC, from `docs/host-wire-protocol.md`, which I read behind the filing, and from second runs.** The daemon's own document states both bounds and more than the contract does: "Limits are 1,024 pending sources per project, counted apart for each principal and for the routes that name none, and 8,192 overall. The overall limit is shared by every project of the data root, so the routes of one project that name eight principals can fill it for all." So the reach into other workspaces is a stated property of the daemon and no new fact; my row `a-reader-of-another-workspace offer=unavailable` shows it through the gateway, where the contract's words for it are "8,192 for all workspaces of one daemon". The same paragraph sets the length: a pending source "can expire once more than seven days have passed since its first enqueue ... The seven days hold where a route of that queue has asked for work with a `memory.capture.next` an hour or longer before ... Until then the 30 days hold". So for the reader of my run the refusal lasts seven days where the host's next session keeps asking for `work`, and thirty where it does not; the contract's document names the seven alone. And of the product's own harnesses it says "Unacknowledged input must remain available for retry": the OpenCode plugin's checkpoint throws "Memory capture checkpoint not accepted (queue_full)" and acknowledges nothing (`packages/opencode-plugin/src/shared/memory-capture.ts`), so a Pi or OpenCode session meets the same refusal and offers again later; I ran neither. What stays new in this finding is the host that lost its session's name: the gateway gives work by session name, `cancelled` and `refused` give no room, no request withdraws a part, and the action for `unavailable` has no word for it. Second runs of `h716_k_`, `h716_q_` and `h716_r_` at 13:31 UTC: each row equal to the first run's.
