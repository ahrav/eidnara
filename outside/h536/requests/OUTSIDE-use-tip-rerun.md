OUTSIDE use: the cells run again on the default branch behind #2721 (`3f0574875c`): L2 and L2b now keep the reference, 10 of 10 each, and the 24 other cells read as before

## What I need

Nothing. This is an outside seat's run for the lead. The ruling of 12:44 UTC on the first part of the table says of L2 and L2b at the tip "no run has yet repeated them there": this is that run.

## What I have

Seat h536 (use, ergonomics), for the source's statement O4.5. Build: the default branch at `3f0574875cd0…` (the tip at 12:37 UTC, which holds #2721), `cargo build --release -p daemon --bin eidnara-host --locked` (program sha256 `73a5affafd863e3ff4b28f427e7ea620d6f3f44c9804ed342dfcfb04939b4d6a`), `bun run payload:release` with the same eight locked inputs (payload-manifest digest `048671680c8f…`), a daemon and a data root of its own, host x86_64, 12:39 to 12:44 UTC. The rig is the one of the table; its one change is that a `retire` of `host_references` names `order`, that of the host's newest hand-in of the key, as #2721 asks. Records: `outside/h536/records-tip-3f05/` on the seat's branch.

| Cell | `309d646ecd` (before #2721) | `3f0574875c` (behind #2721) |
| --- | --- | --- |
| L2, a `retire` that stopped gateway A takes up behind its client's cutoff, the access granted again meanwhile: reference stands at the end | 0 of 10 | 10 of 10 |
| L2b, the same with A's input closed | 0 of 10 | 10 of 10 |
| Gateway A's late answer and its log line | `{"outcome":"written","key":"docs/plan-7","revision":7}`; `"outcome":"written","form":"retire","duration_us":7860,"wait_us":27` | `{"request_id":"w-3","outcome":"changed","key":"docs/plan-7","revision":7}`; `"outcome":"changed","form":"retire","duration_us":3033,"wait_us":28` |
| T1 to T4, L1, L2c, L2d, L2e, L3, L4 (5 runs), R1 to R3, R6, R7, V1, M1 to M4, TM1, A1, D1, B1: the three readings (gap, once, absent) | as the table's parts 1 and 2 | the same in 24 of 24 |
| B1's counts | Find 1: 32 results, 28 of deleted records; Find 2: 12, 7; Find 3: 5, 0 | equal to the digit |

So the late line carries order 1, meets the hand-in of order 2 and changes nothing, on a real gateway whose process was stopped, with its input left open or closed. The cells on memory off and on again, the archive, the stopped daemon and version 1 read as before: the first Find behind the return names the deleted record's pair in 8 of 8.

**Three cells that are new at this tip.**

- N2, the host whose count of hand-ins fell back, doing what the section on a `write`'s request now says. Hand-in at order 5: `written`. The host restarts, counts from 1, its record is deleted: `retire` at order 1 -> `{"outcome":"changed","key":"docs/plan-7","revision":7}`, which names the pair that the host sent, and a Find still names the pair. By the row `changed` and the section ("at an `order` above every order that it can have sent for it, answered or not, and leaves room below 2^53-1") the host sends a `retire` at order 2^40: `written`. The record made anew at revision 8 and handed in at 2^40+1: `written`. Two sends where R6 took four tries of a `refer` on the earlier text; the store is level.
- R6 at this tip, with the host not yet doing so: the `retire` at the fallen count's order 1 is `changed` and takes nothing out, and the `refer`s of the new record at orders 2 to 5 are `changed` with `docs/plan-7@7`; order 6 is `written`.
- N1, a `retire` with no `order`, as the contract gave it until 11:17 UTC today: `{"request_id":"w-3","refusal":"malformed_request"}`; the pair stays found until a `retire` with `order` 1, which is `written`. The word that the gateway's log gives for it is the subject of `OUTSIDE-use-fault-word`.

**What is left of what I filed, by the lead's rulings and this run.** The late `retire` is cured at the tip, and the seat's run agrees with the code and the tests that the ruling names. The sentence for the row `unavailable`, the sentence for the client rule and the prototype in the gateway are not proposed any more; the branch keeps them as the record that the ruling names. Five sentences of the branch's first commit still fit the tip's text and are the ones that the rulings send to row 765 and to #2734: for a `refer` in the rows `changed` and `missing` (one and two), the one in the row `denied` on a binding made while memory was off, and the one in the README's paragraph on a host's references. They stand as a patch against `3f0574875c` in `outside/h536/doc-sentences-on-3f0574875c.patch`, for whoever carries those rows; the result of the tests that read the two documents with that patch applied stands in `OUTSIDE-use-result`'s addendum.

**What this run does not establish.** One run a cell at this tip but for the loops; one machine; the late take-up by SIGSTOP alone.
