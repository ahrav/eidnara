# One thing by itself: the walk of the outside seat h586

An outside seat's measurement for the source's statement O5.2 (campaign eid-1, seat h586, lens use, word usability).
It stands on this branch alone, which opens no pull request and lands nowhere.

A person installs Eidnara from a build's five tarballs by the README, has one session with everything on, turns things
off by the README's words, and works a scripted session in Pi 1.10.0 or OpenCode 1.19.6. The model is the repository's
scripted Bedrock peer (`packages/e2e-tests/src/bedrock-peer`), started inside the driver: no real model is asked. The
driver writes down each request that reaches the peer and counts, for the second session, what the person asked about:
the requests that offer `eidnara_reduce`, hold a tag, hold a `<project-memory>` block, show a fold or hold a
`[dropped`, the summarizer's calls, the calls that read the session for memory, and the project's memories.

## Run it

Needs on `PATH`: Node.js 24.24.0 as nodejs.org ships it, Bun 1.3.14, npm, OpenCode 1.19.6, `openssl`, `script`, `git`.

```bash
# 1. The build's tarballs, by the README's Install block, into a room of your own. The room's path has 84 bytes or
#    fewer, since each cell's data root lies below it.
export H586_ROOM=<a new directory>
mkdir -p "$H586_ROOM/dist-tarballs"
#    ... README: cargo build, build:native, bun run build, payload:release, then
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination "$H586_ROOM/dist-tarballs")
done

# 2. Install them, install Pi, and walk `eidnara setup` for both harnesses at a pty. Once.
outside/h586-usability/make-room.sh "$H586_ROOM"

# 3. One cell. Its log is $H586_ROOM/runlogs/<harness>-<cell><suffix>.log, its records $H586_ROOM/c-<harness>-<cell><suffix>/rec.
H586_TURN_MS=1500 H586_SUMMARY_MS=20000 outside/h586-usability/run-cell.sh opencode fold-only -slow
jq -c '{withReduceTool, withTagInMessageText, withBlock, withFold, withDropMark, callers}' "$H586_ROOM/c-opencode-fold-only-slow/rec/summary.json"

# 4. The tool mode once, in a cell's room whose data directory still stands.
cd packages/e2e-tests && bun ../../outside/h586-usability/toolmode.ts "$H586_ROOM/c-opencode-fold-only-slow"
```

A cell ends with `eidnara daemon stop` for its own data root. Delete a cell's `data` directory when it has ended; `rec`
is small.

## The cells

`all-on`, `capture-only` (her words), `block-only`, `fold-only`, `drops-only`, and beside them `no-reduce`,
`fold-only-project-file`, `fold-only-perm-star`, `fold-only-perm-deny`, `fold-only-agent-allows` (the ways to write
OpenCode's switch), `drops-only-pause` and `drops-only-pause-early` (330 s away from the keyboard), and
`fold-only-no-cuts`: the fold-only cell with `compaction.edits` written `false`, for a build in which that key stops
Eidnara's own cuts of tool output. `driver.ts` says what each writes into which file.

## What the default branch at e4cd14f15f gave (1 January 2027, x86_64, one run each but where two stand)

Requests of the second session, of 32 or 33, that hold a `[dropped` in a session without `eidnara_reduce`:

| Cell | No wait between messages | `H586_TURN_MS=1500` | `H586_TURN_MS=1500 H586_SUMMARY_MS=20000` |
|---|---|---|---|
| `opencode fold-only` | 4, 4 | 0 | 4 |
| `opencode fold-only-no-cuts` | 4 | 0 | 4 |
| `pi fold-only` | 0 | 0 | 4 |
| `pi fold-only`, `H586_LINES=90` | 5 | 0 | 5 |
| `pi fold-only-no-cuts` | not run | not run | 4 |
| `pi fold-only-no-cuts`, `H586_LINES=90` | 5 | 0 | 5 |

On a build whose `compaction.edits: false` stops the cuts, the cells `fold-only-no-cuts` are expected to give 0 in the
third column, with the summaries still coming (`withFold` above 0) and the tool and the tags still absent.

The other cells and the findings stand in the seat's requests to the campaign's lead (`OUTSIDE-use-result-table`,
`OUTSIDE-use-result-table-2`).

## Limits

One window (30,000 tokens), one script of turns, a scripted summarizer that writes one line a message, Pi in RPC mode
and OpenCode through `opencode serve`. A count is of one run unless two numbers stand.
