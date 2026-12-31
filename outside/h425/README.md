# Outside seat h425 (use, usability), campaign eid-1: the rig and the records of "the tool mode in harnesses the README does not name"

This directory stands on the seat's own branch and is no part of any tree that lands. It holds what the seat's
requests (`OUTSIDE-use-*.md`, copied under `requests/`) cite, so that a reader can check a cell or run it again.
The branch opens no pull request. Two commits of it change the product, as prototypes for the lead:
"Prototype: answer an offer of an earlier revision with the offer" and "Prototype: the labels' lines first and
no structuredContent in the tool mode's results" (both in `crates/portable-gateway/src/tools.rs`; 18 of the 29 tests
of the mode fail on the second as they stand).

The bet (the seat's own, for the source's statement O5.2, "a harness with tool access alone still gets retrieval
and explicit memory"): the README's section "The gateway's tool mode", with nothing else in hand, walked in
harnesses that the README does not name. Walked on 31 December 2026 from 09:04 UTC on a build of `origin/main` at
`0826bd0a30d993465cb880482994c2e49a7394cc`, installed by the README's Install block (`rig/build.sh`), with Node.js
24.24.0 and Bun 1.3.14 on an x86_64 host, behind a scripted model. The harnesses, each from the registry on that
day, each with a home of its own: Claude Code 2.1.358 (the README's, as the control), Codex CLI 0.180.0 (and
0.47.0, 0.121.0 for three cells), Gemini CLI 0.74.1 (and 0.10.0, 0.20.0 for the handshake), OpenCode 1.19.6
without Eidnara's plugin, Qwen Code 0.35.1, GitHub Copilot CLI 1.0.129 (registration alone).

## What is here

- `rig/peer.ts`: the scripted model. One process answers as OpenAI's Responses API (Codex, OpenCode), Google's
  Gemini API (Gemini CLI), Anthropic's Messages API (Claude Code) and OpenAI's chat completions (Qwen Code), and
  writes every request to a file. It calls `memory_find` for the word behind `ASK:` in the prompt and `memory_read`
  for the first pointer. Markers in the prompt: `BADLIMIT` (a `limit` of 99), `WAITPREV` (Gemini's own argument on
  the Read), `STORE` (look for a tool that writes; with `STORE: <text>` and Eidnara's plugin, call `eidnara_memory`),
  `WRITE:` (call the stand-in `memory_write` of `shim.ts`).
- `rig/person-env.sh`: one home and one data root a person; `rig/ask.sh`: one headless turn in one harness.
- `rig/probe.ts`, `rig/call.ts`: a client of the seat's own for the tool mode's lines; `rig/sdk-client.mjs`: the
  protocol's own client library, by release.
- `rig/launch-cwd.sh`: the README's launch with the directory it is started in as the project's directory
  (a prototype for a harness whose registration is one for the home); `launch-proto.sh`: the same with the gateway
  of the branch's prototype build; `launch-tee.sh`, `launch-slow.sh`,
  `refuse-in-handshake.sh`: the same launch with its input kept, with a delay, and a refusal inside the handshake.
- `rig/strip-structured.ts`, `rig/shim.ts`: changes at the tool mode's lines, outside the product (`strip`,
  `label-first`, `instructions`, `instructions-long`, `write-tool`, `write-tool-hinted`).
- `rig/digest.ts`, `rig/read-check.ts`: what a request log shows of Eidnara.
- `rig/tty.ts`: seat h410's, for `eidnara setup` at a terminal (`steps-oc-setup.json`).
- `out/<cell>.txt`: a cell's screen; `digest/<cell>.digest.json`: for each request of that cell, the count of
  tools, Eidnara's tools as the model saw them, what the script decided, and each tool result as the model was
  handed it. The request logs themselves hold each harness's own prompt and are not here.
- `out/*-table.txt`: the tables that the requests cite, as the runs printed them.
- `requests/`: the seat's requests to the lead as filed, with the lead's answers where they arrived.

## What it is not

No benchmark and no test of the repository. The paths in the rig are those of the seat's scratch directory and
have to be changed to run it elsewhere. The rig starts a daemon under a data root of its own and uses no login,
no provider and no key: the keys in the rig are made-up words of no account. The model is a script, so the
records show what a harness hands a model and tells a person, and not what a real model does. Every run was
headless; no interactive screen of a harness was seen.
