# Outside seat h378 (use, usability): "I told it in the answer box"

This directory stands on the seat's own branch, `eid-outside/eid-1/outside-h378-usability`, and lands nowhere. It holds
the walks of the seat's bet for the source's statement O5.3 (an applied edit is confirmed before history advances, and a
user instruction stays distinct from untrusted tool output) and the records that its findings cite.

- Build: the README's Install steps, run as written at `7230f256684e4a1f01f15a846439f82458538857` on an x86_64 host
  (`walk/build.sh`), five tarballs, `npm install` in a directory of its own.
- Harness: OpenCode 1.19.6 with the plugin and the daemon of that install. Pi has no tool by which the agent asks.
- Provider: the campaign's scripted Bedrock peer (`packages/e2e-tests/src/bedrock-peer`) with the two additions of seat
  h351 (`walk/peer.ts`: it keeps each request's body, and a script can answer with a tool call) and one of this seat (a
  scripted answer reports the input tokens that the walk sets). No request left the machine for a model.
- The person: `walk/lib.ts` answers the agent's `question` tool and OpenCode's permission question as OpenCode's own
  clients do (`POST /question/<id>/reply`, `POST /permission/<id>/reply`).
- The walks name this host's paths (`/data/tsw/checkout`, the seat's scratch directory). They ran with
  `PATH=/opt/node/line-24/bin:$PATH bun <name>.ts` from the scratch copy of `walk/`; a record directory is named by
  `H378_NAME`.

| Walk | What it does | Records |
|---|---|---|
| `walk-a.ts` | one session: a typed message (control), eight typed answers, a chosen option, a comment on a line, a program that prints OpenCode's answer sentence; the list, `show`, the next session's block and a search | `records/walk-a`, `walk-a-run2` |
| `walk-a.ts` with `H378_TRANSIENT=1` | the same with `retention.transient_tools: ["question"]`, and a grep of the data root | `records/walk-a-transient` |
| `walk-b.ts` with `H378_MODE=reduce` | the agent's `eidnara_reduce` over the tags of a typed message, a typed answer, a printed line and a spent log; eight turns under pressure | `records/walk-b-reduce`, `-run2`, `-run3`; with `H378_LOW=1` `records/walk-b-reduce-low` |
| `walk-b.ts` with `H378_MODE=fold` | the same session behind `/eidnara-wrapup 2`: the summarizer's transcript and the request behind the fold | `records/walk-b-fold` |
| `walk-c.ts` | the fold with a summarizer scripted to emit a fact for each marked sentence, and an extractor that names nothing | `records/walk-c` |
| `walk-d.ts` | a refused permission with a typed line of feedback: memory, the next block, the fold's transcript | `records/walk-d`, `walk-d-run2` |
| `walk-e.ts` | the memory and a file disagree: the agent asks as the block tells it to; one disagreement settled by a chosen option, one by a typed answer; with `H378_CONTROL=1` the correction typed as a message | `records/walk-e`, `walk-e-control` |
| `walk-f.ts` | a task handed to OpenCode's `general` subagent, which is named no `question` tool | `records/walk-f` |
| `walk-g.ts` | a comment on a line, a typed answer and the line of a refused permission under one `eidnara_reduce`; with `H378_FILLERS=14` as far as the refusal's drop | `records/walk-g`, `walk-g-long` |
| `walk-h.ts` | the turn with the typed answer taken back, at once and (`H378_WAIT=1`) behind memory's read | `records/walk-h`, `walk-h-wait` |
| `walk-i.ts` | a fold that is published while the answer box is open; with `H378_WRAPUP=1` the person's own `/eidnara-wrapup 2` meanwhile | `records/walk-i`, `walk-i-wrapup` |
| `walk-j.ts` | the person answers and then stops the agent while the model's answer is on its way; with `H378_CONTROL=1` a typed message's turn stopped | `records/walk-j`, `walk-j-control` |
| `walk-k.ts` | OpenCode's terminal itself (`opencode attach` at a pseudo terminal): the answer box and the permission question answered with keys, and the screen while the agent's drop takes the answer out; with `H378_TUI=1` the terminal has Eidnara's terminal plugin | `records/walk-k`, `walk-k-run2`, `walk-k-tui` |
| `walk-k2.ts` | the terminal at a subagent's refused permission, where it takes a typed line | `records/walk-k2` |
| `walk-a.ts` with `H378_SOURCES=1` | walk A with `source_capture.enabled` | `records/walk-a-sources` |
| `walk-e.ts` with `H378_KEEP=1` | walk E with the plugin's log kept | `records/walk-e-log` |
| `walk-b.ts` with `H378_MODE=reduce H378_NODROP=1 H378_FILLERS=16` | the session of walk B with no call of `eidnara_reduce`, sixteen turns | `records/walk-b-nodrop` |
| `walk-b.ts` with `H378_MODE=reduce H378_NODROP=1 H378_NOSUMMARY=1 H378_TOP=29000 H378_FILLERS=20` | the same session with no call of the tool and a summarizer that gives no usable summary, twenty turns, on the install of `f33db02f65` | `records/tip2-walk-b-nodrop-nosummary` |
| walks A, B (both modes), D and G again | on an install of the default branch's tip of 23:51 UTC, `f33db02f65` (`walk/build-tip2.sh`) | `records/tip2-*` |

The branch also holds two commits on the product's tree, both on `crates/daemon/src/transform.rs`: a failing test
(`an_agent_drop_of_an_answer_to_the_question_tool_is_refused_and_leaves_the_queue`, which fails at `7230f25668`) and a
prototype that makes it pass (`split_user_text_drops` also refuses the drop of a result of the tool `question`).
`records/prototype/` has the test's output at the tip and with the prototype, and `records/proto-*` the walks B and G
run again on an install of the prototype. `prototype/readme-sentences.patch` is a patch of the README's sentences on the
answer box, kept as a file and not applied to the tree.

`records/<walk>/` holds the small files as they were written (tables, lists, the words of each surface);
`records/all-records.tar.xz` holds every file of every walk, the whole body of each request that the peer received among
them (`req-NNN-<step>-<caller>.json`: `body` is the request as it came, `said` what the seat's script answered where it
answered in place of the campaign's script).

The seat's findings stand as requests to the campaign's lead; `requests/` holds them as filed.
