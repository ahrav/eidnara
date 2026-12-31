OUTSIDE explore: a Find gives a memory marked stale the place its words and its age earn: from 32 newer stale memories that hold the word, no Find of it returns a live one

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h469 (explore, fields), host x86_64, default branch at 77cc66a2066f25e6b247a503f3099ffd30109e1d (the kernel, the daemon and the gateway of that commit, release builds). Statement O3.1: a supersession that reaches a record's label and not the cut ahead of the answer, on the portable road.

**What I saw.** The gateway cuts its ranking at the limit and only then looks up each result's key and caution (`crates/portable-gateway/src/find.rs`, the doc comment of the function that searches the sources: "Both make one list, cut once at the limit ([`ranking`]). The keys and the labels of a source's rows in the cut are looked up on its own route ([`keys`]). ... A memory that the cut leaves out is not looked up"). So a memory that the store holds as stale is ranked as any other: by the count of the query's terms it holds, then newest first. A Find takes a limit of 1 to 32 and has no way to read on behind its cut. Where as many stale memories as the limit hold the word and are newer than a live memory that holds it, every place is theirs, each with the label `outdated`, and the report says `complete`.

**The run.** `crates/daemon/tests/portable_gateway/h469_dead_rows.rs` on the branch `eid-outside/eid-1/outside-h469-fields` (commit 9de518605a), kind `stale`: eight live memories `liveterm record <n> version 1`, the oldest rows of the workspace; then memories `liveterm of the row stale-<n>`, each marked stale by the product's own event (`{"op":"disposition","object_id":...,"event":"mark_stale"}` through a plugin's route); the tree's fixture daemon and the gateway library's `Gateway::find`; the query `liveterm`. Built with the kernel of the measurement commit, which is the default branch's. Command:

`EIDNARA_DIRECT_HOST_FIXTURE_BIN=target/release/examples/direct_host_fixture H469_KIND=stale H469_STAGES=0,4,8,16,24,32,80,800 cargo test --release --locked -p daemon --test portable_gateway h469_dead_rows_table -- --ignored --nocapture`

Results of one Find, as live memories and memories labeled `outdated`; every report `complete`; each cell's count of results was the same in all of its 21 Finds, and the labels are read from the last:

| memories marked stale | limit 8 | limit 16 | limit 32 |
|---|---|---|---|
| 0 | 8 live | 8 live | 8 live |
| 4 | 4 live, 4 outdated | 8 live, 4 outdated | 8 live, 4 outdated |
| 8 | 0 live, 8 outdated | 8 live, 8 outdated | 8 live, 8 outdated |
| 16 | 0 live, 8 outdated | 0 live, 16 outdated | 8 live, 16 outdated |
| 24 | 0 live, 8 outdated | 0 live, 16 outdated | 8 live, 24 outdated |
| 32 | 0 live, 8 outdated | 0 live, 16 outdated | 0 live, 32 outdated |
| 80 | 0 live, 8 outdated | 0 live, 16 outdated | 0 live, 32 outdated |
| 800 | 0 live, 8 outdated | 0 live, 16 outdated | 0 live, 32 outdated |

One line as printed: `h469 version=1 kind=stale made=32 seeding_s=0.0 find=term-32 results={32} outdated=32 outcome="complete" gap=null first_ms=1.981 median_ms=1.865 least_ms=1.822`. A binding of version 2 answers the same at 0, 8, 32 and 80 (`tip-stale-v2`).

**The sentences of the documents it touches.** No sentence of the contract is contradicted: "Scoring is the provider's and may change between builds", and the two guarantees of the ranking hold in every cell. What the run shows is where the contract's own advice ends. The caller's action for `outdated` (`docs/portable-contract.md`, the table of the caller's actions): "Use it as history, and look for the current fact before relying on it." The client rule for a task that starts again: "on `content` with the label `outdated`, it treats the record as history. If it still needs the current fact, it may send a Find with the saved query." At 32 stale memories that Find answers 32 outdated records again, at any limit, and nothing in the answer tells the caller that a live record holds the word. The tool mode hands the same words to a model (`crates/portable-gateway/src/tools.rs`): of a label `outdated`, "Use it as history, and look for the current fact before relying on it", and of a complete answer with results only "Fewer results than `limit` means that no other unexpired record of the bound workspace that this server can read matched", which says nothing of an answer that is full. The product's own tool is described otherwise (`README.md` lines 180 to 181: the tool "can still return it, behind the rules that are not stale"), so the two roads of one store order a stale rule differently. No case of the conformance suite holds a stale record's place either: `crates/portable-conformance/fixtures/label-cautioned.json` asks three records of one word with a limit of five and checks their count and their labels.

**What I would change.** The build may rank a record that the store holds as stale behind the ones it does not; the contract leaves the scoring to it, and the second guarantee (a record that holds no term never precedes one that does) is untouched. It needs the caution ahead of the cut, and two places can give it: the daemon's matching page, which ranks the rows it hands over and knows their dispositions, could carry the caution with each row as it carries the labeled mark; or the gateway could look up the cautions of more rows than its limit and cut again, inside the bound of lookups the contract already states. Either way the scan's early stop has to follow: today it reads no further page once it holds `limit` records that hold every term of the query, and with stale records last it would have to count the ones that are not marked stale, or a `complete` report would vouch for a cut that an older live record could still change. Beside it, or in its place for release 1's builds: one sentence under the caller's action for `outdated`, that a Find of the same words can answer outdated records alone and that more specific words are the way to the current fact.

**Limits.** The fixture daemon and the gateway library, not an installed product; one query term, which every memory holds once; the stale memories newer than the live ones. Where the live record holds more of a query's terms than the stale ones it stands first, whatever their number. I built no prototype of the ranking: the cut and the lookup stand in the gateway, the page's ranking in the daemon, and the scripted provider of the conformance suite would have to follow.

**Beside the other findings of this seat.** `OUTSIDE-explore-stale-marks-take-every-place` is the same mark on the search of a standard installation, where the tool does put stale rules last and loses the live ones behind a cap of 64. The two are one shape: the mark is read behind the cut.

**What I built for it after all: the tool mode's words.** The commit "Prototype (outside seat h469): the tool mode says where a Find's answer is full of records marked stale" (4dbe7d50b8) on the branch changes no ranking. In `crates/portable-gateway/src/tools.rs` a complete answer that holds as many results as the call's `limit`, each labeled `outdated`, gets a sentence of its own in the second text block. A tool server on the fixture daemon, one live record of a word and three newer ones of it marked stale, `memory_find` with the limit 3 (`cargo test --release --locked -p daemon --test portable_gateway -- tools::a_full_answer_of_stale`):

| | results | the second block |
|---|---|---|
| the default branch's `tools.rs` | 3 `outdated` | "Read each result you use with `memory_read`, its `source`, `key` and `revision` unchanged. Fewer results than `limit` means that no other unexpired record of the bound workspace that this server can read matched." |
| with the prototype | 3 `outdated` | "Read each result you use with `memory_read`, its `source`, `key` and `revision` unchanged. Every result is marked stale and the answer holds as many results as `limit`, so a record that still holds may stand behind them: this search returns the same records again. Search with words that the current fact would hold and these records do not." |

With the limit 4 the live record is the fourth result and the block is the usual one in both. The case fails on the default branch's `tools.rs` (`0 passed; 1 failed`, the first row's sentence in its message) and passes with the prototype; the gateway crate's unit tests `43 passed`, the daemon's tool-mode tests `30 passed`, clippy of the gateway crate and of the test program with `-D warnings` exit 0, `cargo fmt --all -- --check` exit 0. It serves the tool mode alone; a host that speaks the contract's lines gets the same from one sentence under the caller's action for `outdated`. The README's sentence on the second block ("for `complete`, by whether the answer holds a result") would gain a clause.
