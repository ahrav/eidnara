# Outside seat h382 (explore, system): who honors the transient mark

For the source's statement O3.3. Read on the default branch at `33bded449b`, host x86_64, 30 and 31 December 2026.
The findings stand as requests under `requests/`; this directory holds what they were measured with.

## The census

One command, from the repository's root, at any commit whose declarations still stand as they did:

```
outside/h382/census/run.sh
```

It marks every field that holds content of a window's block and every door at which a reader asks the transient
mark with `#[deprecated(note = "h382-census ..")]` (`census/instrument.ts`), has the compiler name each use
(`cargo check -p memory-store -p daemon --lib --locked --message-format=json`, about 10 s on a 96-core host with the
dependencies built), makes the tables (`census/census.ts`), and takes the marks back. The marks change no behavior
and belong in no tree that a ticket lands. A declaration that has moved ends the run with its name. On `c0932b169e`
it prints:

```
places that name a content field: 407, of which bind nothing: 17
functions that read content: 125, of which name the mark: 22
places that ask the mark: 60
functions that the table does not know (file, function, reads, how it asks):
functions of the table that read no content now:
```

With a function added that reads a text block and asks nothing, it prints
`named_files.rs  h382_demo_of_a_new_reader  1  -` under the fourth line: a reader that `census/table.tsv` does not
know, and that does not name the mark. That is the use of it for a later change.

`census/instrument.patch` and `census/gates.ts` are the first form of the marks, as the tables below were made
with them on `33bded449b`; `run.sh` does the same by the declarations' text.

| file | what it holds |
| --- | --- |
| `census/sites.lib.tsv` | each of the 407 places of the library's production code, with the function that holds it and the words by which that function asks the mark; 17 are patterns that bind nothing |
| `census/table.tsv` | the 125 functions: file, function, first line, reads, verdict, the evidence |
| `census/verdicts.tsv` | the verdicts of the 103 functions that do not ask the mark themselves, as written by hand |
| `census/gates.tsv` | the 60 places that ask the mark (made on the tree with the prototype, where `message_key` calls `named_by`) |
| `census/sites.lib-and-tests.raw.tsv` | the 636 places with the tests compiled in |
| `helpers/` | the brief of the three helper agents, their slices and their tables as they returned them |

Verdict words in `table.tsv`: `ASKS` the function names the mark; `GATED` a caller asks before the bytes reach a
place that keeps; `NEVER` the block read cannot be transient; `SERVES` decodes the harness's rows or renders the
response; `SIZE` a length, a shape, a boolean or an in-memory memo.

## The tests and the prototype

`crates/daemon/src/outside_h382_tests.rs`. On `79d092b482` two of three fail (a row without an id is named by a hash
of the answer it withholds). `443a7cbead` holds a prototype, `TransientTools::named_by`, under which those three and
a fourth pass and the daemon's whole in-process run is green. `c0932b169e` adds a fifth, which passes with and
without the prototype's naming: a marker in every leaf of a listed tool's part and of the row that answers it, in
OpenCode and in Pi, of which none is kept.

```
cargo nextest run --profile ci -p daemon --lib --locked outside_h382
```

## The runs

`runs/` holds, of each run that a request cites, the lines that say what it did: the summary, each failure with its
assertion, and each line of a probe. The whole logs stand under `~/research/outside/runs/` on the seat's host.

| file | the run |
| --- | --- |
| `nextest-tip.log` | the daemon's whole in-process run on `33bded449b` with the census attributes on |
| `nextest-h382-2.log` | the seat's three tests on `79d092b482`: two fail |
| `nextest-h382-3.log` | the prototype with the probe of two rows that say two things: the refusal |
| `nextest-probe-tip.log` | the same probe on the default branch's code: two names, served |
| `nextest-h382-4.log`, `nextest-h382-5.log` | the seat's tests on the prototype |
| `verify-nextest.log`, `verify-clippy.log` | the whole run and clippy on the prototype's tree |
| `nextest-probe-places-tip.log` | the places of the hashed name behind each of the first four passes, default branch's code |
| `nextest-probe-renamed.log` | a row stored under a name of the older kind and then named anew by the prototype |
| `nextest-probe-leaves.log` | a marker in every leaf of a listed tool's part and of its answer, with two controls |
| `nextest-h382-7.log` | the seat's five tests on the prototype, the data home searched at two moments: five pass |
| `nextest-h382-8-tipcode.log` | the same five with the default branch's naming (`transient.rs` and `codec/opencode.rs` of `79d092b482`): the two tests of the name fail, with five places |
| `nextest-h382-6-tipcode.log` | as the line above, with the search at the end alone: four places |
| `nextest-probe-steps.log` | two more windows of OpenCode: an answer in the row of its result, and a step that broke off with the provider's error; 10 markers in what is withheld, none kept |
| `nextest-h382-9.log` | the seat's five tests on the prototype with those two windows in the test of every leaf: five pass |
| `census-at-eidnara-2026.12.29.log` | `run.sh` at the newest release's tag (`64398ec5ba`): 382 reads, 122 functions, 11 that name the mark, 31 places that ask it, 5 of the 12 doors not there yet |
| `census-at-head.log` | `run.sh` at `7f9d1aafd3` of this branch: 390 reads, 125 functions, 22, 60 |
| `nextest-head.log` | the daemon's whole in-process run on the tree of `833daf9eb4`: 4869 passed |
| `nextest-probe-calling-step-and-pi-dangling.log` | the calling step's text in a row of two steps, with `vault` listed (4 places, no published source) and unlisted (5 places, one a published source); and Pi's call without an id and without a result, which ends the pass in an assertion |
| `nextest-probe-pi-synth.log` | Pi's call without an id, with a result row that names the synthesized id: the id stands in the kernel store with the result's unit |

## The probes

`probes/probes.rs.txt` holds the source of each probe that a request cites and that the tests do not hold, with how
to run one.

`runs/nextest-probe-later-step.log`: a row of three steps (the call of a listed tool, its answer, a step behind it), listed and unlisted.

`runs/nextest-probe-question.log`: OpenCode's `question` tool with a typed answer, `question` listed (8 markers, none kept) and not listed (its output in five places).

`runs/nextest-h382-11-without-cure.log`: `the_other_steps_of_an_answers_row_are_published_as_sources` on the cut by rows (0 sources for the calling step's text). `runs/nextest-h382-10.log`: the seat's six tests with the cut by the marks of the blocks. `runs/verify2-nextest.log`: the whole in-process run with that cut, 4870 passed.

`70d7a59321` holds a second prototype: `TransientAnswers::cut_from` cuts a row of OpenCode that holds an answer by the
marks of its blocks, so the texts of the row's other steps stay published sources; its test is the sixth.

`runs/nextest-probe-cost.log`: the time of the second prototype's further decode for windows of 82, 802 and 4,002 rows.
