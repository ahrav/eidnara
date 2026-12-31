OUTSIDE explore: prototype, an answer's row is cut by the marks of its blocks (the other steps' texts, 0 sources to 2; nothing of the answer kept)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h382 (explore, system), for the source's statement O3.3, host x86_64 (`uname -m`). The prototype is commit `70d7a59321` on `eid-outside/eid-1/outside-h382-system`. It is the first of the two changes that `OUTSIDE-explore-two-forms-disagree.md` names, built after that request was filed, and measured against the cut as the default branch has it (`crates/daemon/src/transient.rs` of `33bded449b`, which the branch held unchanged up to `7d745827b6`). Debug build, the daemon's in-process harness. No pull request, and nothing of it is in a ticket's tree.

**The rule, with one owner.** The blocks already say which blocks of a message are an answer (`TransientAnswers`, by message id and block index), and the decoder already knows which part of OpenCode's row each block came of (`BlockMeta::native_index` in the sidecar of `codec::opencode::decode_opencode_sidecar`). `TransientAnswers::cut_from` now asks for that and cuts the parts of the withheld blocks alone, in the place of every part that is no tool part. Where the decoder names no part for a withheld block, and for a row of Pi's, which holds one step, the row is cut whole as before. 23 lines added and 2 taken out, in one function.

**The comparison.** One OpenCode row of three steps with `vault` listed: the call of `vault`, the answer with a call of its own, a step behind the answer; a turn, forty exchanges, a fold and one more pass, every consent on, searched at two moments. `cargo nextest run --profile ci -p daemon --lib --locked the_other_steps_of_an_answers_row`:

| | the cut by rows (default branch) | the cut by the blocks' marks (`70d7a59321`) |
| --- | --- | --- |
| the test | `FAIL`: `assertion left == right failed: control.calling.step.text`, `left: 0`, `right: 1` | `PASS [ 0.951s]` |
| published sources that hold the calling step's text | 0 | 1 |
| published sources that hold the text of the step behind the answer | 0 (probe, `OUTSIDE-explore-two-forms-disagree.md`) | 1 |
| published sources that hold the result of the answer's own call | 1 | 1 |
| places that hold the answer's reasoning, its text, its call's arguments, or the listed result | 0 | 0 |
| the test of every leaf (73 markers in four windows) | passes | passes |
| the daemon's whole in-process run | `4869 tests run: 4869 passed (3 slow), 19 skipped` | `4870 tests run: 4870 passed (3 slow), 19 skipped` |
| clippy with `-D warnings`, the format check | exit 0 | exit 0 |

No test of the tree turned: none pins the cut by rows.

**What it leaves open, and its price.** (1) The cut now leaves in the row what the decoder makes no block of: a `snapshot`, `patch`, `agent` or `retry` part, and a tool part whose call an earlier part already emitted. Before, an answer's row lost them with everything else. The source adapters read a row's text parts and tool parts by a list of fields and read none of these (`crates/daemon/src/harness_sources.rs`), and the test of every leaf holds a patch part in an answer whose markers stand nowhere; a later reader of cut rows would have to know it. (2) Source capture decodes the window once more for each offer that holds an answer; I did not time it. (3) Memory capture is untouched: a fragment that OpenCode's plugin offers is still held and dropped by its message (`crates/daemon/src/memory_capture/held.rs`), which the documents say ("classifies its message"), so the other steps' texts of such a message are still not offered for memory. (4) No real OpenCode; I did not measure how often OpenCode writes a message of several steps.

**Decisions.** I took the first of the two changes because it removes the second rule and leaves the documents as they are; the other, a sentence that says source capture leaves out every text of a message that holds an answer, stays open to the lead as the smaller one. I kept the old cut as the fallback where the decoder names no part, so that a block without a part is cut as before.

**Added at 01:25 UTC, the cost that the request left untimed** (`probe_the_cost_of_the_further_decode`, `outside/h382/runs/nextest-probe-cost.log`; debug build, this host, 96 cores, one thread, 21 runs for each size, given as the least, the median and the most, which is also the spread of the build against itself). One OpenCode window with one answer and 40, 400 and 2,000 further exchanges of about 4 KB a message. Word for word:

```
PROBE rows=82 bytes=332401 answers=1 decode_ms(min,median,max)=(0.23, 0.24, 0.28) cut_from_ms(min,median,max)=(0.28, 0.28, 0.42)
PROBE rows=802 bytes=3319445 answers=1 decode_ms(min,median,max)=(2.40, 2.43, 2.47) cut_from_ms(min,median,max)=(2.72, 2.73, 2.78)
PROBE rows=4002 bytes=16600249 answers=1 decode_ms(min,median,max)=(14.93, 15.14, 15.47) cut_from_ms(min,median,max)=(16.74, 16.89, 18.08)
```

So the further decode is 0.7 to 0.9 ms for each megabyte of the window and is about nine tenths of what `cut_from` then takes (0.28 ms at 332 KB, 2.7 ms at 3.3 MB, 16.9 ms at 16.6 MB); it runs in source capture's offer behind the answered pass and only for a window that holds an answer, since `cut_from` returns at once where there is none. Not measured: a release build, and a window with many answers (the decode is one for the window whatever their number).
