OUTSIDE explore: the second form of the window, a marker in every leaf (63 leaves, 0 kept, 2 controls found in 5 places each)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h382 (explore, system), for the source's statement O3.3. Host x86_64 (`uname -m`). Commit `c0932b169e` on `eid-outside/eid-1/outside-h382-system`, whose daemon is the default branch's (`33bded449b`) but for the name of a row without an id; the windows of this test hold ids throughout. Debug build, the daemon's in-process harness, the tree's fake summarizer.

**Why this measurement.** The rule on transient content is built twice. Blocks are marked by their kind (`tools.marks`, `answers.hold`, `crates/daemon/src/wire.rs:454`). The harness's own rows, which source capture reads, are a second form of the same window and are cut by the names of fields: `TransientTools::without_results` drops `output`, `error`, `attachments`, `title`, `content`, `details` inside a listed tool's part and leaves of `metadata` only `interrupted`; `TransientAnswers::cut_from` drops an answer's parts that are no tool part and sets `/state/input` to null (`crates/daemon/src/transient.rs:121`, `344`). A list of names to drop keeps whatever it does not name, and the decoders read a result also from names that the cut does not hold (`part.output`, `part.error`, `part.input`, `part.args`). The census by field (`OUTSIDE-explore-readers-census.md`) cannot see the rows. So I asked by a run whether any leaf gets through the two forms.

**The run.**

```
cargo nextest run --profile ci -p daemon --lib --locked outside_h382
PASS [   1.910s] (3/5) daemon tests::outside_h382_tests::no_leaf_of_a_listed_tools_part_or_of_its_answer_stands_below_the_data_home
Summary [   3.487s] 5 tests run: 5 passed, 4883 skipped
```

The test plants a marker of its own (`h382markNNNNmadeNNNNup`) in every leaf of two rows, in OpenCode and in Pi: the part of a listed tool (`vault`) and the row of the model that answers it. Then it plays the turn, forty exchanges, a fold and one more pass with every consent on (capture, source capture, the review's gate open), and searches every file and every cell below the data home, inflated cells too, and every request to the summarizer.

| | OpenCode | Pi |
| --- | --- | --- |
| markers in what the rule withholds | 41 | 22 |
| of them under names that the harness itself writes (`state.output`, `state.title`, `state.metadata.*`, `state.attachments[]`; `content[].text`, an image's `data`, `details`, `details.truncation.content`; the answer's text, reasoning or thinking with their signatures and metadata, its file and patch parts, its call's arguments, title and metadata, Pi's `errorMessage`) | 18 | 10 |
| of them under names that the harness does not write there but a decoder reads or a cut leaves (a flat `output`, `error`, `result`, `text`, `title`, `content`, `details`, `data`, `metadata`, `attachments` on the part; `state.raw`, `state.result`, `state.stdout`, `state.content`, `state.details`, `state.error`, a note beside `state.time`; in the answer a part of an unknown kind, `info.note`, the call's flat `input` and `args` and its `state.raw`; in Pi `output`, `text`, `result`, `summary`, `error`, `title`, `display` on the result's message, a note on a text part and on a call, a part of an unknown kind in the result and in the answer, `details` on the answer) | 23 | 12 |
| places that hold one of them | **0** | **0** |
| the two controls (what the user typed; the result of the answer's own call, which the rule keeps): places each | 5 and 5 | 5 and 5 |

The controls' places, word for word from the probe that the test was made of (`outside/h382/runs/nextest-probe-leaves.log`), for OpenCode: `a request to the summarizer`, `data/eidnara/context/store.db-wal`, `data/eidnara/context/store.db:made_copies.payload inflated` (the fold's retained publication), `data/eidnara/context/store.db:tags.source_bytes`, and `kernel/artifacts/objects/a5/a23a58...` (a published source). So the scan sees a kept text in the store, in the fold, in the summarizer's request and in a captured source, and sees none of the 63.

**For the statement.** No case. A result of a listed tool and the answer to it leave nothing in a persistent prompt, a summary, a captured source, the stored history, the capture queue or a request of the daemon's own, also where the row carries the content under a name that the cut does not know. The reason is one layer further than the cut: the source adapters take units by a list of fields to read (`crates/daemon/src/harness_sources.rs:520-620` for OpenCode, with `leaves_out` for a listed tool; `pi_units` for Pi), so a field that the cut leaves in a row is read by nobody.

**What the system itself suggests, and what I did not build.** The cut by names to drop does no work that the adapters' lists do not already do for publication, and it is the only place in the two forms where a new field of a harness would be kept by default. Its doc comment states the other shape ("What stays of a call is its ids, its name, its input, its state and its times"). A cut that keeps those and nothing else would make the comment true and the second form closed by construction. I did not build it: with 0 of 63 leaves kept there is no present case, and by the owner's rule that is a reason to leave it. The prototype of the other finding (`TransientTools::named_by`) does use that shape, for the one place where a case stood.

**Limits.** One window per harness, one moment of search (behind the fold and a further pass), no kill, no real harness, no log file (the daemon's log goes to the test's standard error, which I did not search for these markers; the tree's own test `the_log_names_each_path_once_for_a_route` searches a child's log for results). A marker is 22 letters and digits, so a place that keeps a result re-encoded would be missed; h284 looked at re-encodings.
