# Outside seat h432 (explore, fields): stored rows that keep their places

Records of an outside seat of the campaign eid-1, kept on the seat's own branch
(`eid-outside/eid-1/outside-h432-fields`, cut from the default branch at `d52946016b`). Nothing here is for landing.

The bet, for the source's statement that optional model work runs through the host's accounting, deadlines and
cancellation: what a host's account is charged for the input of the extraction work that capture leases to it, read
the way a compiler reads a precompiled header and a storage engine an append-only log. A prompt cache reads a request
only as far as it repeats an earlier one from its first byte. An extraction work lists up to 64 stored rows ahead of
its messages, in an order ranked anew for each batch, so two works of one queue share almost none of their leading
bytes although they offer nearly the same rows. The prototype keeps the rows in their places.

## What stands where

- `crates/daemon/src/memory_capture/native/reference_order.rs`: the orders (`Ranked`, the tip's; `Created`; `Carried`;
  `Held`), what is kept of a queue's last work (ids and hashes, no text; for five minutes), and the places at which a
  work says its prompt can be cut and marked for a cache (`prompt_cuts`, `prompt_marks`).
- `crates/daemon/src/memory_capture/native.rs`: the order is the tip's unless the daemon's environment holds
  `EIDNARA_CAPTURE_REFERENCE_ORDER=created|carried|held`; `next_native_plan` arranges the rows behind the selection;
  the answer of `memory.capture.next` names the cuts and the marks under an order of the prototype.
- `crates/daemon/src/memory_capture.rs`: `select_existing_memories_holding`, which keeps up to 32 rows of the last
  work selected in the place of the rows that the ranking put last (`Held` alone).
- `packages/opencode-plugin/src/shared/memory-capture.ts`: the two members of a work, read where they are well formed.
- `packages/opencode-plugin/src/hooks/context/memory-capture-native.ts`: OpenCode's executor hands the rows ahead of
  a work's first mark in as a message that asks for no reply and the rest as the message that is answered, so that
  OpenCode's own rule (a cache point behind each of the last two messages) sets a point behind those rows. A work
  that marks nothing is one message, as on the default branch.
- `packages/pi-plugin/src/memory-capture-native.ts`: `promptPieces` and `withCacheMarkersBehind`; Pi's executor sends
  a work that names cuts as one text block a piece and sets the marker of Pi's provider behind the marked pieces.
- `crates/daemon/src/outside_h432_prefix_tests.rs`: the measurements (ignored, run by hand). Its route, hand-ins and
  submits follow seat h353's harness.
- `packages/pi-plugin/src/outside-h432-prompt-pieces.test.ts`: what Pi's executor puts on the wire through pi-ai's own
  Anthropic adapter, and the replay of a daemon's works against a listener with a cache of this file's own.

## The runs

```text
cargo test --locked -p daemon --lib h432_probe   -- --ignored --nocapture --test-threads=1
cargo test --locked -p daemon --lib h432_table_a -- --ignored --nocapture --test-threads=1     (about 10 minutes)
cargo test --locked -p daemon --lib h432_table_c -- --ignored --nocapture --test-threads=1
H432_WORKS=<file> cargo test --locked -p daemon --lib h432_works_of_one_session -- --ignored --nocapture
H432_WORKS=<file> PATH=/opt/node/line-24/bin:$PATH bun test src/outside-h432-prompt-pieces.test.ts   (in packages/pi-plugin)
sh outside/h432-fields/fixture-texts.sh > <texts>
H432_TEXTS=<texts> cargo test --locked -p daemon --lib h432_table_d -- --ignored --nocapture --test-threads=1
cargo test --locked -p daemon --lib h432_                                  (the two tests that are not ignored)
EIDNARA_CAPTURE_REFERENCE_ORDER=held H432_DUMP=<file> PATH=/opt/node/line-24/bin:$PATH bun test tests/bedrock-only-opencode.test.ts   (in packages/e2e-tests, with the line that the paragraph on the OpenCode records names)
PATH=/opt/node/line-24/bin:$PATH bun run outside/h432-fields/opencode-extractions.ts <file>
sh outside/h432-fields/derive.sh outside/h432-fields/table-a-run1.txt
```

A row of a table is a line that begins `H432|`. Host x86_64, 96 cores, no model, debug build. Nothing is timed, and
the runs of each table are equal byte for byte (`table-a-run1.txt` and `table-a-run2.txt`, `table-c-run1.txt`
and `table-c-run2.txt`, `table-d-run1.txt` and `table-d-run2.txt`).

## The columns

Tables A and C, one session of 60 turns a row, drained behind each turn: the order, the rules stored before the
session (`seeded`), the turns the session stays with one subject (`stay`), the turns, the factor on the assistant's
texts, the works, the bytes of their system prompts, of their prompts, of the prompts up to their last row, the
rows, what each prompt shares with the one before it from its first byte (`shared_bytes`), the part of that which
ends behind a row and the rows ahead of it, what a cache reads with one mark behind the last row, with three marks
(at one half, three quarters and the end of the rows), and at the places the work itself names (`read_at_marks`: a
part counts where an earlier work kept it at a mark with its pieces cut at the same places), the pieces, the
repository's own token estimate of the system prompts, the prompts and the shared parts, the typed corrections of a
stored rule and those whose rule the work offered, the memories the project serves at the end, and whether they are
the ones the tip's order leaves.

Table D has the columns of table A over texts that are not this seat's: the 60 project memories of the
repository's search fixture stored before the session, and 48 turns that type its 24 questions twice, the
assistant's text holding the memory that answers. Every fourth turn states a new rule and every third leaves a
report, so the rows pass 64 in the session's course.

Table B (`table-b-replay.txt`), the 60 works of one session (200 rules seeded, four turns a subject) sent by Pi's
executor: how long the user has Pi ask a cache to keep a prompt (`short`, five minutes; `long`, an hour), the seconds
that the test lets the listener's clock run between two works, the order, the requests, their bytes, what the
listener's cache read, was made to keep and got new, those three at the prices Anthropic publishes (a read 0.1, a
write 1.25 for five minutes and 2.0 for an hour, of a new byte's price), the three counts the executor reported for
the submit, and the most blocks of a request. The works were written with no time between them, so their `Held`
rows carry marks at every pace; a daemon names a mark only where its queue's last work lies at most five minutes
back.

Table E (`table-e-replay-floor.txt`), the same replay with no time between the works against a listener whose cache
keeps nothing under 1,024 and under 4,096 tokens: the floor, the order, the requests, their bytes, what was read,
kept and new, the equivalents at the five-minute prices, and the tokens of the longest part of a request that ends
behind a marker, as the listener counts them (bytes over four).

`opencode-tip-requests.txt`: the 40 requests of the repository's own OpenCode scenario
(`packages/e2e-tests/tests/bedrock-only-opencode.test.ts`, OpenCode 1.19.6, this branch's plugin and daemon, whose
OpenCode executor is the default branch's and whose daemon had no variable set) as they
arrived at the test's Bedrock peer on this host, one line a request: the model, how the system text opens, the
system's blocks (a text's characters, `P` for a cache point), the messages, the blocks of each message (`t` a text,
`P` a cache point), the tools, and the body's bytes. For that one run the peer wrote each request down as it
arrived; the line that did so is not in the tree. `opencode-extractions-rows-earlier.txt`: the extractions of a
second run of that scenario with `opencode-rows-as-an-earlier-message.patch` applied to OpenCode's executor for
the run alone (the stored rows handed in as an earlier message of the extraction's session, cut by a search for
their end; the executor on this branch cuts at the work's first mark instead): OpenCode's own rule
then sets a cache point behind the rows. Table F (`table-f-replay-opencode-shape.txt`): the 60 works of a session
sent to the listener in the shapes of those two records: a mark behind the whole prompt, and a mark behind the
earlier message and one behind the rest, for the tip's order and for `Held`.

`opencode-extractions-held-run1.txt`, `opencode-extractions-held-run2.txt` and `opencode-extractions-no-variable.txt`:
the extractions of three further runs of that scenario with this branch's executor, bundle and daemon, twice with
`EIDNARA_CAPTURE_REFERENCE_ORDER=held` in the environment of `bun test` (the test's daemon inherits it) and once
with no variable set. One line a request, printed by `opencode-extractions.ts` from the bodies as they arrived at the
test's Bedrock peer: the columns of `opencode-extractions-rows-earlier.txt`, then how the first text opens and ends,
how the second opens, and the rows of the first where there is a second. Under `held` 11 of the 13 extractions of
either run reach the peer with the stored row as a text of its own and a cache point of OpenCode's behind it (the
two others are the extraction with no row and the first work that has one, which names no mark); with no variable
none of the 13 does. The two runs under `held` differ in what four requests carry behind the row, as the scenario's
own batches do from run to run. For these runs the peer wrote each body down; the line that did so is not in the
tree. It stood behind `const body = JSON.parse(received.body.toString("utf8"));` in
`packages/e2e-tests/src/bedrock-peer/server.ts` and read:

```text
if (process.env.H432_DUMP) require("node:fs").appendFileSync(process.env.H432_DUMP, `${JSON.stringify(body)}\n`);
```

`derive.sh` prints the shares that the findings quote. `displaced.sh` reads the replay's file and prints, for each
work, how many rows `Held` offers in the place of rows that the tip's order offers for the same batch, and the
highest place such a row had in the tip's ranking (`held-displaced.txt`). `probe.txt`: the opening of three
prompts in the tip's order and with the rows carried. `lib-tests-*.txt`: the tests of the daemon's library that
failed in one whole run of the final build under the tip's order (5,103 passed, 11 failed) and under `held` (5,091
passed, 23 failed), with nothing else of the seat's running, and each of them run again by itself under the same
order: all pass alone but three under `held`, which hold the tip's order or its crowding-out as their expectation.

## Limits

The texts of tables A to C are this seat's, made up and short (a typed message, one assistant text of 400 to 3,200
bytes a turn; table D's are the repository's search fixture's), with one drain a turn,
and the scripted extractor stores what the script says. No model read a prompt in either order, so nothing
here says what the order or a held row does to an extraction's answer. No provider was called: the listener's cache
follows the rule that Anthropic publishes, with bytes over four for tokens, and it is a model of this seat's. The
listener's clock is stepped by the replay; the daemon's own five minutes (it holds rows and names marks only that
long behind a queue's last work) are held by one test that steps a test clock; no run of a real daemon plays time.
OpenCode's wire was read in runs of the repository's own scenario: at the default branch's executor, with the
experiment's patch, and with this branch's executor, with no variable set and with the daemon under `held` (12
pass, 1 skip, 0 fail each time). The scenario stores one row, so the mark that a real OpenCode was seen to follow is
the one behind the last row of a short list: a work of more than 32 rows, whose first mark stands behind the 32nd,
went through no real OpenCode. The scenario's provider is the test's own peer, which keeps no cache.
