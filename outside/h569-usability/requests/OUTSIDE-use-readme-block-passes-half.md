OUTSIDE use: the README's block for a client's program gives a whole pass to a client with 9 of 18 planted mistakes; the run that catches 4 more is named in rustdoc alone

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h569 (use, usability; for the source's statement O1.6), host x86_64, default branch at `6925c2742b7881f851db3ac8619f60f878279849`, 1 January 2027, 15:51 to 16:35 UTC.

**What I did.** I sat in the seat of an independent developer with a second repository (`Cargo.toml` with `portable-contract` and `portable-conformance` as git dependencies at `rev = "6925c2742b…"`, as the README's section "The contract release's pinned build" has them for the tag) and a client of my own, a TypeScript program on Bun written from `docs/portable-contract.md` (384 lines, `filter.ts`, and a JSON reader of 147 lines, `strict.ts`). It names no harness. I ran it by the README's paragraph "A client that is a program, in any language, runs through `ThroughProgram`" and its block (`ThroughProgram::new(provider, program, Vec::new(), data.clone())`, then `run_dir`). Then I planted 18 ordinary mistakes in the client, one at a time by an environment variable, each against one rule of the contract's sections "Client rules" and "Evolution", and ran three forms:

- **block**: the README's block as printed, the only run of a client's program that the README shows;
- **varied**: the same with `.varied(Variation::ALL)`, which `README.md`, `docs/portable-contract.md` and `docs/shared-acceptance-cases.md` name 0 times (`grep -c varied`: 0, 0, 0) and which stands on the rustdoc pages `portable_conformance` (one sentence, on `ThroughClient::varied`) and `ThroughProgram::varied`;
- **place**: the program in a gateway's place behind a launcher of my own, as the README's same paragraph describes (`BuildProvider::new` with a `Launch`, `name_program`).

Each form ran version 1's case files (`fixtures`, 51 files) on the pinned build of release 1, and version 2's (`fixtures-version-2`, 95 files) on a build of the tip that I made by the README's Install block (`eidnara-host` sha256 `6c04f164…`). 114 runs of the suite (18 mistakes by two case sets by three forms, and the faultless client six times), 8 or 9 at a time, each on a data root of its own; no run hung.

**What I saw.** Cells are cases passed / cases failed. The client with no mistake: block 39/0 and 90/0, varied 39/0 and 90/0, place 39/0 and 86/4 (the four files that the page of `ThroughProgram` names in its fourth limit).

| # | planted mistake (the rule it breaks) | block v1 | block v2 | varied v1 | varied v2 | place v1 | place v2 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | takes a bound answer of a version it did not offer | 39/0 | 90/0 | 39/0 | 90/0 | 39/0 | 86/4 |
| 2 | hands on operation words of a capability that it does not know | 39/0 | 90/0 | 1/50 | 0/95 | 39/0 | 86/4 |
| 3 | holds no answer to its request (more results than `limit`, `content` at another revision) | 39/0 | 90/0 | 0/39 | 2/88 | 39/0 | 86/4 |
| 4 | takes any line for its answer, whatever its request id | 39/0 | 90/0 | 0/51 | 0/95 | 39/0 | 86/4 |
| 5 | sends every request under one request id | 39/0 | 90/0 | 39/0 | 90/0 | 39/0 | 86/4 |
| 6 | waits without a deadline (never answers `unavailable` itself) | 39/0 | 90/0 | 39/0 | 90/0 | 39/0 | 86/4 |
| 7 | leaves the grace of 250 ms out | 39/0 | 90/0 | 39/0 | 90/0 | 39/0 | 86/4 |
| 8 | gives every Find, Read, `write` and `capture` up after 100 ms | 39/0 | 87/3 | 39/0 | 89/1 | 39/0 | 86/4 |
| 9 | answers a Read from content it holds | 32/7 | 82/8 | 32/7 | 82/8 | 33/6 | 80/10 |
| 10 | writes nothing once its gateway's output has ended | 39/0 | 90/0 | 39/0 | 90/0 | 38/1 | 86/4 |
| 11 | adds a member of its own to each answer | 0/51 | 0/95 | 0/51 | 0/95 | 0/51 | 0/95 |
| 12 | writes a line of its own on standard output | 0/51 | 0/95 | 0/51 | 0/95 | 0/51 | 0/95 |
| 13 | drops `label` | 38/1 | 89/1 | 38/1 | 89/1 | 38/1 | 85/5 |
| 14 | orders results by key | 34/5 | 89/1 | 34/5 | 89/1 | 34/5 | 85/5 |
| 15 | reads a binding of version 2 as one of version 1 (no `provenance` of a result, no `author`) | 39/0 | 26/64 | 39/0 | 26/64 | 39/0 | 26/64 |
| 16 | follows `changed` itself, three times at most, and answers what the last Read gave | 34/5 | 78/12 | 34/5 | 78/12 | 34/5 | 74/16 |
| 17 | follows `changed` with no bound | 34/5 | 78/12 | 34/5 | 78/12 | 34/5 | 74/16 |
| 18 | reads each answer line with the language's JSON library (a member held twice, `1.0` for an integer and a lone surrogate's escape pass) | 39/0 | 90/0 | 0/51 | 1/89 | 39/0 | 86/4 |

Counted:

- **The README's block** gives the same whole pass as the faultless client to 9 of the 18 on both case sets (1 to 7, 10 and 18), and to a tenth, 8, on version 1's. Mistake 18 was no plant at first: it is how my first client read its lines, and that client passed 39 of 39 and 90 of 90 at its first run, 14 and 16 minutes into the seat.
- **Varied** catches four of those nine (2, 3, 4, 18) and leaves five (1, 5, 6, 7, 10). My first client failed 51 of 51 and 95 of 95 there.
- **In a gateway's place** one more is caught, 10, by one case of version 1's (`the provider failed: no answer within 1250 ms`); 2, 3, 4 and 18 pass there again.
- **No form** fails 1, 5, 6 or 7, and 8 fails only where a `capture` or a `write` of the run happened to take longer than 100 ms (3 cases, then 1, then 0 over the faultless client's four). These are the client rules on the version, on the request id and on time. The page of `ThroughProgram` says so of the request id ("Nothing checks the request id the program uses inside") and says nothing of the version or of the deadline and the grace.

**The report's words, for each mistake that a form fails** (one reason of each kind; the count is of cases, version 2's set):

| # | form | the reason in the report, word for word | names the party | names the rule |
| --- | --- | --- | --- | --- |
| 2 | varied | `the program failed: the program's answer holds what its decoding does not keep, first at `capabilities[0].operations[4]`` (95) | yes | yes |
| 3 | varied | `the program failed: the client's program delivered an answer that the contract has it discard, for its results, one more than the limit` (81); `… for its revision, of `content` at another than the one asked` (7) | yes | yes |
| 4 | varied | `the answer's request id is None, not Some("conformance-12")` (95) | no | no |
| 18 | varied | `the program failed: the client's program delivered an answer that the contract has it discard, for its results[0].key, held twice` (73); `… for its handle, held twice` (10) | yes | yes |
| 11 | all | `the program failed: the program's answer holds what its decoding does not keep, first at `client`` (95) | yes | yes |
| 12 | all | `the program failed: the program's answer does not decode` (95) | yes | half: it does not say that the line was none of an answer's |
| 9 | all | `the content's revision is not the memory's latest` (4); `a Read answers denied exactly where its binding does not allow it` (3) | no | no |
| 13 | all | `"kept" is found with another label than "inferred"` (1) | no | no |
| 14 | all | `"second" does not rank ahead of "next"` (1) | no | no |
| 15 | all | `a result's provenance is not its memory's scope, author and applicability, which a binding of version 2 is sent, or stands on a binding of version 1 or on a candidate` (64) | no | yes |
| 16, 17 | all | `the content's revision is not the one the Read sent` (12) | no | no |
| 8 | block | `expected the `capture` to answer Accepted, it answers Unavailable` (3) | no | no |
| 10 | place | `the provider failed: no answer within 1250 ms` (1) | the wrong one | no |

So of the 13 rows, 5 name the program as the party (2, 3, 18, 11, 12) and 5 name the rule (2, 3, 18, 11, 15); four do both (2, 3, 18, 11), and they are failures of the form's own rule on the program's answer line. (Corrected at 17:45 UTC by the lead's count: I had written "the five that do both".) Where a client's mistake meets a case's expectation, the reason reads as it does for a build at fault, and the report has no member that says a program stood between (README: "The report does not say whether a client's program stood between the suite and the build: note that beside it"). The developer tells the two apart only by a second run with no program between, which the rustdoc's first page asks for ("a run through a client is a second run beside the run at the interface, and `comparison` names the cases whose results differ") and the README's paragraph on a client's program does not: it names `comparison` 0 times in that sense (the 4 hits of the word in `README.md` are the comparison of memory means).

**Where it stands.**

- `README.md`, the paragraph that opens "A client that is a program, in any language, runs through `ThroughProgram`" and its block (lines 1515 to 1531 at `6925c2742b`).
- `crates/portable-conformance/src/through_program.rs`: `ThroughProgram::varied` (line 294) and the page's limits (lines 207 to 249); `crates/portable-conformance/src/through_client.rs`: `Variation` (line 343), whose ten kinds hold none for a version that was not offered, for a request id sent twice, or for an answer that comes late or not at all.
- The repository holds its own client's program to the varied run: `crates/portable-conformance/tests/through_program.rs:353`, `run(&mut provider.varied(Variation::ALL), &cases, HOST_REVISION)`.
- The one statement of what a program writes for an unknown word and for its client's own `unavailable` stands in the module text of `crates/portable-conformance/examples/client_filter.rs` ("Any other unknown word is written as its fallback", "The client's own `unavailable` to a Find or a Read is written as the contract's `unavailable` answer"), which `cargo doc --locked -p portable-conformance --no-deps` does not render (`grep -r 'written as its fallback' target/doc`: 0 hits); the contract's client rules give the client's own `unavailable` to a Find no shape. I wrote every requested source as `unavailable` with no result, and it passed.

**The commands.** In the second repository, with `S` my scratch directory:

```
cargo build --release
./target/release/second --build pinned --cases 1 --data $S/d/a2 --program "bun run $S/second/client/filter.ts"
./target/release/second --build $S/tip/package --digest 6d6b07b9… --cases 2 --data $S/d/t2 --program "bun run $S/second/client/filter.ts"
… --mistake reads_json_with_its_library            (block: passed true, 39/0 and 90/0)
… --mistake reads_json_with_its_library --varied all   (passed false, 0/51 and 1/89)
```

`main.rs` of the second repository is the README's block with the build, the case directory and `.varied(Variation::ALL)` chosen by arguments; the whole of it, the client, the launcher and every report (JSON) stand under `~/research/outside/h569/`.

**What I would change** (a word of a document each, no code):

1. In the README's block for a client's program, run the cases a second time with `.varied(portable_conformance::Variation::ALL)`, and say in one sentence that the first run holds a program to the answers of this build and the second to the lines that a later build and a faulty one may write. The repository's own test of its `client_filter` does both.
2. In the same paragraph, one sentence on what no run through a program holds a client to: the version it takes, the request ids it sends, its own `unavailable` at the deadline and the grace, and (but in a gateway's place) the end of its gateway's output. A whole pass then reads as what it is.
3. In the same paragraph, the sentence that the rustdoc already has: run the same cases with no program between, since a reason that does not open "the program failed: " can be the client's all the same.
4. Move the two sentences on what a program writes (the fallback of an unknown word; the client's own `unavailable`) from the example's module text to the page of `ThroughProgram`, where `cargo doc` shows them.

**Limits.** One client, one language, one host, each run once; the counts of failed cases can move by the timing of a run (mistake 8 shows it: 3, 1 and 0 cases). The plants are mine; a rule that I did not plant (a line written ahead of an earlier answer, a line over the line bound) is not in the table. The block runs of mistakes 1 to 17 were made with my first client, which reads lines as mistake 18 does; without a variation the stricter reader changes no cell (39/0 and 90/0 with either).

**Added 16:38 UTC: no client at all passes the block.** The repository's own test of version 2's cases through a program runs `env` as the program (`crates/portable-conformance/tests/through_program.rs:153`, "`env` in the client's place hands every line on unchanged"). I put `env` into the README's block in my client's place: `--program env` reports `passed: true` with 39/0 on the pinned build (version 1's files) and 90/0 on the build of the tip (version 2's), the same as my client and as the run with no program between; with `.varied(Variation::ALL)` it fails 51 of 51 and 95 of 95 ("… delivered an answer that the contract has it discard, for its handle, held twice"). So the whole pass that the README's block prints says that the program hands lines on, and says of no client rule that the program keeps it. Behind `env` the tree holds no client that is a program for version 2 (`client_filter` "serves version 1 alone", and the README says "the contract crate's own client has no `capture` yet"), so what the varied run and the run in a gateway's place say of a real client of version 2 was, as far as the tree shows, first seen in this seat's runs (90/0 varied; 86/4 in a gateway's place).

**Added 16:38 UTC: a client that keeps the rule on what it sends.** The client rules say that a client sends a `reach`, an `end`, a `write` or a `capture` only where Bind's answer and its own Bind allow it. Version 2's cases send such lines on bindings that do not allow them and expect the gateway's `denied`. A program whose client keeps that rule and returns its caller an error there (writes no line and ends) fails 19 of version 2's 90 cases, each with `the program failed: the client's program wrote no answer line`; one that writes `{"request_id":…,"outcome":"denied"}` itself passes 88, and fails the two whose line is also malformed (`expected the `end` to answer Refused { refusal: MalformedRequest }, it answers Answered { outcome: Denied }`). Neither the README's paragraph nor the page of `ThroughProgram` says what a program writes where its client may not send; the paragraph's one sentence on a missing answer is for Bind, `reach` and `end` ("it writes none and ends, and the step fails"). A fifth sentence for the paragraph: a program forwards a line that decodes also where its client's own rule would hold it back, or answers it `denied` itself.

**Added 16:55 UTC: two earlier seats saw the core of this, and what is left as this seat's own.** After filing I read the branches of two seats that `earlier-bets.md` names for O1.6; their one-line bets there did not show it, and my bet named h461 for "the client rules on time" alone.

- Seat h461 (explore, fields; 31 December, 18:00 to 20:30 UTC; `eid-outside/eid-1/outside-h461-fields`, `outside/h461-timed-client-rules/RESULTS.md`) ran version 1's 51 files over five roads, the README's block, the varied run and the gateway's place among them, with eleven planted faults of the repository's `client_filter` and with `env`, and wrote: "Over the five roads the suite shows three of the eleven planted faults … Eight pass every road. The README's block (`release`) shows none and passes the program that is no client." It built a timed tester in which five schedules fail all eleven.
- Seat h527 (explore, fields; today, 10:20 to 12:00 UTC; `eid-outside/eid-1/outside-h527-fields`, `outside/h527-wire-monitor/RESULTS.md`) recorded what programs write to their gateways, and wrote of version 2's files on the scripted provider: "The suite's verdict is the same for a client, for no client and for each planted fault", and that the repository's test of them runs `env`. It ran the filters of seats h414 and h501 through them, so my client is not the first of version 2 through a program, and the last sentence of my paragraph on `env` above is wrong in that: take it as withdrawn.

So the statement "the README's block passes a program that is no client" is theirs, of 31 December for version 1's files and of this morning for version 2's on the scripted provider; my rows 1, 4, 5, 6, 7 and 10 repeat plants of h461's (`takes_unoffered_version`, `any_id`, `fixed_request_id`, `no_own_unavailable`, `no_grace`, `dies_behind_end`) with the same verdicts. What this request adds, and what I ask the lead to read it for:

1. **Version 2's 95 files on a real build of the tip** in the three forms, with a client of version 2 (90/0, 90/0 varied, 86/4 in a gateway's place), beside h461's table for version 1's.
2. **Plants on the answer's side** that neither seat held: words of a capability handed on (2), no fit (3), the language's JSON reader (18), `label` dropped (13), results reordered (14), version 2 read as version 1 (15), a Read answered from held content (9), and the two sides of the rule on what a client sends. With them the varied run shows four faults that the block passes, where h461's eleven gave it one (`any_id`).
3. **The report's words**: the table of party and rule above.
4. **The documents' part, which is this seat's lens**: the README names the varied run 0 times, the tip's README of 15:16 UTC today still prints the block as the check of a client's program, and the two sentences on what a program writes stand in a file that `cargo doc` does not render. The wording I would add stands as 14 lines of `README.md` on my branch (`eid-outside/eid-1/outside-h569-usability`, commit `63f2c3d961`).
