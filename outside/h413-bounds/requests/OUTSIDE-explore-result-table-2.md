OUTSIDE explore: result table, part 2 of 2: the runs, the documents, the limits, what remains

## What I need

Nothing. This is an outside seat's result table for the lead, filed ahead of the result note. Part 1 holds the census.

## What I have

Seat h413 (explore, system; statement O2.3), 05:54 to about 09:50 UTC on 31 December, host x86_64 (`uname -m`), default branch at `408858314f`, branch `eid-outside/eid-1/outside-h413-system` (no pull request). Every run is a test on the branch that prints what the daemon answered; the lines stand under `outside/h413-bounds/runs/` and in `~/research/outside/h413/`.

**What I tried, what I saw, the count.** In process means the handler of the tip on a debug build (`cargo test -p daemon --all-features --locked --lib --no-run`, then `target/debug/deps/daemon-<hash> bounds_census --nocapture --test-threads 1`). Route 7 is the session's own; "foreign" is a route under the same session id at a second root, or at the same root for another person; "quiet" is a tenant of another root and another id that used nothing.

| run | what I did | what I saw, word for word | count |
| --- | --- | --- | --- |
| 1 parked page, in process | the foreign route sends its own pass, then page 0 of 3; the owner sends unpaged passes on the collector's test clock | foreign pass: `session_unresolved: this session is not open on this route; start a new session.`; foreign page: `{"next_expected_index":1,"ok":true,"staged":true}`; owner: `authority_transform_page_in_progress: transform is blocked until all transform pages arrive` | 421 bytes of one page hold the owner's passes 600 s; a page each 599 s holds them without end; 0 bytes of the session reach the foreign route; control (another id) 1 of 1 committed |
| 2 parked page, over the wire | the same through the managed client to a fixture daemon process, once with the ten minutes waited out | foreign pass: `terminal: host returned a terminal error (message redacted) (host.session_unresolved)`; foreign page staged; owner: `(host.authority_transform_page_in_progress)` at 0 s and at 300 s, `"committed":true` at 602 s | 2 sites of 2; 602.2 s on the process's own clock |
| 3 the owner's series | the owner sends page 0 of 2; the foreign route a page 0; the owner page 1; then a parked foreign page against a new series of the owner | the owner's page 1: `authority_transform_page_attempt_mismatch: transform page generation or envelope changed during collection`; its new series' page 0 and page 1: the same | 2 of 2 series of the owner ended; the daemon logs no line of an ended series |
| 4 a foreign series of one page | the store's one blocking thread is held; the foreign route sends a whole series of one page; the owner an unpaged pass | owner at once: `authority_transform_page_in_progress: …`; foreign, once the store answers: `session_unresolved: …` | the owner is refused for as long as the foreign route's lineage question waits |
| 5 64 series | 64 sessions of one tenant each park one page; then the quiet tenant | quiet tenant's page 0: `authority_transform_page_buffer_overflow: transform page staging exceeded the handler-wide byte cap`; its unpaged pass commits | 26,166 bytes staged of 134,217,728; the words name the byte bound |
| 6 128 MiB | one session stages 261 pages of 512,401 bytes | quiet tenant's page of that size: the same refusal; a short page is staged | 133,737,073 bytes in one series |
| 7 16 passes | sixteen admission permits held; the quiet tenant sends a pass | `queue_full: transform admission capacity is exhausted` | the places are taken by permits, not by passes |
| 8 seed collector | the owner stages seed batch 0 of 2; the foreign route a batch of its own | foreign: `session_unresolved: …`; the collector unchanged (`sessions=1 total_staged_bytes=213`); the owner's batch 1 applies | 2 sites of 2 refused ahead of the collector |
| 9 capture's bounds | eight readers at one root hand in 1,024 messages each; a ninth reader and a route of another root one message | each: `{"accepted":[],"state":"queue_full"}`; the ninth reader's status: `{"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}` | 8,192 waiting rows |
| 10 the deleted id | a holder makes `ses`, hands in a rule, deletes it; the next holder makes `ses` anew and hands in a rule | next holder's rule: `{"jobs":[],"state":"accepted"}`, status `pending: 0`, 0 rows: for another person at the same project behind 1 delete, and for a sixth project behind 5 deletes; control behind 4 deletes: a job and 1 row | 3 cases |

**The prototype** (`OUTSIDE-explore-collector-prototype`, and the request that follows it for the third rule): three rules in `crates/daemon/src/lib.rs`, no new refusal. With them runs 1, 3 and 4 read: the owner's unpaged pass commits behind a parked foreign page; the owner's series commits behind a foreign first page, which is answered `attempt_mismatch`; the owner's pass waits for the store and is not refused while a foreign series of one page waits behind its question. Runs 2 (over the wire) and the tree's library suite under them are in those requests.

**Each case in which the statement was not met** (O2.3: another user with the same directory and session name receives nothing, and two organizations use identical resource names, project paths and session identifiers without interference):

1. Identical session id, another root or another person: the second tenant's page takes the first one's passes for 600 s a page, and for the length of its lineage question with a whole series (runs 1 to 4; `OUTSIDE-explore-parked-page`, `-parked-page-wire`).
2. Identical session id and directory, another person, behind the first one's delete: the second person's typed rules are stored in no row and answered `accepted` (run 10; `OUTSIDE-explore-deleted-id-record`).
3. Identical session id in a sixth project behind deletes in five: the same (run 10).
4. Whatever the names: 64 series, 128 MiB of pages, sixteen passes, 8,192 waiting sources are one count for the data root (runs 5, 6, 7, 9; `OUTSIDE-explore-root-wide-counts`).

For the statement, in every run: the second tenant received 0 bytes of the first one's session (each of its passes and seed batches was answered `session_unresolved`), the seed collector and the session lane ask the lineage rule ahead of what they count, and capture counts its 1,024 under the reader.

**Each sentence of the documents that a run contradicts or leaves short.**

- `docs/host-wire-protocol.md:4305`: `authority_transform_page_in_progress` answers "an unpaged pass while a page series of its session is applying, another bound route has a live collection". Runs 1, 2 and 4 show it for a series that is not of the session: a route that section 7.2 refuses.
- `docs/host-wire-protocol.md:4265`: "A live collection from another route is left intact." It does not say that the other route can be one of another project or person.
- `docs/host-wire-protocol.md:4297` to `4308` (the errors of a transform): no row for `authority_transform_page_buffer_overflow` (runs 5, 6), and no number for the 64, the 128 MiB or the sixteen in section 7.10.
- `README.md:500`: "what was captured under a name is given to sessions of that name alone". Run 10: under the second name nothing is captured behind the first one's delete of the same session id.
- `README.md:1623`: says of a deleted session that "Eidnara takes no memory from what you type there until its daemon starts again" for a Pi that still has the session open; run 10 shows it for another person's new session and, behind five deletes, for every project, which `docs/host-wire-protocol.md:1332` says of projects alone.

**Decisions of mine that changed what stands.** I read the tip of my minute (`408858314f`) in place of the commit the checkout stood at (`ec3143933c`) and cut the branch there. The census commits hold tests alone; the prototype's product lines are commits of their own. The evidence stands on the branch under `outside/h413-bounds/` as well as in `~/research/outside/h413/`, because the machine ends with its files. I filed the wire run and the third rule as requests of their own and left the filed requests as they were.

**Limits.** Debug builds; the fixture daemon of the tree's tests, not the shipped `eidnara-host`; the Rust client, no plugin, no model. Each run once, but the in-process tests ran three times whole with the same lines. No timing was measured: what holds a pass's place for how long, and how often an honest second tenant's page meets the owner's pass, is not established. Of the census's 30 rows, 7 stand on a run of this seat, 1 (A3) on a run of its refusal alone, 2 on a test of the tree, 1 on an earlier seat's run, and 19 are read and not run; 24 of the 37 classes of the daemon's own declaration were not read.

**What remains as ideas, one line each.**

- The record of deleted sessions names the reader in place of the project (`crates/daemon/src/memory_capture/deleted.rs:79`): another person's new session of a deleted id is captured; not built.
- A share for a reader inside the 64 series and the 128 MiB, as capture has one; and a sentence of its own for the count (`lib.rs:13727`).
- The page collector's own word for a foreign page that it turns away: today `attempt_mismatch`, which a plugin answers with the series sent again (`transform-session-client.ts:2809`).
- The owner's first page still meets `authority_transform_page_in_progress`-like `in_progress` while a foreign series applies; the third rule covers the unpaged pass alone.
- One type for a share inside a total: eight pairs are written by hand, with ratios of 4, 8 and 32, and two of them say which level refused.
- The meter in a shared count (part 1, point 5): what one tenant can read of another's load from its own refusals; read, not run.
- The memos of failed commands and of named files are filed under a bare session id (`crates/daemon/src/memory_capture.rs:2219`): what a second holder of an id inherits was not followed.
