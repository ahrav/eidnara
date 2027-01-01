# Outside seat h484 (explore, fields), campaign eid-1: the prototype, the rig and the records

This directory stands on the seat's own branch, `eid-outside/eid-1/outside-h484-fields`, and is no part of any tree
that lands. It holds what the seat's requests (`OUTSIDE-explore-*.md`, copied under `requests/`) cite. The branch
opens no pull request. Seven commits below this directory's own change the product, as a prototype for the lead, in
`crates/portable-gateway/src` (`tools.rs`, `write.rs`, `lib.rs`) and `crates/daemon/src` (`kernel_routes/commit.rs`,
`memory_capture.rs`), with one test file of the seat's own, `crates/daemon/tests/portable_gateway/stated.rs`.

The bet (taken 23:39 UTC on 31 December 2026, for the source's statement O5.2): whose word a request of the gateway's
tool mode is, read as an operating system reads a trusted path. The tool mode answers one request class of its
protocol, the model's (`tools/call`). The protocol has a class that a model cannot send, `prompts/get`, which a client
sends on a person's act. The prototype serves it: a person hands in a statement and sets a mark from a harness with
tool access alone, and the store keeps the statement as the person's own.

Host x86_64 (`uname -m`), default branch at `103c6626f2e0e63975a1869dab754cbf62fb9932`, Rust 1.98, Bun 1.3.14,
Node.js of line 24. Harnesses, each with a home of its own behind a scripted model on this host: Claude Code 2.1.358,
Gemini CLI 0.74.1, Codex CLI 0.180.0 (from the registry), OpenCode 1.19.6 (this host's install) without Eidnara's
plugin.

## The prototype's commits

| commit | what it adds |
| --- | --- |
| `ff38475468` | the tool mode lists `prompts` and the prompt `remember`; a hand-in is one `put` under the kind `user` and the lineage `user_prompt` |
| `39966e15a8` | the daemon stores such a hand-in as capture stores an approved statement; the seat's test |
| `605aed2d3d` | a statement of one word is refused |
| `0ff280c698` | the prompt `mark_stale`: the person's own mark, with no change of the daemon |
| `66eb2876ad` | the statement is kept for the launch's principal, by `record_stated_sentence` |
| `a61ef03f87` | the message is made from the record; a client's placeholder is refused by name |
| `ab88775bdc` | the same words behind a mark or an erase are a new statement |

## The builds

Debug builds of `eidnara-host` (`cargo build --locked -p daemon --bin eidnara-host`), each started over a
development payload as `crates/daemon/tests/portable_build.rs` starts one (`start --payload-dir`, with
`EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1`, which a debug build alone reads). No payload was built by the README's Install
block and no input was fetched. No model was named. By the second line of `--version`:

| name in the rig | commit | sha256 |
| --- | --- | --- |
| `eidnara-host-tip` | `103c6626f2` | `bd9d4df2847fd7614e4396591c4eacdb14fa7e5786a1dda39fe07d377f2ea48f` |
| `eidnara-host-p1` | `ff38475468` | `81e54d72a2435b1acedd7086268725901a2e8c7f01a752daaa80d731897c261c` |
| `eidnara-host-p2` | `39966e15a8` | `1309129d4ba661ff4c33a6eef159417558d8682f782fdc917ce2e6b8b2544756` |
| `eidnara-host-p3` | `605aed2d3d` | `ec9125c41ff5b993e5fd8f7c357241cbbb0bbe5ce4fd335622bc3168d3b8b435` |
| `eidnara-host-p4` | `0ff280c698` | `51b8fb576c50fa56245e7adcf14a19fc2d55f77c0e2ca73f1b6d64384c2d2e16` |
| `eidnara-host-p5` | `a61ef03f87` | `8f3d5a7a8daffc05f8d463911b997bb09f3d01ecaa7fb99cb579386fd50d1e67` |
| `eidnara-host-p7` | `ab88775bdc` | `8f7f8ea96e1bd8e7626cb8d4e85d9dbb8287e56385dd3414e601c87ec490d8e5` |

Data roots: `d1` (the tip's daemon), `d2` (the second to fourth commits' daemons), `d3` (the fifth commit's and later,
empty at its start), `d4` (the second root of the transfer).

## What is here

- `rig/peer.ts`: the seat's client. It writes one line, reads one line and keeps both in a transcript, for the tool
  mode and for a gateway without `--tools`.
- `rig/tip.ts`, `proto.ts`, `squat.ts`, `mustnots.ts`, `secret.ts`, `mark.ts`, `extra.ts`, `erase.ts`, `restart.ts`,
  `restate.ts`, `cap.ts`, `move.ts`: the cells. Each takes a build, a data root, a transcript and a made-up marker word.
- `rig/host.sh`: one command of a build under the seat's own data root and home.
- `rig/wired-host.sh`: the tool mode behind a recorder of its lines, which the harnesses were registered with.
- `rig/cc-env.sh`, `cc-register.sh`, `cc-run.sh`, `agent-shell.sh`: Claude Code, after seat h352's rig.
  `rig/oc-run.sh`, `opencode.json`, `opencode.unguarded.json`: OpenCode as a plain host, after seat h352's.
  `rig/gm-env.sh`, `gm-run.sh`, `gemini-settings.json`, `cx-run.sh`, `codex-config.toml`: Gemini CLI and Codex, after
  seat h425's rig.
- `rig/model.ts`: seat h352's scripted Anthropic model (`outside/h352/rig/peer.ts` on its branch) with this seat's ids
  and one change: a typed line that OpenCode hands on in quotes is read without them. Gemini CLI and Codex ran
  behind seat h425's scripted model as it stands on its branch (`outside/h425/rig/peer.ts`), which is not copied here.
- `rig/variants.sh`, `final-checks.sh`, `wider-checks.sh`, `every-check.sh`: the seat's test at three trees and the
  repository's checks at the head. `rig/digest.ts`: what the scripted models were sent, cut down.
- `out/<cell>.txt`: a cell's transcript, every line sent (`>`) and answered (`<`); `out/<cell>.txt.<name>.err`: the
  log of each server of the cell; `out/<cell>.table.json`: what the cell printed.
- `out/*-admission-rows.txt`, `out/d2-admission-row-counts.txt`: rows of the kernel store's `admission_decisions`,
  read with `sqlite3 -readonly`.
- `out/next-session-block.txt`, `out/later-session-pass.json`: the block of the next session of the harness `pi` on
  the fixture daemon, and the first pass of a session behind the mark (at the fourth commit).
- `out/cc/`, `out/oc/`, `out/gm/`, `out/cx/`: what each headless run printed. `wire/`, `wire-oc/`, `wire-gm/`,
  `wire-cx/`: every line each harness sent the server (`in.jsonl`), every answer (`out.jsonl`) and the server's log,
  with a line `# cell <name>` ahead of each run. `out/wire-methods-by-cell.txt`: the methods of each cell.
- `out/peer-digest.jsonl`: for each request a harness sent its model, the cell, the tools' names, the script's reply
  and the end of the last user text. The request logs themselves hold each harness's own prompt whole and are not
  here.
- `out/tests-*.log`, `out/variants*.log`, `out/final-checks*.log`, `out/wider-checks*.log`, `out/clippy*.log`: the
  checks, at the fourth, sixth and seventh commit.
- `requests/`: the seat's requests to the lead as filed, with the lead's answers as they had arrived.

## What it is not

No benchmark and no test of the repository. The paths in the rig are those of the seat's scratch directory and have
to be changed to run it elsewhere. The rig starts daemons under data roots of its own and uses no login, no provider
and no key: the keys in the rig are made-up words of no account, and the values of a secret's shape in the
transcripts are made up. The models are scripts, so the records show what a harness sends a server and a model and
what a person reads, and nothing of what a real model does. Every run of a harness was headless. Times are not
given: the builds are debug builds.

## Two values left out of this copy

Two cells hand in a made-up value of a secret's shape, to see what the store keeps of it: an access key id's shape in
`secret.ts` and a token's shape in `mustnots.ts`. Neither belongs to an account. So that no file of this branch holds a
text of such a shape, the transcripts and tables of those cells (`out/p3-secret.*`, `out/p4-secret.*`,
`out/p5-secret.*`, `out/p3-mustnots.*`, `out/p4-mustnots.*`, `out/p5-mustnots.*`) hold a bracketed note in the place
of each value's characters, and `rig/secret.ts` writes its value in two parts. Every other byte of those files is
as the run wrote it. The seat's research directory on its host holds them whole.
