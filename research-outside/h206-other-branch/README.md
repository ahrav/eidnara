# Seat h206's rig and evidence: "That rule was for the other branch"

Outside seat `outside-use-usability` h206 of campaign eid-1, 28 December 2026. These files drove and recorded the
runs behind the seat's requests `OUTSIDE-use-*`. They are a measurement's tools and its evidence: no ticket lands
them, and they change no code of the product. The product was a build of the default branch at `0cc9d3251c`, made
and packed by the README's Install steps, with Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0 and Bun 1.3.14 on
x86_64 Linux. This branch is cut from that commit for the seat's files alone.

## What stands where

- `rig/proxy.ts` (Bun): the seat's own proxy and scripted model, after seat h198's and h185's. A CONNECT proxy on
  `127.0.0.1:18206`; Bedrock's public host is answered locally over TLS with a certificate made by `openssl` at the
  first start, by the repository's `BedrockPeer` with the seat's script; every other host gets 403. The script
  answers a turn with "Understood.", answers capture by quoting the sentences of `rig/script.json`, calls
  `eidnara_search` for a typed `Search your memory for: …` and the harness's `read` for a typed
  `Open the file <path> …`, and, with `captureFails` set, answers capture with a sentence in place of JSON.
- `rig/env.sh`: one user (`env -i` with a `HOME`, data home, configuration home and temp dir of its own, the
  repository's fixture key for Bedrock, the proxy variables, a tmux server on its own socket, a git configuration
  of its own).
- `rig/drv.sh`: the driver that types into a harness's terminal, waits for the request in the proxy's log, and
  prints the `<project-memory>` block of a request (`block N`) and which of the seat's rules it holds (`held N`).
- `runs/`: what each surface said, by task (`t1` to `t8`, `t7b`) and by the further runs (`t9` an orphan branch,
  `t10` a line-end attribute, `t11` a dispute with `--path`, `t12` a capture that waited across a checkout, `t13` a checkout under an open session, `t14` the list by id, session and day and the doctor, `t15` a stash), with
  the kernel store's anchors (`anchors-*.txt`) and the blob checks (`t5-blob-checks.txt`).
- `shots/`: what each terminal showed (tmux captures), and `typed.log`, every typed line with its time.
- `proxy/connects.jsonl`: every CONNECT with its verdict. `proxy/model-requests.digest.jsonl`: every request, cut.
  `proxy/blocks-of-every-conversation-request.txt`: the `<project-memory>` block of each turn's request, whole.
  `proxy/tool-results.jsonl`: each tool result that a harness sent back.
- `logs/daemon-eidnara.log`: the daemon's own log of the run (the `first_divergence` and capture lines that the findings quote).
- `requests/`: the seat's requests to the lead as filed: the bet, ten findings, the table and the result.

## The made-up repository

`tidewater`, one copy a harness (`tidewater-pi`, `tidewater-oc`), made by the shell lines of the seat's session:
`main` (four commits from 20 October to 23 December), the tag `release-2026.11` on the commit of 26 November
(no `docs/FLAGS.md`), the branch `ledger-v2` (one commit of 20 December: `src/ledger/v2/schema.sql`, the flag
`--strict-ledger` in `scripts/test.sh`), the branch `quibble-lint` (two commits: `tools/quibble.toml`). Later in
the run: a merge of `ledger-v2` into `main` and its revert, a rebase of `quibble-lint` onto `main` with a forced
push to a bare remote, a second worktree and a clone, a branch `release-fix` from the tag with
`.eidnara/eidnara.jsonc`, an orphan branch `pages`, and a `.gitattributes` with `docs/*.md text eol=crlf`.

## Limits

One run on one host, each cell once. The model is a script: the files show what reached a request and what each
surface said, not what an agent did with it. The paths in these files are the seat's scratch paths.
