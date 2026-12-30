# Outside seat h311 (use, usability): "it asked for what it may not keep"

The rig and the records of one walk in the person's chair: a tool, a source or a session is marked transient, and
then the person and the agent do the ordinary things that need something kept. Each act is written down with what
the person saw and what the model was given, word for word. This directory is evidence of an outside seat and lands
nowhere.

## What was run

- The product: origin/main `2879a1446` (30 December 2026), built on this host (x86_64) as
  `cargo build --release -p daemon --features direct-host-fixture --bin eidnara-host --example direct_host_fixture --locked`,
  `bun install --frozen-lockfile`, `bun run --cwd packages/shm-native build:native`, `bun run build`.
- The daemon: the repository's direct-host fixture in release profile. Pi 1.10.0 in RPC mode and OpenCode 1.19.6 as
  `opencode serve`, through the repository's e2e classes (`HermeticHostStack`, `PiRpcClient`, `RustTestHarness`,
  `MockProvider`). The model is scripted; the fixture's summarizer repeats what it is shown. No request left the
  machine.
- Arm L lists `probe`, `bash` and `read` in `retention.transient_tools`; arm U lists none and is the control. Arm C
  (`H311_CAPTURE=1`) sends the harness's reading of typed messages to the scripted model and folds nothing.

## The rig

`rig/walk-pi.ts` and `rig/walk-oc.ts` are the walks; `rig/words.ts` holds the record's shape and the made-up words;
`rig/peek.ts` and `rig/req.ts` print pieces of a dump of requests. From `packages/e2e-tests`, with Node of line 24
first on the path:

```bash
TMPDIR=<a directory of its own> H311_WINDOW=200000 H311_DUMP=1 bun ../../outside/h311/rig/walk-pi.ts <out> pi-L L
TMPDIR=<…> H311_WINDOW=200000 H311_DUMP=1 bun ../../outside/h311/rig/walk-oc.ts <out> oc-U U
TMPDIR=<…> H311_CAPTURE=1 H311_DUMP=1 bun ../../outside/h311/rig/walk-pi.ts <out> pi-C L a01 a08 a20
TMPDIR=<…> H311_WINDOW=200000 bun ../../outside/h311/rig/walk-pi.ts <out> pi-F U f01 f02 f03 f04 f05 f06
```

Acts `a01` to `a20` are the first half (a listed tool's result); acts `f01` to `f08` are the other half (a retention
that the terms forbid) and run only where the command line names them.

The branch's second commit is a prototype in production code (`crates/daemon/src/tool_outcome.rs`, its tests and
two sentences of the documents); the requests say what it is and what it was measured against.

## The records

- `run/<walk>.json`: each act with `person` (the lines a surface showed), `model` (what the model was given) and
  `facts`. `run/<walk>.log` is the walk's console, `run/<walk>.ui.txt` every line that Pi's RPC mode showed.
- `run/first/`, `run/second/`, `run/third/`: the earlier whole runs of the four walks `pi-L`, `pi-U`, `oc-L`, `oc-U`
  (the third of Pi's two alone), and the first run of `pi-F`.
- `run/proto/`: `pi-L` and `oc-L` on the build of the branch's second commit, the prototype in which the line that
  stands for a transient result ends in `; output not kept`.
- `run/requests-and-summarizer-dumps.tar.xz`: every request of the scripted model and every request of the
  summarizer, of the runs in `run/` and `run/proto/`.
- `gateway/`: the walk of the transient source `host_records` through `eidnara-host gateway` and its tool mode
  (`walk.ts` with `lib.ts`, `gw.ts`, `ask.ts`, `acts1.ts` to `acts4.ts`), written and run twice by a helper agent
  and once more by the seat; `table.md` is the helper's table, `transcripts.tar.xz` holds every request, answer and
  log line of the quoted run and the seat's rerun, `try-memory-alone.ts` and its log the tool mode launched with
  `memory` alone.
- `requests/`: the seat's requests to the lead as they stood at its end: the bet, three parts of the table in four
  files, three findings, the three sentences for the README, the prototype's note, and the result.

| Walk | What it is |
|---|---|
| `pi-L`, `oc-L` | acts 1 to 28 of the table on a listed tool |
| `pi-U`, `oc-U` | the same acts with no tool listed |
| `pi-C`, `oc-C` | a typed rule that quotes a listed result, read for memory, and the next session's block |
| `pi-F`, `oc-F` | a tool listed and taken off again while its session is open; the project's file; Eidnara's own tools listed |
| `pi-F7`, `oc-F7` | a key in `retention` that the schema does not hold |
| `pi-F8`, `oc-F8` | `"transient_tools": ["*"]` |
