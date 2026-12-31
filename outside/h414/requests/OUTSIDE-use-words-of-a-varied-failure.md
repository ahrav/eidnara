OUTSIDE use: the words of a varied failure name the program, the place and the rule for 9 of 12 planted faults and the program for one more; for a line handed on under no request id they name no party, with a prototype

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h414 (use, usability; O4.4), host x86_64, default branch at `48b3349841`, branch `eid-outside/eid-1/outside-h414-usability`.

**What I did.** A host team that runs its client through `ThroughProgram` with the variations and sees a red case has the case's name, the step and one sentence. I read that sentence for each of the 12 planted faults of class b whose varied run gave a report (`OUTSIDE-use-client-faults`; `outside/h414/records/faults-run-1/<fault>.<directory>.program-varied.json`), as the person who has to find the fault in a client from it. The most frequent reason of each, release's directory and version 2's:

| fault | cases that carry the words | the words |
| --- | --- | --- |
| b02 takes a member that is held twice | 48 + 3, 66 + 10 | `the program failed: the client's program delivered an answer that the contract has it discard, for its handle, held twice`; `… for its results[0].key, held twice` |
| b03 takes `1.0` as an integer | 48 + 3, 66 + 10 | `… for its version, written with a fraction`; `… for its results[0].revision, written `1.0`` |
| b04 holds no text to its bound | 48 + 3, 66 + 10 | `… for its handle, of no byte`; `… for its results[0].key, of no byte` |
| b05 takes the escape of a lone surrogate | 48 + 3, 66 + 10 | `… for its handle, with the escape of a lone surrogate` |
| b06 holds no Find's answer to its request | 50, 79 | `… for its results, one more than the limit` |
| b07 holds no Read's answer to its request | 33, 64 | `… for its revision, of `content` at another than the one asked` |
| b08 hands an unknown word on | 5 + 4, 7 + 2 | `the program failed: the program's answer holds what its decoding does not keep, first at `sources[0].freshness`` |
| b10 keeps an operation word it does not know | 50, 83 | `… first at `capabilities[0].operations[2]`` |
| b11 hands on every member that it read | 51, 83 | `… first at `varied_ahead`` |
| b13 ends at a line that it cannot read | 51, 83 | `the program failed: the client's program wrote no answer line` |
| b01 takes an answer under another request id | 51, 83 | `the answer's request id is None, not Some("conformance-1")` |
| b14 takes a refusal under no request id as its pending request's | 51, 83 | `the answer's request id is None, not Some("conformance-1")` |

**What I saw.** Nine of the twelve name the party, the member by its path and what was wrong with it, in words that send a reader to one rule of the contract; I found my own first draft's fault from the one I got (`content.summary, held twice beside `changed``) without reading the suite. b13 names the party and what it saw, which is all the form can know. The last two name neither party nor rule: "the answer's request id is None" reads as an answer of the build's, and the page of `ThroughProgram` says "A failure names its party." What happened is that the client handed on the first line that the far end wrote for it to discard, a refusal under no request id; the line decodes, so the form passes it to the suite, and the suite fails it in its own words. A program that is no client gets the same sentence under that variation (`records/walk/release.scripted.relay-varied.json`, 1 case of 51).

**Prototype, `4f35e0f6f1`** (2 files, +29 −3, in `crates/portable-conformance`; `2bbbef9df3` ahead of it puts a doc line of the first prototype back on its function). Under `Variation::Discarded` the form holds the program's answer to the request id that its step's line yields, and fails another, or none, as the program's, in the words of the other lines that a client discards. With it b01 and b14 read, in 51 and 83 cases each (`records/prototype-faults`):

```
the program failed: the client's program delivered an answer that the contract has it discard, for its request id, which is none that its request holds
```

The check stands under that variation alone, and I say why, since the plain form would be the smaller sentence: without the condition three of the form's own tests fail (`a_line_the_program_wrote_ahead_of_a_step_fails_that_step`, `a_program_that_closed_its_input_takes_no_line`, `a_program_that_ended_ahead_of_its_close_fails_the_close`), because each answers a well-formed Bind with a canned refusal under no id from a shell line. I ran that form first and saw the three fail; a plain run therefore stays as it was, and an answer under a wrong id there still fails in the suite's words.

Checked on this host at `4f35e0f6f1`: `cargo test --locked -p portable-conformance`, 351 tests in 15 programs, exit 0; `cargo clippy --locked -p portable-conformance --all-targets --all-features -- -D warnings`, exit 0; `cargo fmt --check -p portable-conformance`, no line; of the daemon's crate, the two tests that run a program on a real build (`the_release_cases_give_the_same_results_through_a_client_that_is_a_program_in_a_gateway_s_place`, `version_2s_cases_give_the_same_results_through_a_program_on_a_real_build`), 2 passed in 61 s. The row added to `a_varied_failure_names_the_member_and_the_program` fails on the form as it stood, with `the answer's request id is None, not Some("conformance-1")` on its left. The table's thirty cells made anew on this head have the counts of the runs of record (`records/prototype-run-2`).

**For the statement O4.4.** Nothing against it. This is about what a red joint result tells the side that has to act: on this road it tells the host's side well, with one sentence that points at the wrong party.

**Limits.** The reading is one reader's, of the most frequent reason of each fault, on the scripted provider. b09 gave no report within 300 s and is not read here. The prototype leaves the plain run's sentence as it is.
