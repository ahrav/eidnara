OUTSIDE explore: three stores meet their own loss in three ways, and the Memory Store is the one that is not looked at: a missing store is made anew without a line, a damaged page costs a session three bare requests before a word (a 5 ms check at its open finds 4 of 4)

## What I need

Nothing. This is an outside seat's finding for the lead, from the rows B2, B3, B10, B11, C5 and C6 of `OUTSIDE-explore-table-2.md`, with what the built system suggests.

## What I have

Seat h268 (explore, system), host x86_64, tip `bdfe76a8f`, release build, 29 December 2026; rig and week as in `OUTSIDE-explore-table-1.md`. Each lab is an equal copy of the week's stopped root with one thing changed before its first start. The fixture host's labs read every surface (`surfaces/<lab>.json`); the same change was then started on the product's own daemon (`eidnara-host start` of the built payload, `lab/run-real2.sh`, `evidence/real-daemon/real2-j<lab>.txt`) with `eidnara-host status`, three Finds and their Reads through `eidnara-host gateway`, and the daemon's whole log.

**Side by side.**

| store | what was done to it | found at the start | the daemon's log | `eidnara-host status` | what a reader is given |
|---|---|---|---|---|---|
| search family | its database cut to 0 bytes, a page overwritten, a table emptied (7 labs) | yes | `search lifecycle rebuild required: Corruption`, completed in 0.31 to 0.34 s | healthy | as before |
| Kernel store | one leaf page of `decisions` overwritten (`k10`, `jk10`) | yes, in 0.02 s | `kernel store open failed after 0.02s: kernel store identity could not be established safely: ".../kernel.sqlite"; to run without it, close every harness, stop the daemon, move the kernel directory aside, ...` | `"ok":false,"reason":"kernel_unavailable"`, `readiness.kernel=fail` | told on every surface: Pi's notice "Eidnara's project memory is off: this build cannot use the Kernel store (kernel_unavailable: store_unsupported)", the list "Memory is unavailable because this build cannot open the store; run the doctor check.", Find `"outcome":"unavailable"` |
| Kernel store | `admission_decisions` emptied, 505 rows (`k06`, `jk06`) | no | `claim sources blocked: Publish { object_id: "mem_06d06ef7...", error: UnadmittedSource { ... } }`, repeated | healthy | nothing, as if there were none: no block, the list "has no memory to list", the status "Memories: 0", every Find `{"source":"memory","outcome":"complete","freshness":"current"}` with 0 results (32 of 32; on the product's own daemon 3 of 3) |
| Memory Store | `store.db` removed (`m05`, `jm05`) | no | no line: the log of `jm05` holds the same five lines as the control's | healthy | new sessions as before; each folded session's next request is its whole transcript (61 messages for 32 and 35) with no `<project-memory>` block and no `<session-history>`; gone for good: the agent's 2 notes, and whatever waited to be read for memory |
| Memory Store | one leaf page overwritten: of `tags` (`m12`, `jm12`), of `history_segments` (`m13`), of `cache_state` (`m14`, `jm14`) | no: 0.76 s as the control | `m12`, `m13`, `jm12`: no line. `m14`, `jm14`: `memory_reviewer facts sample failed: store: storage backend: database disk image is malformed`, every 5 s | healthy | new sessions as before; the session whose rows lie on the page is sent its whole transcript with no block and no history at each request |

**What the person is told in the last two rows.** In `m05` Pi said, of the folded session: "Eidnara's memory and project documents do not fit this model's context window beside this session, so its requests go out without them. They can come back with a later message or once a compaction has made room. A smaller memory.injection_budget_tokens, or fewer or shorter files in project_docs.files, makes them take less of it." That is true of the request and names the wrong cause: the summaries that made the session fit are gone with the store. In `m12` Pi said nothing at the first and the second bare request and at the third: "Eidnara could not prepare the last three requests of this session, so they went out without its new summaries and memory. The conversation itself stays as it was. Where a message in it is the cause, a new session has both again. Eidnara's log has the reason." The plugin's log has it (`rust transform failed; serving the input unchanged: store: store: storage backend: database disk image is malformed (transform_failed)`); the daemon's log has no line. The notice guesses at a message as the cause; here it is a page of the store, which stays as it is: nothing in the product repairs or replaces it, so every later request of that session goes out bare as well. OpenCode's own notices were not recorded by my driver.

**Two things a caller holds that change when a table of the Memory Store is merely empty** (no damage; the tables are filled again as sessions go on).
- `tags` emptied (`m03`): the next request of each folded session carries every message under a new tag number. P1's 29 messages went out as `§2§` to `§30§` where the control's went out as `§29§` to `§57§`, O1's as `§2§` to `§35§` for `§24§` to `§57§` (the raw requests: `model-requests-m03.jsonl`, phase `rd:pi-folded`, against `model-requests-c1.jsonl`). The tags are the ids by which the agent's `eidnara_reduce` names messages, and they stand in what the provider cached of the conversation.
- `history_segments` emptied (`m02`, and `rf02` for what follows): Pi's folded session is sent the same `<session-history>` as before, from the composed text in `cache_state`, while `session.status` reads `history_segment_count: 0` and the search inside the session no longer returns the summary; OpenCode's is sent the whole transcript with no block. Both get their summaries again at the session's next fold, by one summarizer call from the transcript (P1: 0 to 5 segments, O1: 0 to 4).

**The measurement behind the idea.** SQLite's own `PRAGMA quick_check`, run on a copy of each stopped store (`tools/quick-check.ts`, `evidence/quick-check.txt`; Bun 1.3.14's SQLite, each figure the second call in a process, the first took 270 to 350 ms with the driver's own start):

```
state0 store.db (3,358,720 bytes)          quick_check: 4.7 ms: ok
state-m12 store.db (page of tags)          quick_check: 5.9 ms: error: database disk image is malformed
state-m13 store.db (page of history_segments)  5.6 ms: error: database disk image is malformed
state-m14 store.db (page of cache_state)       5.3 ms: error: database disk image is malformed
state-m06 store.db (page of an empty table)    5.3 ms: error: database disk image is malformed
state0 kernel.sqlite (6,823,936 bytes)         7.3 ms: ok
state-k10 kernel.sqlite (page of decisions)    7.8 ms: error: database disk image is malformed
```

4 of the 4 damaged Memory Stores are found in about 5 ms, the fourth being a page that no reader met in the lab (`m06`: every surface as before, no line anywhere).

**What I would change.** One rule for the three stores, which two of them already keep: a store says at its open what it found, in the daemon's log and in `eidnara-host status`. For the Memory Store that is two lines and one check: (1) a line where the store is made anew beside a Kernel store that already holds commits ("no Memory Store stood here; sessions' summaries and notes begin anew"), since that pair can only come from a loss or a partial restore; (2) a `quick_check` at the open, and on its failure the Kernel's own kind of answer (a `readiness` check that fails, a notice that names the store and the file), in place of a session that learns it three requests in. For `admission_decisions` the smaller point is the answer's word: a Find that is served from a Kernel whose claim sources are blocked on `UnadmittedSource` for every memory answers `complete` and `current`. I built none of this; the check's cost is measured above, on stores of 3 to 7 MB.

**Limits.** One run a lab. The damaged pages were chosen by table from `dbstat` (a leaf of the named table); other pages, a damaged index and a damaged write-ahead log were not tried. A store emptied or damaged by hand is not a store that a crash left: seats h83, h121 and h122 took those. The check was timed outside the daemon, on a warm page cache; a store of gigabytes was not timed. `admission_decisions` emptied whole is a made-up state, and I do not know a road of the product that reaches it.
