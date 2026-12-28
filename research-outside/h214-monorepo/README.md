# Seat h214's rig and evidence: "My repository is a monorepo. Which rules does the agent get in which package?"

Outside seat `outside-use-usability` h214 of campaign eid-1, 28 December 2026, 21:48 to about 23:45 UTC. These files
drove and recorded the runs behind the seat's requests `OUTSIDE-use-*`. They are a measurement's tools and its
evidence: no ticket lands them, and they change no code of the product. The product was a build of the default branch
at `d46840105`, made and packed by the README's Install steps (`rig/build-tip.sh`), with Pi 1.10.0, OpenCode 1.19.6,
Node.js 24.24.0 and Bun 1.3.14 on x86_64 Linux. This branch is cut from where the seat's checkout stood (`ec3143933`)
for the seat's files alone.

## What stands where

- `rig/proxy.ts` (Bun): the proxy and scripted model. It is seat h212's file as it stands on
  `origin/eid-outside/eid-1/outside-h212-ergonomics` (which follows h208's, h206's, h198's and h185's), run with this
  seat's port, directories and script: a CONNECT proxy on `127.0.0.1:18214`; Bedrock's public host is answered locally
  by the repository's `BedrockPeer`; every other host gets 403. The script answers a turn with "Understood.", answers
  capture by quoting the sentences of `rig/script.json`, and calls a tool for three typed forms:
  `Search your memory for: WORD` (`eidnara_search`, where the line is not a session's first message),
  `Open the file PATH ...` (`read`), and the two `tools` rows of `rig/script.json` (`eidnara_memory` with `create`).
- `rig/env.sh`, `rig/drv.sh`: one person (`env -i` with a `HOME`, data home, configuration home, Pi directory and temp
  dir of its own, the repository's fixture key for Bedrock, the proxy variables, a tmux server on its own socket, a git
  configuration of its own) and the driver that types into a harness's terminal (`say`, `cmd`, `ocmd`), runs a shell
  line of the person (`shl`), and reads the proxy's log (`pm N` the `<project-memory>` block of request N, `held N` the
  ids of the seat's sentences in it, by `rig/rules.tsv`).
- `rig/mkrepo.sh`: the made-up repository. `rig/lay-pi.sh`, `lay-oc.sh`, `chk-pi.sh`, `chk-oc.sh` (task 1),
  `t3.sh`, `t3b.sh` (task 3), `t4.sh`, `t4b.sh`, `t4c.sh` (task 4 by `principal` and by a data home of its own; the last third of `t4.sh` did not parse and
  did not run, `t4b.sh` is that third), `t6.sh`, `t6b.sh` (task 6), `t7oc.sh` (task 7 in OpenCode), `t8.sh` (task 8 and
  the root's switch), `t10.sh` with `budget-sentences.tsv` (160 statements against one block). The cells of tasks 2, 5,
  7 in Pi and 9 were typed through the driver by hand; `shots/typed.log` has every line.
- `shots/typed.log`: every line typed into a harness or a shell, with its second, and each change the rig made between
  cells (lines that begin `rig:`). `shots/*.txt`: what each terminal showed (tmux captures).
- `runs/`: what each shell command printed, the `held` tables by place (`t1-pi-held-by-place.txt`,
  `t1-oc-held-by-place.txt`, `t3-memory-off-in-reports.txt`, `t3-more-cells.txt`, `t4-principal-as-package.txt`,
  `t6-moved-and-renamed.txt`, `t7-*.txt`, `t8-root-off-and-nested.txt`, `t5-delete-memory-of-one-package.txt`), the
  blocks the findings cite, and the tool results of the searches (`t9-*.txt`).
- `proxy/connects.jsonl`: every CONNECT with its verdict. `proxy/model-requests.digest.jsonl`: every model request,
  cut (sequence number, time, kind, user agent, the last user text cut at 300 bytes, the ids of the seat's sentences
  in its `<project-memory>` block, the answer cut at 200 bytes). `proxy/tool-results.jsonl`: each tool result that a
  harness sent back.
- `requests/`: the seat's requests to the lead as filed: the bet and the lead's answer, the findings, the table in two
  parts, the result.

## The made-up repository

`~/work/orchard`, one commit of "Nora Feld", then a second for the move: a root with `AGENTS.md`, `ARCHITECTURE.md`,
`package.json` and `.eidnara/eidnara.jsonc`; under `packages/`: `web-ui` (TypeScript; `AGENTS.md`, `ARCHITECTURE.md`,
`src/components/`), `api-client`, `cli` (TypeScript); `ingest` (Python; `AGENTS.md`), `reports` (Python;
`.eidnara/eidnara.jsonc`, `templates/monthly/`); `billing`, `scheduler` (Rust); `vendor-kit` (Rust; a repository of
its own, ignored by the outer one). The two Python packages hold their packaging files and no Python source. Task 6
moved `packages/billing` to `services/billing` and renamed `packages/scheduler` to `packages/cron`; task 7 copied
`packages/web-ui` to `~/work/web-ui` as a repository of its own. The sentences are in `rig/rules.tsv`: `p..` typed in
Pi, `o..` typed in OpenCode, `pc4` and `oc4` the two corrections, `b-<package>-NN` the 160 of `t10`.

## Limits

One run on one host, each cell once. The model is a script: the files show what reached a request, what was stored
and what each surface said, not what an agent did with it. The install is the standard one, so every search ran by
the plugin's scan and not by ranked search. Pi and OpenCode in their terminals alone. Times are the driver's. The
paths in these files are the seat's scratch paths. No clock was changed, no disk filled, and no process signalled
that the seat did not start.
