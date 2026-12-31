OUTSIDE use: a client that offers an earlier revision is answered `2025-11-25`; the protocol's own client library of three earlier releases then ends the connection, and answering the offer brings 3 of 3 through

## What I need

Nothing. This is an outside seat's finding for the lead. It is the smallest of the seat's findings: no harness on this host needed the change today, and the finding says so.

## What I have

Seat h425 (use, usability; O5.2, "a harness with tool access alone still gets retrieval"). Host x86_64. Build: the default branch at `0826bd0a30d993465cb880482994c2e49a7394cc`, installed by the README's Install block; the README's launch that maps the checkout `alpha`; two seeded records hold the made-up word `zorvex`.

**The decision.** D100 in `docs/DECISIONS.md`: the mode "speaks one revision of the Model Context Protocol, `2025-11-25`, and answers an `initialize` with that one whatever a client offers … A second revision is added when a harness is seen that needs it." The README: "serves Find and Read as two tools on standard input and output, in revision `2025-11-25`".

**What the harnesses offered** (the launch's own line on standard error, kept by a wrapper of the seat's, `rig/launch-tee.sh`):

| harness, installed from the registry today | offered | served | went on |
|---|---|---|---|
| Claude Code 2.1.358 | `server/discover` first, then `2025-11-25` | `2025-11-25` | yes |
| Codex CLI 0.47.0 (October 2025), 0.121.0 (April 2026), 0.180.0 | `2025-06-18` | `2025-11-25` | yes: `tools/list` and both calls followed |
| Gemini CLI 0.10.0 (October 2025), 0.20.0, 0.74.1 | `2025-11-25` | `2025-11-25` | yes |
| Qwen Code 0.35.1 | `2025-11-25` | `2025-11-25` | yes (`qwen mcp list`: Connected) |
| OpenCode 1.19.6 without the plugin | `2025-11-25` | `2025-11-25` | yes |

So 9 of 9 harness releases went on, and no harness "is seen that needs it" on this host. Two things stand behind that count. Codex offers `2025-06-18` in three releases over fourteen months and is told another revision each time; it goes on because its client does not hold the server to the offer. And the old Gemini releases offer the newest revision only because `npm install` today resolves their range of the protocol's library to its newest release; a copy installed in October 2025 holds the library of that month.

**The protocol's own client library, by release** (`@modelcontextprotocol/sdk`, a client of 25 lines, `rig/sdk-client.mjs`: connect, list, one Find):

```
sdk 1.0.4:  Error: Server's protocol version is not supported: 2025-11-25
sdk 1.12.0: Error: Server's protocol version is not supported: 2025-11-25      the launch's line: {"event":"initialize","offered":"2025-03-26","served":"2025-11-25"}
sdk 1.17.5: Error: Server's protocol version is not supported: 2025-11-25      the launch's line: {"event":"initialize","offered":"2025-06-18","served":"2025-11-25"}
sdk 1.32.3: connected; tools memory_find,memory_read; Find gave 3 blocks, 2 results
```

3 of 3 earlier releases end the connection at the answer, as the protocol tells a client to do with a revision it does not know. The lines themselves are not what stops them: a client of the seat's own (`rig/probe.ts`) that offers `2024-11-05`, `2025-03-26` or `2025-06-18` and reads on past the word got the listing, the Find (three blocks) and the Read under each, 3 of 3. The person in such a harness is told by the harness, if at all, that the server's revision is not supported; the launch's line that names both revisions stands on standard error, which the harnesses I ran do not show (the finding `OUTSIDE-use-run-without-the-two-tools-says-nothing`).

**A run of the change.** On the seat's branch, one commit over the default branch's head: `crates/portable-gateway/src/tools.rs`, 14 lines added and 5 removed. An offer of `2024-11-05`, `2025-03-26` or `2025-06-18` is answered with the offer; every other offer is answered `2025-11-25` as today. The same daemon, the patched `eidnara-host` as the launch:

```
sdk 1.0.4:  connected; tools memory_find,memory_read; Find gave 3 blocks, 2 results
sdk 1.12.0: connected; …      {"event":"initialize","offered":"2025-03-26","served":"2025-03-26"}
sdk 1.17.5: connected; …      {"event":"initialize","offered":"2025-06-18","served":"2025-06-18"}
sdk 1.32.3: connected; …      {"event":"initialize","offered":"2025-11-25","served":"2025-11-25"}
probe offering 2026-07-28:     {"event":"initialize","offered":"2026-07-28","served":"2025-11-25"}
```

3 of 3 earlier releases connect, list and find, against 0 of 3; the newest is served as before. The repository's test of the mode's arms, `tools::each_message_gets_the_reply_of_its_arm` (`cargo test --release --locked -p daemon --test portable_gateway each_message_gets_the_reply_of_its_arm`), passes on the patched tree: 1 passed, 112 s. The prototype adds no test of its own and does not touch D100 or the README; `structuredContent`, which the revisions before `2025-06-18` do not define, is still sent under them, and the library's clients of 1.0.4 and 1.12.0 took the result with it.

**Where it stands.** `crates/portable-gateway/src/tools.rs`: `const REVISION`, the arm `"initialize"` of the serving loop, `fn initialized`.

**What I would change.** Nothing until a harness is named that pins such a library, if the lead holds D100's condition to a harness seen: then this finding is the record that the library's own client refuses and that the cure is 14 lines. Or take the change now, since it costs no line of the protocol's and removes a refusal whose only sign is a line no harness shows. In either case one README sentence: "The server answers `2025-11-25` whatever revision a client offers; a client that accepts no other revision than its own ends the connection."

**Limits.** No harness was found that is refused today, so the count of persons this meets is unknown. The library's releases stand for harnesses that embed them; I did not find and run such a harness. Each run once. Records: branch `eid-outside/eid-1/outside-h425-usability` (a cell's screen under `outside/h425/out/`), `sdk-clients-with-prototype.txt`, `probe-2024-11-05.txt`, `probe-2025-03-26.txt`, `probe-2025-06-18.txt`, `hs-*.txt`, `prototype-revision-test.log`; rig `outside/h425/rig/sdk-client.mjs`, `probe.ts`, `launch-tee.sh`; the prototype is the branch's commit "Prototype: answer an offer of an earlier revision with the offer".
