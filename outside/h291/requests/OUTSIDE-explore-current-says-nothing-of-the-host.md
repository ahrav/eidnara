OUTSIDE explore: a reference's report said `complete` and `current` where the host's document had changed, moved, closed or gone; with twelve lines it says `stale`, a word every client of version 2 reads

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h291 (explore, fields), statement O3.2. Branch `eid-outside/eid-1/outside-h291-fields` (cut from `64398ec5b`), debug build, x86_64. Before: the prototype at `389503b4f`. After: `3d12d5af7` (`crates/portable-gateway/src/lib.rs` +13 -2). The run, at each:

    cargo test --locked -p daemon --test outside_h291_roads -- --nocapture --test-threads 1

Before: `2 passed` in 9.24 s (21:34 UTC on 29 December), log `~/research/outside/both-run1.log`. After: `2 passed` in 9.23 s (21:46 UTC), log `both-run2.log`; the two logs differ in the word `stale` alone (and in one line that the later test adds). Then the test at `HEAD` of the branch, which prints the report in each state, once over the gateway's `lib.rs` of `389503b4f` put back for the run and once over the branch's (`report-before.log`, `report-after.log`, `1 passed` each, 21:47 UTC):

    before: h291 report of the references, the store not told, case B: "complete" "current"   (and the same line for C, D, E and G)
    after:  h291 report of the references, the store not told, case B: "complete" "stale"     (and the same line for C, D, E and G)

**What I saw, before.** The Find of the references answered the same report in every state that the test lays, word for word `{"freshness":"current","outcome":"complete","source":"host_references"}`: for the unchanged document (case A), for the one whose body and revision had changed (B), whose title had changed (C), that was closed to the reader (D), that was deleted (E), for forty references of which thirty-two were dead (G), and behind a restart of gateway and daemon (H). That is `current` in 5 of the 5 states in which the index was behind the host, each before the host told the store. The typed client read it as `Complete { freshness: Current }`, and the contract's row for `current` tells the caller: "Rely on the results as of the state the provider searched".

**Against the contract's own sentences.** "A later build that keeps an index of a host's records treats the index as a disposable copy: after a restart it reconciles the copy for records that changed or were deleted, and it reports `stale` for a source while the copy is behind the source's records that are visible to the binding" (`docs/portable-contract.md`, Records the host owns), and "`freshness` is `current` when the state that the word compares is not behind the source's records that are visible to the binding". A provider that keeps references can keep neither: no request tells it what the host's records are now, it cannot reconcile after a restart, and it never learns that a record stopped being visible to the binding. Both prototypes of a stored reference (h224's and this one) answer `current` by inheriting the candidates' report, which is right for candidates, since they are of this request, and wrong for a kept copy.

**After.** The report of the references carries `stale` in every answer, and the reports of `memory` and of `host_records` are as they were (`current` in the same run):

    {"request_id":"f","results":[{"key":"doc/h291identp03","label":"reference","revision":6,"source":"host_references"}],"sources":[{"freshness":"stale","outcome":"complete","source":"host_references"}]}
    typed client: SourceReport { source: "host_references", coverage: Complete { freshness: Stale } }

`stale` is a word of release 1 that "no build of it reaches", every client of version 1 and 2 decodes it, an unknown freshness already reads as it, and its row says what a pointer needs but for one word: "The source is behind its records that the binding may see: confirm with Read before relying on a result." The price: the unchanged document (case A) and the principal with no reference (case F) read `stale` too, since the provider cannot tell them from the others.

**What this does to the smallest ticket.** The word that tells a host to fetch and recheck can be the source's class (`reference`, in Bind's answer) with the report's `stale`, both of which the contract has: no new label is needed for a host that reads reports. The label `reference` of the first commit (9 lines in two crates) is then for a caller that sees a result without its report, and an older client reads it as `disputed` ("the call for the most caution"), which is safe and says nothing of fetching. The ticket's sentences: one that defines the report of a `reference` source ("always `stale`: the provider is not told what the host's records are"), and the row of `stale` gains "or, for a `reference` source, with the host's own fetch", since no Read serves the source.

**The idea from the other field.** An HTTP cache that holds a validator and may not store the body (`no-store` with an ETag) never calls its entry fresh: every use is a conditional request, and the answers are the four of the stub's fetch (same, changed, forbidden, gone). An NFS client does the same with a file handle, and `ESTALE` is its word for case E. The provider's part is to never vouch; the revalidation is the host's.

**What it could not do.** Tell a level index from one that is behind: a watermark that the host hands in with its `refer`s and names again at a Find would let the provider say `current` when both agree; Find has no member for it, and I did not build it.

**Limits.** One debug build, one host, one run before and one after at the whole file; the earlier runs of the prototype's test alone (21:31, 21:42) agree with "before" in these lines.
