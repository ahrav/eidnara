OUTSIDE explore: who honors the mark, counted by the compiler (390 reads, 125 functions, 60 gates, none wrong by field)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h382 (explore, system), for the source's statement O3.3. Host x86_64 (`uname -m`), default branch at `33bded449b`, debug build. This is the measurement of the bet: the transient mark is set once (`flat.transient = tools.marks(..) || answers.hold(..)`, `crates/daemon/src/wire.rs:454`), and every reader of a block's content has to ask it. Nobody had counted the readers.

**The instrument.** The compiler counts, not a search for words. I put `#[deprecated(note = "h382-census ..")]` on each field that holds content of a window's block: in `crates/memory-store/src/lib.rs` the `text`, `signature`, `data`, `input`, `output` of `BlockKind` and its `Media` and `Opaque` members, `ToolOutput.kind`, each member of `OutputKind`, `ResultBlock.kind`, each member of `ResultBlockKind`, `OpaqueBlock.source/raw/arc`, `MediaBlock.filename/source`; in `crates/daemon/src/wire.rs` `FlatBlock.bytes`, `content_hash`, `wire`, `text()` and `bytes()`. Then

```
cargo check -p memory-store -p daemon --lib --locked --message-format=json     (9 s on this host, exit 0)
```

Each warning `use of deprecated field` is one place that names a content field in a pattern or an access, so one read. The same trick on the doors of the mark (`FlatBlock.transient`, `kept`, `kept_input`, `kept_digest`, `shown_text`, `shown_outcome`, `TransientTools::marks`, `matches`, `without_results`, `TransientAnswers::hold`, `include`, `cut_from`) counts the gates. The attributes change no behavior: the whole in-process run of the daemon with them on is `4864 tests run: 4864 passed (3 slow), 19 skipped`. The patch, the two scripts and the tables are on the branch under `outside/h382/`.

**The counts.**

- 407 warnings in the library's production code (no `cfg(test)`), 17 of them patterns that bind nothing (`Media(_)`): **390 reads of content, in 125 functions of 19 files**. With the tests compiled in: 636.
- By file (reads, functions): `transform.rs` 106, 47; `codec/pi.rs` 79, 20; `codec/opencode.rs` 51, 10; `tail_hygiene.rs` 27, 5; `retained_size.rs` 25, 6; `wire.rs` 23, 10; `history_summarizer_chunk.rs` 17, 7; `codec/sidecar.rs` 17, 4; `lib.rs` 11, 2; `tool_outcome.rs` 10, 2; `memory_capture/failures.rs` 9, 3; `named_files.rs` 4, 2; `codec/json.rs` 3, 1; five more files with 1 or 2 reads each.
- **60 places ask the mark, in 11 files**: `FlatBlock.transient` 23, `TransientAnswers::include` 8, `TransientTools::matches` 6, `marks` 5, `kept_input` 4, `kept` 3, and 2 or 1 each for `kept_digest`, `shown_text`, `shown_outcome`, `without_results`, `hold`, `cut_from`.
- Of the 125 functions, 22 name the mark in their own body (67 reads) and 103 do not (323 reads).

**What the 103 do with the bytes.** I traced each to where its bytes go; two helper agents did `transform.rs` (40 functions) and the codecs (35), and I checked their tables against the code at the lines they named (`transform.rs:9052`, `9204`, `9648`, `8361`, `12805`, `3459-3466`; `lib.rs:17384`).

| what the function does | functions | reads |
| --- | --- | --- |
| asks the mark itself | 22 | 67 |
| stands behind a caller that asks (the summarizer's chunk, the tag's `source_bytes`, capture, failed commands, tail hygiene) | 13 | 48 |
| reads what cannot be transient (the user's typed text, the user-role continuation summary) | 5 | 7 |
| serves: decodes the harness's rows, or renders the response | 37 | 157 |
| takes a size, a shape, a boolean, or keeps an in-memory memo | 48 | 111 |
| keeps, logs or sends content of a transient block with no check | **0** | **0** |

So, for the statement: on the default branch no reader that names a content field keeps, logs or sends transient content. I count that as found, against what I expected (I expected a few).

**What a census by field cannot see, and what stood there.** A reader that takes a block or a row whole (a hash, a serialization, a clone), a reader of the harness's own rows (`serde_json::Value`), and a reader of `provider_extras` (the codecs copy a result part into `ResultBlock.provider_extras` as `rawAttachment` and `rawResultPart`; its readers outside the codecs are two booleans and the sizes). A third helper and I read those by hand: 21 places, of which 1 is wrong, the name of a row without an id, which is hashed from the answer that the row withholds (`OUTSIDE-explore-name-hashed-from-answer.md`, with tests that fail on the default branch and a prototype). The others are in order: the stored identity goes through `kept_digest`; served fingerprints are withheld at `transform.rs:3459-3466`; no production code formats a block or a message with `{:?}`; nothing serializes `FlatBlock`, `IngressMessage` or `TransformRequest` outside tests; logging is `reportln!` with ids, counts and codes.

**Held in memory, not written.** Counted while reading, not measured: the boundary's token cache keeps, for every tool result of a window and a listed one too, its SHA-256 and the outcome a durable result would show, up to the whole output or its first and last line (`lib.rs:21040-21046`, "The cache holds what a durable result shows, whichever list a route had"), until the block leaves the window or the session leaves the cache; the tag frontier memo keeps SHA-256(id, content hash) of every block (`transform.rs:9472`); served fingerprints of every block stand in the derived state. None has a write. A core file or a swapped page would hold them; I ran neither.

**The idea, and what the numbers say of it.** The bet's idea was to put a block's content behind two doors, one that serves and one that keeps, so that a reader that names neither does not compile. The census gives what such a shape would hold: of the 390 reads, 157 would name the serving door, 115 stand on a keeping road and are in order today (67 that ask and 48 behind a caller that asks), 7 read what cannot be transient, and **111 (28 percent) take content where a size or a shape would do**. On `FlatBlock` alone it is 81 reads: 38 ask, 8 gated, 3 never transient, 12 serve, 20 size. I did not build the two doors: they would change 126 places (81 and 45 in tests) and correct none, since no reader by field is wrong, and the one case that is wrong stands where no mark exists yet (a name made at decode). By the owner's rule a change that closes no present gap stays out, so I leave it as counted and not built. What the numbers do support is narrower and is in the other finding: no name is made of content that the route may come to withhold.

**The census as a tool for a later change.** It takes 9 seconds and one patch. A ticket that adds a reader of a block (a new summarizer view, a new source, a new log line) can run it and read whether its function is among the 103 that do not ask; the table says for each of today's 103 why that is in order.

**Limits.** One commit, the daemon's library alone (not `eval-core`, not the plugins, not the gateway, whose crate reads no block). The verdicts for the 103 are readings of code by three agents and me, not runs, but for the paths that the tree's own tests and the earlier seats' scans already walk. A struct expression of an enum's member is not reported by the lint, so constructions are undercounted, which does not touch reads.
