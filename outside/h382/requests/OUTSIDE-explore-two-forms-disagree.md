OUTSIDE explore: the answer is a step in the blocks and a whole row in source capture, so a listed tool costs the calling step's text as a source (1 source to 0)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h382 (explore, system), for the source's statement O3.3, host x86_64 (`uname -m`). A probe on the tree of `b7f3483d1b` of `eid-outside/eid-1/outside-h382-system`, whose daemon is the default branch's (`33bded449b`) but for the name of a row without an id; the rows of this probe hold ids. Debug build, the daemon's in-process harness. The probe's source stands on the branch as `outside/h382/probes/probes.rs.txt` (`probe_the_calling_steps_text`), its record as `outside/h382/runs/nextest-probe-calling-step-and-pi-dangling.log`.

**What it is.** The rule on a transient answer is built twice, and the two builds draw the answer's line in two places. For the blocks, the answer is a step: "the first assistant message, or the first step of one that holds several" (`TransientAnswers::of`, `crates/daemon/src/transient.rs`), and the documents say the same ("where a harness records several model steps in one message, the rule follows the step that answers the result", `docs/host-wire-protocol.md`). For the harness's own rows, which source capture reads, the answer is the row: `TransientAnswers::cut_from` takes every part that is no tool part out of a row that holds an answer (`crates/daemon/src/transient.rs:353-384`). So where the model's step that calls a listed tool and the step that answers its result stand in one row of OpenCode, the calling step's own text, which is no answer and which the rule keeps, is cut from the row that source capture is given.

**The run.** One OpenCode row of the model with two steps: `step-start`, a text "I look. <control>", the call of `vault` with its result, `step-finish`, `step-start`, a text <answer>, `step-finish`; then forty exchanges, a fold and one more pass, with every consent on, searched behind the turn and at the end. Word for word:

```
PROBE listed FOUND a request to the summarizer: control.calling.step.text
PROBE listed FOUND data/eidnara/context/store.db-wal: control.calling.step.text
PROBE listed FOUND data/eidnara/context/store.db:made_copies.payload inflated: control.calling.step.text
PROBE listed FOUND data/eidnara/context/store.db:tags.source_bytes: control.calling.step.text
PROBE listed: 4 places
PROBE unlisted FOUND a request to the summarizer: control.calling.step.text
PROBE unlisted FOUND a request to the summarizer: steps.answer.text
...
PROBE unlisted FOUND kernel/artifacts/objects/21/ec2b3b2657a9759af11d68fef541d19af5f38d465726f81dfd24f9e68c1d16: steps.answer.text
PROBE unlisted FOUND kernel/artifacts/objects/dd/122f744c91a6b4a9dd6de02963bd9a804f7fdb8123cbd0bc6efb63f453a389: control.calling.step.text
PROBE unlisted: 10 places
```

| | `vault` listed | no tool listed |
| --- | --- | --- |
| the answer's text: places | 0 | 5 |
| the calling step's text: in the store's tag row, the fold's publication, a request to the summarizer | 3 of 3 | 3 of 3 |
| the calling step's text: as a published source (an object under `kernel/artifacts/objects/`) | **0** | 1 |

**For the statement.** No case against it: the answer is kept nowhere, and the disagreement is on the side of keeping less. It is a case of the other kind, a durable text that the product says it captures and does not: with a tool listed, the exact text of a step that only called the tool is no captured source, while the same text is summarized and stored in the session's history. The sentence that the run contradicts: `docs/host-wire-protocol.md`, "`source_capture.enabled` consents to a different capture: the daemon retaining the exact bytes of user and completed assistant message text, tool outputs, tool errors ... It retains no result of a transient tool and no transient answer (below)." The calling step's text is completed assistant text and neither of the two.

**Where it stands in the seat's other measurements.** In the test of every leaf (`OUTSIDE-explore-every-leaf.md`, the window with two steps) the same text was a third control and stood in 4 places of 5; this probe adds the run with no tool listed, which shows that the fifth place is lost to the list and not to the shape of the row. Pi writes one step a message, so Pi has no such row. I did not measure how often OpenCode writes a message of several steps; the documents and the tree's own tests provide for it.

**What I would change.** One owner for the line: cut a row by the marks of its blocks, which the decoder can carry since it knows the part that each block came from (`block_metas` in `crates/daemon/src/codec/opencode.rs`, dropped today when the decode ends), in the place of a second rule over the row's parts. Or, as the smaller change, say in the documents that source capture leaves out every text of a message that holds an answer. I built neither: the first is a ticket's work in the codec, and the second is a sentence.

**Limits.** One window, in-process, no real OpenCode; the published sources are counted by the marker's bytes in the kernel's artifact objects, at two moments.

**Added at 01:05 UTC, a second probe (`probe_a_step_behind_the_answer`, `outside/h382/runs/nextest-probe-later-step.log`).** A row of three steps: the call of `vault`, the answer with a call of its own, and a step behind the answer with a text. The documents say that a transient answer is "not every step of the message that holds it" (`docs/portable-contract.md`), and the blocks hold to that: with `vault` listed the later step's text stands in the store's tag row, the fold's publication and a request to the summarizer, as the calling step's text does, and the answer's text and its call's arguments stand in 0 places. Source capture again takes the row whole: with the tool listed the published sources hold the result of the answer's call alone (1 object), and with no tool listed they hold the calling step's text, the answer's text, the later step's text and that result (4 objects). So a listed tool costs both of the row's other texts as sources, 2 to 0.
