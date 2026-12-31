OUTSIDE explore: three counts of the pass path are one for the whole data root, and the 64th series is refused under the byte cap's words

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h413 (explore, system; statement O2.3), host x86_64, default branch at `408858314f`, branch `eid-outside/eid-1/outside-h413-system`, runs at `a34beef33f` (tests that print; no product line). Run: `cargo test -p daemon --all-features --locked --lib --no-run`, then `target/debug/deps/daemon-27aad867b4a70b2b bounds_census --nocapture --test-threads 1` (7 tests, 39.7 s); the lines stand in `~/research/outside/h413/run-bounds-tip.txt` and on the branch under `outside/h413-bounds/`.

**What I saw.** The daemon counts three things of the pass path once for the data root, with no share for a project, a person or a session, and none of the three stands in a document:

| bound | where | counted under | at the bound | what the one refused is told |
| --- | --- | --- | --- | --- |
| 64 page series at once (`TRANSFORM_PAGE_MAX_PENDING`) | `crates/daemon/src/lib.rs:1188`, checked at 1910 | the data root | the first page of each further session is refused; a series stands ten minutes behind its newest page | `authority_transform_page_buffer_overflow: transform page staging exceeded the handler-wide byte cap` |
| 128 MiB of staged pages (`TRANSFORM_PAGE_MAX_STAGED_BYTES`) | `lib.rs:1182`, checked at 1921 and 2014 | the data root; one series may take all of it | a page that does not fit is refused, and a series that passes the bound itself is dropped whole | the same words |
| 16 passes at once, 4 at work and 12 waiting (`TRANSFORM_ADMISSION_PERMITS`) | `crates/daemon/src/transform_unit.rs:212` to `217`, `admit_pass` at `lib.rs:11507` | the data root | the seventeenth pass is refused at once | `queue_full: transform admission capacity is exhausted` |

**The runs, word for word.** Route 12 is a tenant that used nothing: a root of its own, the session id `quiet`.

64 series: 64 sessions of one tenant at one root each send page 0 of 2 and no more (`{"next_expected_index":1,"ok":true,"staged":true}` for session 0 and for session 63). The coordinator then holds `pending_transform_count=64 total_staged_bytes=26166`. The quiet tenant's page 0 of 2: `authority_transform_page_buffer_overflow: transform page staging exceeded the handler-wide byte cap`. Its unpaged pass: `"committed":true`. A page 0 of the first root's session `ses`: the same refusal. So 26,166 bytes, 0.02 percent of the byte bound, refuse every session whose pass has to be paged, and the words name a bound that was not reached: `stage` returns `BufferOverflow` for the count (line 1913) and the handler has one sentence for it (line 13727).

128 MiB: one session's series of 261 pages of 512,401 bytes (`total_staged_bytes=133737073`, `pending_transform_count=1`). The quiet tenant's page 0 of the same size: the same refusal. Its page 0 of one short message: staged. Its unpaged pass: `"committed":true`. The loud session's own 262nd page is refused and its series is dropped (`pending_transform_count=0 total_staged_bytes=0`).

16 passes: with no place taken the quiet tenant's pass commits; with sixteen places taken, `queue_full: transform admission capacity is exhausted`; with the places free again it commits. The places are taken in this run by their permits and by no pass, so the run shows the answer and not how long a real pass holds a place.

**What the plugins do with the answers** (read, not run): `queue_full` is one of the codes "of a daemon that has no place or no time now" (`packages/opencode-plugin/src/hooks/context/module-transport.ts:609`), so the pass is declined and the consumer "serves its raw array for that pass, or its last applied output with the messages appended since" (`docs/host-wire-protocol.md:4310`). No line of the plugins names `authority_transform_page_buffer_overflow`; it reaches them as a terminal error of the pass.

**For and against the statement.** These counts interfere whatever the names are: two organizations on one data root with identical names are touched as two with different names are. Against: one organization's 64 stopped series, or seventeen passes of its sessions at one instant (a session that hands work to subagents sends its passes together), take a pass from the other organization's session, which used nothing. For: nothing of one organization reaches the other through them, and an unpaged pass is not touched by the two page bounds.

**The documents.** `docs/host-wire-protocol.md:4204` names the global admission and its `queue_full`, with no number. Neither 64 nor 128 MiB stands in `docs/host-wire-protocol.md`, `README.md` or `docs/portable-contract.md` (`rg -n 'handler-wide|buffer_overflow|TRANSFORM_PAGE_MAX_PENDING' docs/host-wire-protocol.md README.md docs/portable-contract.md` prints no line of them), and the error table of section 7.10.4 (lines 4297 to 4308) has no row for `authority_transform_page_buffer_overflow`. The capture queue's two bounds, by contrast, are written out with who can fill them for whom (lines 1339 and 1340).

**What I would change.** (1) The count's refusal gets its own sentence ("64 page series are under way"), one line at `lib.rs:13727`. (2) A series a reader, or a share of the 64 and of the 128 MiB for each reader inside the total, as capture counts 1,024 a reader inside 8,192. (3) The three numbers and their refusals in section 7.10 of the wire document, as the capture bounds stand there.

**Limits.** In process, on the handler of the tip; no plugin and no real build's daemon. What reaches 64 series or sixteen passes in honest use was not measured: a series stands for the milliseconds between its pages unless its sender stops, and a pass holds its place for the length of its units.
