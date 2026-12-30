OUTSIDE explore: what one typed message costs the host's model under `capture` with `infer`: about 25 KB of leased work a piece once the workspace holds 64 memories, paid a message where the host asks at each turn's end and a fifth of that where it asks behind five

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h374 (explore, system; O5.2, and the cost side of O5.4), host x86_64. Build: the head of
`eid/eid-1/2167-gateway-serves-capture` (`cd8a1ac191`); Claude Code 2.1.358 as the host's model runner; a scripted
model that counts `input_tokens` as request bytes over four. Branch `eid-outside/eid-1/outside-h374-system`,
`outside/h374/` (`records/hooklog/fill-40.jsonl`, `fill-300.jsonl.gz`, `cap-14-batch.jsonl`,
`records/leased-system.txt`, `records/peer-bulk-nobody.jsonl.gz`).

**What I saw.** Under `infer` the model work of a capture is the host's bill, and no document or test says what a piece
weighs. Measured on this build: every piece carries the same `system` of 11,043 bytes, and its `prompt` carries the
workspace's stored memories as `existing_memories`, every one of them up to 64, at about 210 bytes an entry for rules of
about 118 characters. A host that asks for work at each turn's end (the plain reading of "a host asks until `idle`")
pays that whole weight for each typed message.

**The run.** `bash rig/fill.sh fill-40 …` and `bash rig/fill.sh fill-300 1001 1300 h374bulk`: one headless Claude Code
run a rule, the hook hands the typed sentence in and asks `work` at `Stop`; 340 runs, 340 pieces, each `taken`. Read
from the hook's lines (`jq` over `.pieces[]`: `prompt_bytes`, the count of `existing_memories` in the leased prompt,
and the harness's own `usage.input_tokens` and `total_cost_usd` of the run that did the piece):

| Memories stored before the message | `existing_memories` in the piece | `prompt` bytes | `system` bytes | `input_tokens` by the harness | Cost figure of the harness |
| --- | --- | --- | --- | --- | --- |
| 13 | 13 | 2,463 | 11,043 | 3,677 | 0.0165 |
| 32 | 32 | 6,434 | 11,043 | 4,746 | 0.0208 |
| 52 | 52 | 10,614 | 11,043 | 5,871 | 0.0253 |
| 54 | 54 | 10,706 | 11,043 | 5,902 | 0.0254 |
| 64 | 64 | 12,826 | 11,043 | 6,472 | 0.0277 |
| 133 | 64 | 13,742 | 11,043 | 6,701 | 0.0286 |
| 353 | 64 | 13,742 | 11,043 | 6,701 | 0.0286 |

The curve rises by one entry (209 to 212 bytes) a stored memory and is level from the 64th on: 24,785 bytes of leased
`system` and `prompt` a piece. At the scripted model the 300 capture requests of the second fill held 8.0 MB, 26,698
bytes each on average, beside 15.1 MB for the 300 turns of the sessions themselves (50,453 each): asked at each turn's
end, the capture added one model call a turn and a little over half of the session's own request bytes. The harness
summed its own cost figure to 8.56 for those 300 pieces; that figure is Claude Code's price table for its default model
name applied to the script's token counts, so it shows that the harness's accounting sees each piece, and no real
price.

**The same five messages, asked for once** (cell `cap-14-batch`: five typed messages of one session by `--continue`,
`H374_WORK=none` for four of them and `work` at the fifth `Stop`):

```text
{"work":"work","result":"taken","prompt_bytes":13664,"messages":5,"existing":64,"in":6694,"cost":0.032576}
{"work":"idle"}
```

One piece of five sources, 24,707 bytes of `system` and `prompt`, five records stored, against five pieces of 24,785
bytes each where the host asks behind every message: 4,941 bytes a message in place of 24,785, and one model call in
place of five. The branch's document has the sentence that makes it so ("as a rule makes one piece of work of the
parts that wait"), without a figure and without the advice.

**Where it stands.** `crates/portable-gateway/src/capture.rs` passes the daemon's leased `system` and `prompt` through
whole; the weight is the daemon's extraction prompt and its candidate set of stored memories, which the plugins' own
capture pays on the model that the user's file names. For a host on the contract the same weight is new in two ways:
it is on the host's meter, and how often it is paid is the host's choice of when to ask.

**What I would change.**

- In the contract's section Capture (or beside the reference host of T5, #2196), say what a piece carries that does
  not depend on the parts (the system prompt and up to 64 stored memories; here 24.8 KB at 64) and that a host which
  asks for `work` behind several messages, or at a session's end, pays it once for them. The contract states the
  ceilings (65,536 and 262,144 bytes) and a host that budgets its model needs the usual weight.
- For the evaluation milestone: the comparison's cost columns have no row for capture's work on a host's model; this
  curve is the first figure for it, on one build, with short rules.

**Limits.** Rules of one length (about 118 characters); a longer rule makes a longer entry, and I did not look for a
cut of an entry or for the candidate set's own rule beyond the count of 64. Token counts are the script's (bytes over
four), so only the bytes are measurements. One build, one host; the fills ran once each. The messages a piece can hold
were tried up to five.
