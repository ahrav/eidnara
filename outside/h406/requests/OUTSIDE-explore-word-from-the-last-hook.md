OUTSIDE explore: the word can come from the last hook ahead of the request: with Pi's `context_with_system` the serve count is 5 where 5 Pi sessions were given the memory (tip 8, an acknowledgement behind the publication 6)

## What I need

Nothing. This is an outside seat's finding for the lead. It adds a fourth part to `OUTSIDE-explore-prototype-applied-revision` and one column to `OUTSIDE-explore-serve-counted-for-unapplied-answer`, both of which the lead took before this run was made.

## What I have

Seat h406 (explore, system; O5.3). Host x86_64, 96 cores. Branch `eid-outside/eid-1/outside-h406-system`; Pi 1.10.0 in the test's process with the repository's plugin and a faux provider, and as a real process in RPC mode with the mock provider; the fixture daemon of the branch.

**What was left open.** In every variant so far the measure of "applied" was the pass client's own word at its publication. One session showed where that word is wrong: a second Pi extension, registered behind the plugin, puts Pi's own messages back in its `context` handler. The plugin had published, so it acknowledged, and the serve was counted (+1 where 0 is right) though neither request of the session held the memory.

**What Pi offers.** Pi 1.10.0 fires `context_with_system` "before each LLM call, after every `context` handler has run" (`@earendil-works/pi-coding-agent`, `dist/core/extensions/types.d.ts:724`). A probe extension in the test's session saw it fire once for each request beside `context` (2 and 2 over two prompts); `before_provider_request` did not fire with the faux provider (0), so I used the first.

**The fourth part of the prototype.** The pass client hands the word of an applied answer to a harness that asks for it (`confirmLater` of the pass source). Pi's plugin keeps the answer's revision and the first message of what its pass published until `context_with_system`, and compares that message with the first one of Pi's request that is no system message, as JSON text: where the two are equal, the plugin sends `transform.ack` if the answer asked for one; where they are not, the plugin tells the client that the answer did not go out (`notSent`), and the next request names it by neither member. 51 lines added and 11 taken out in `packages/opencode-plugin/src/hooks/context/transform-session-client.ts`, 67 added in `packages/pi-plugin/src/index.ts` and `src/transform/pi-transform.ts` (comments among them). The OpenCode plugin is unchanged and acknowledges behind its publication as before.

**The same eight Pi sessions** (`OUTSIDE-explore-serve-counted-for-unapplied-answer`), `review.use_outcome` for the seeded memory behind each:

| session | requests that held the memory | tip | acknowledgement behind the publication (measured before this part) | acknowledgement from `context_with_system` | next request's word alone, with this part | right |
|---|---|---|---|---|---|---|
| two prompts | 2 of 2 | 1 | 1 | 1 | 1 | 1 |
| three prompts | 3 of 3 | 2 | 2 | 2 | 2 | 2 |
| one prompt | 1 of 1 | 3 | 3 | 3 | 2 | 3 |
| a second extension undoes the plugin's array | 0 of 2 | 4 | 4 | 3 | 2 | 3 |
| window 20,000 tokens, first prompt 30,000 bytes | 2 of 2 | 5 | 5 | 4 | 3 | 4 |
| 40,000 bytes | 1 of 2 | 6 | 6 | 5 | 3 | 5 |
| 50,000 bytes | 0 of 2 | 7 | 6 | 5 | 3 | 5 |
| 60,000 bytes | 0 of 2 | 8 | 6 | 5 | 3 | 5 |

Two runs of the new column gave 1, 2, 3, 3, 4, 5, 5, 5 both times, with 5 acknowledgements in the 16 requests. The daemon's lines of the undone session, word for word in their named fields: `1 HARD applied_named=- previous_named=- first`, `2 SOFT+ applied_named=- previous_named=- named_none`; before this part its second request named the first answer by both members.

**That nothing else moved.** A real Pi process (RPC mode, 32 prompts, the acknowledgement now sent from the hook): 32 answers, 29 moved the boundary, 29 acknowledged, 31 of 31 named by the next request, 32 of 32 passes applied. With three restarts: 28 moved, 28 acknowledged. With 48 tool calls: 66 answers, 32 moved, 32 acknowledged, 65 of 65 named. The whole test sets of the two plugins with the part in: 1,779 pass, 0 fail in 59 files (Pi), and 7,619 pass, 2 skip, 0 fail in 238 files (OpenCode); `bun run typecheck` and `biome check` on the three files are clean. The test on the branch now holds the undone session as its fourth: `bun test outside-h406/serve-count.test.ts` fails as the daemon stands with "Expected: 2, Received: 4" and passes with the daemon under the switch `ack`.

**To run it again.**

```
git fetch origin eid-outside/eid-1/outside-h406-system && git checkout FETCH_HEAD
export PATH=/opt/node/line-24/bin:$PATH
bun install --frozen-lockfile && bun run --cwd packages/shm-native build:native && bun run build
cd packages/e2e-tests && S=$(mktemp -d "$TMPDIR/h406.XXXXXX") && mkdir -p $S/t
E="H406_SCRATCH=$S H406_WINDOWS= H406_EXTRA_MEMORIES=30 H406_SCAN_WINDOW=20000 H406_SCAN_BYTES=30000,40000,50000,60000"
env $E H406_NAME=serves-ack H406_SERVE_AT_CONFIRMATION=ack bun outside-h406/serves.ts
jq -c '[.sessions[] | .use_outcome.served_sessions]' $S/out/serves-ack.json          # [1,2,3,3,4,5,5,5]
TMPDIR=$S/t bun test outside-h406/serve-count.test.ts                                # 1 pass, 1 fail
```

Records: `outside/h406/out/hook/` on the branch (`serves-ack.json`, `second/serves-ack.json`, `serves-next.json`, `serves-switch-0.json`, `real-pi-ack.json`, `real-pi-restart-ack.json`). The columns of the acknowledgement behind the publication stand in `outside/h406/out/serves-ack.json` and were measured at `667b6b62ab`.

**Limits.** Pi alone: the plugin interface of OpenCode 1.19.6 (`-ai/plugin`, `dist/index.d.ts`, lines 175 to 316) has no hook that carries the messages behind `experimental.chat.messages.transform`; `chat.params` and `chat.headers` come later and carry none. There the word stays the client's at its publication. The check is of one message; an extension that keeps the first message and takes out another part of the answer passes it, and so does a `context_with_system` handler registered behind the plugin's, or a replaced provider payload. A first version of the check looked for the string `<session-history>` in that message and gave the same eight counts; the comparison of the whole message replaced it, since a pass whose output begins with one of Pi's own messages would have read as not sent. One host, a fixture daemon in a debug build, faux and mock providers, two runs.

**What I would change.** Where the harness has a hook behind every other extension's change, send the word from there, and have the client forget an answer that did not go out; in Pi that hook exists and costs one check of one message for a request.
