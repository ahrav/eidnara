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

`records/<walk>/` holds the small files as they were written (tables, lists, the words of each surface);
`records/all-records.tar.xz` holds every file of every walk, the whole body of each request that the peer received among
them (`req-NNN-<step>-<caller>.json`: `body` is the request as it came, `said` what the seat's script answered where it
answered in place of the campaign's script).

The seat's findings stand as requests to the campaign's lead; `requests/` holds them as filed.
