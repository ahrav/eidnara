OUTSIDE use: result table, part 1 (the path, the builds' answers, the day, the price)

## What I need

Nothing. This is an outside seat's result table for the lead, filed ahead of the result note.

## What I have

Seat h423 (use, usability; O3.2). Builds: the default branch's tip `4a6ff1b9eb` (a debug build of this checkout) and the pinned build of release 1. Host x86_64 (`uname -m`). Every run that sends a `refer` and has it taken is on the scripted provider (`ScriptedProvider::optional_operations().with_write()`), since no real build serves `host_references`. Records: `research/outside-h423/` on the branch `eid-outside/eid-1/outside-h423-usability`.

### A. The path from a fresh checkout to the first Find that names a pair I handed in

| step | what I typed or wrote | what I saw | stop |
| --- | --- | --- | --- |
| 1 | read the README for the source | `host_references` on 1 line (1332), `refer` on 0, no command | yes |
| 2 | `cargo test --locked -p portable-conformance --test references` (my guess for "the suite's own test") | 12 test names, `12 passed`, 0.46 s; no line, no pair | yes |
| 3 | `cargo test --locked -p daemon --test portable_build every_case_of_version_2_that_a_real_build_serves_passes_on_it -- --nocapture` (found by reading the test file) | `1 passed`, 121.25 s; the report is held by asserts and not printed | yes |
| 4 | a second repository in the README's form, `cargo run --offline --bin report` | with `with_write()`: 83 of 83 pass; with `both_versions()`: 41 pass, 42 not served, the ten `reference-*` files each for `Needed { source: "host_references", operation: Write }` | no |
| 5 | a line bridge over the scripted provider's typed interface, about 200 lines (`bridge.rs` 186, `first.rs` 26, `Cargo.toml` 16 on the branch); `cargo run --offline --bin first` | `{"request_id":"w-1","outcome":"written","key":"doc-1","revision":7}`, then a Find that names `doc-1` at 7 with `complete` and `stale` | yes: nothing published takes a line |
| 6 | the bridge as a program on standard input and output (`src/bin/gateway.rs`, 33 lines) and a host in TypeScript under Bun written from the contract's tables (`walk.ts`, 137 lines); `bun run walk.ts ../../../target/debug/gateway` | 20 lines sent, each answer as the sentences give it, at the first run; two runs equal | no |

Typed lines that the documents give toward a `refer`: 0. Stops: 4. Example request lines in the contract: 4 (`read`, `bind`, `reach`, `end`), of a `write`: 0. The scripted provider needed no `open` and no workspace statement ahead of a Bind (`cargo run --offline --bin needs`).

### B. What each build a person can hold answers (word for word; `out/pinned-p1.answers`, `out/tip-p1-v2.answers`, `out/tip-tools.out`)

| line | pinned build of release 1 | tip `4a6ff1b9eb` |
| --- | --- | --- |
| Bind, `"versions":[2]`, sources `memory` and `host_references` | `{"request_id":"b-0","refusal":"unsupported_version","versions":[1]}` | bound, version 2, capabilities `memory` (`find`, `read`, `durable`) and `host_records`; none for `host_references`, no `unsupported` |
| Bind, `"versions":[1,2]` | bound, version 1, `"capabilities":[{"source":"memory","operations":["find","read"]}]` | as above |
| `refer` | `{"request_id":"w-1","refusal":"malformed_request"}`; log `"fault":{"what":"no_operation"}` | `{"request_id":"w-1","outcome":"denied"}`; log `"outcome":"denied"`, no cause |
| Find of `host_references` | `"sources":[{"source":"host_references","outcome":"denied"}]` | the same |
| Read of it | `{"request_id":"r-1","outcome":"denied"}` | the same |
| `retire` | not sent | `{"request_id":"w-2","outcome":"denied"}` |
| Bind whose only source is `host_references` | not sent | bound, 100 of 100 (`bin/fan.sh 100`, 3 runs) |
| tool mode, `memory_find` of `["host_references"]` | no tool mode | the answer with `denied`, and the text "Do not resend; the binding does not allow the request." |

### C. The day, under three readings (`cargo run --offline --bin day -- letter|careful|end-first <dir>`; each run twice, equal byte for byte with the handles cut)

`letter`: the host hands a record in when a reader first may read it and then does what a sentence says a host does. `careful`: it also hands in again when a revision or a handed-in field changes. `end-first`: as `letter`, but when carol leaves it sends `end` ahead of the retires. Lines are binds / refers / retires of the act. "At the provider" is, seen from outside by one Find for each word a field ever held under each principal: fields that stand and hold / fields that stand and no longer hold for a reader who may read the record / pointers that stand for no reader / present fields that do not stand. The last column is what alice, bob and carol are shown for the word that every title holds, of the records each may read, equal in the three readings.

| row | act | letter: lines | letter: at the provider | careful: lines | careful: at the provider | end-first: lines | end-first: at the provider | shown of open |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 00 | three readers bound | 3/0/0 | 0/0/0/0 | 3/0/0 | 0/0/0/0 | 3/0/0 | 0/0/0/0 | 0 of 0; 0 of 0; 0 of 0 |
| 01 | twelve records made: six open to three readers, three to two, three to one | 0/27/0 | 54/0/0/0 | 0/27/0 | 54/0/0/0 | 0/27/0 | 54/0/0/0 | 12 of 12; 9 of 9; 6 of 6 |
| 02 | the body of doc-01 is edited, revision 1 to 2 | 0/0/0 | 54/0/0/0 | 0/3/0 | 54/0/0/0 | 0/0/0 | 54/0/0/0 | 12 of 12; 9 of 9; 6 of 6 |
| 03 | doc-02 gets another title, its revision stays | 0/0/0 | 51/3/0/3 | 0/3/0 | 54/0/0/0 | 0/0/0 | 51/3/0/3 | 11 of 11; 8 of 8; 5 of 5 |
| 04 | a label of doc-03 is taken off as no longer permitted | 0/0/0 | 48/6/0/3 | 0/3/0 | 51/0/0/0 | 0/0/0 | 48/6/0/3 | 11 of 11; 8 of 8; 5 of 5 |
| 05 | doc-10 is opened to bob | 0/1/0 | 50/6/0/3 | 0/1/0 | 53/0/0/0 | 0/1/0 | 50/6/0/3 | 11 of 11; 9 of 9; 5 of 5 |
| 06 | doc-07 is closed to bob | 0/0/1 | 48/6/0/3 | 0/0/1 | 51/0/0/0 | 0/0/1 | 48/6/0/3 | 11 of 11; 8 of 8; 5 of 5 |
| 07 | doc-04 is deleted | 0/0/3 | 42/6/0/3 | 0/0/3 | 45/0/0/0 | 0/0/3 | 42/6/0/3 | 10 of 10; 7 of 7; 4 of 4 |
| 08 | doc-04 is put back | 0/3/0 | 48/6/0/3 | 0/3/0 | 51/0/0/0 | 0/3/0 | 48/6/0/3 | 11 of 11; 8 of 8; 5 of 5 |
| 09 | carol leaves | 0/0/6 | 38/4/0/2 | 0/0/6 | 40/0/0/0 | 0/0/6, all `denied`, and 1 `end` | 38/4/6/2 | 11 of 11; 8 of 8; 0 of 0 |
| 10 | the host is started anew, its counts and its list kept | 2/0/0 | 38/4/0/2 | 2/0/0 | 40/0/0/0 | 2/0/0 | 38/4/6/2 | 11 of 11; 8 of 8; no binding |
| 11 | the provider's store is restarted under the host's gateways | 0/0/0 | 38/4/0/2 | 0/0/0 | 40/0/0/0 | 0/0/0 | 38/4/6/2 | 11 of 11; 8 of 8; no binding |
| 12 | ninety more records for bob, two piles of 45 | 0/90/0 | 128/4/0/2 | 0/90/0 | 130/0/0/0 | 0/90/0 | 128/4/6/2 | 11 of 11; 8 of 8; no binding |
| 13 | a job removes 40 of each pile and sends no line | 0/0/0 | 48/4/80/2 | 0/0/0 | 50/0/80/0 | 0/0/0 | 48/4/86/2 | 11 of 11; 8 of 8; no binding |
| 14 | behind bob's three questions of the first pile | 0/0/0 | 48/4/40/2 | 0/0/0 | 50/0/40/0 | 0/0/0 | 48/4/46/2 | 11 of 11; 8 of 8; no binding |
| 15 | the cure: a gateway bound for carol, six retires | | | | | 1/0/6 | 48/4/0/2 | |

The questions that the table's last column does not hold, word for word from the tables (`out/day/day-<reading>.tsv`):

| row | reading | question | what the reader got |
| --- | --- | --- | --- |
| 02 to 14 | letter, end-first | each reader asks `harbor` | `result at another revision than the record's: doc-01 result@1 record@2` in 33 of 49 questions (35 of 51); the reader is shown revision 2 by the host's own fetch |
| 02 to 14 | careful | the same | no result at another revision, 0 of 49 |
| 03 | letter | alice asks `wharf`, a word of doc-02's present title | `0 of 1; not shown: doc-02` |
| 03 | letter | alice asks the old title's own word | `0 of 0; shown though no present field holds the word: doc-02` |
| 03 | careful | alice asks `wharf` | `1 of 1` |
| 04 | letter | bob asks `merger`, the label that was taken off | `0 of 0; shown though no present field holds the word: doc-03` |
| 04 | careful | bob asks `merger` | `0 of 0`, no result |
| 09 | end-first | the six retires behind the `end` | `retire doc-01@1 for carol: {"outcome":"denied","request_id":"w-110"}` and five more |
| 11 | all | the first Find behind the store's restart | `unavailable`; the host closes the gateway, binds anew and asks again: 2 Binds and 4 Finds for 2 questions |
| 13 | all | bob asks `quarterly`, one Find a question | `0 of 5; not shown: q-41,q-42,q-43,q-44,q-45 [1 find, 32 fetch, 32 retire]`, then `5 of 5 [1 find, 13 fetch, 8 retire]`, then `5 of 5 [1 find, 5 fetch, 0 retire]`; each Find reports `complete` and `stale` |
| 14 | all | bob asks `roster`, the host asking again | `6 of 6 [3 find, 53 fetch, 40 retire]` |

The day's lines in all: `letter` 7 Binds, 121 `refer`, 90 `retire`, 53 Finds, 7 gateways; `careful` 7, 130, 90, 53, 7; `end-first` 8 Binds, 1 `end`, 121, 96, 55, 8. Answers of a `write` that were not `written`: 0 under `letter` and `careful`, 6 under `end-first` (the denied retires). The count at the day's end, equal in the three readings: `keys handed in that stand no more: 87; of them the provider still answers `missing` to a hand-in at order 0 (it knows the key): 87`.

### D. The price of the path in lines and gateways

A pointer "is found under the principal it was handed in for, in that workspace, and under no other" (673), a `write` names no principal (34 to 36), and a gateway process holds one binding (441). So each hand-in and each `retire` is one line a reader on that reader's own gateway.

| readers, records (each open to each) | first hand-in | one new record | one reader leaves | run |
| --- | --- | --- | --- | --- |
| 3, 12 | 3 Binds, 36 `refer` | 3 `refer` on 3 bindings | 13 `retire` on her binding | `cargo run --offline --bin scale 3 12` |
| 20, 50 | 20 Binds, 1,000 `refer` | 20 `refer` | 51 `retire` | `scale 20 50` |
| 20, 500 | 20 Binds, 10,000 `refer` | 20 `refer` | 501 `retire` | `scale 20 500` |
| 100, 1,000 | 100 Binds, 100,000 `refer` | 100 `refer` | 1,001 `retire` | `scale 100 1000` |

These are counts on the scripted provider, which bound 100 gateways at once. On the real build of the tip (debug, this host, the source not served, so the `refer` is answered `denied` and its store time is not in the figure):

- One gateway process, one Bind and one `refer` line a reader, one reader after the other, 100 readers: 1.89 s, 1.87 s and 1.87 s in three runs, 18.7 to 18.9 ms a reader (`bin/fan.sh 100`; spread of the three runs 1 percent). So one new record for 100 readers costs about 1.9 s of gateway starts and Binds on this host before any store work.
- Gateways held bound at once (`bin/held.sh`): with 14 and with 15 held, one more Bind is bound after 0.02 s; with 16 held, one more is answered `{"request_id":"b-more","refusal":"daemon_busy"}` after 1.02 s, 1.01 s, 1.01 s, 1.02 s and 1.01 s (five runs). The contract's figure for a host that keeps one connection free is fifteen (1875).

What a pass leaves unestablished here: a release build; a served `refer`'s own time; a host that keeps its gateways open and so pays the Bind once a reader.
