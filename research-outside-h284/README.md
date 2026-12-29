# The rig of the outside seat h284 (explore, fields)

A measurement, not a part of the product: no gate and no lane runs it, and it lands with no ticket. It stands on the
branch `eid-outside/eid-1/outside-h284-fields` beside the prototype that it measured.

The question: of a result that is no plain prose, returned by a tool that `retention.transient_tools` lists, what stands
in any file afterwards, and what of the same result where the tool is not listed.

## What is here

- `lib.ts`: the markers, the ten kinds of made-up result, and the needles (raw, base64 at three alignments, UTF-16, hex,
  the SHA-256 of each text).
- `scan.ts`, `phase.ts`: the search of every file below a run's directory (SQLite blobs are inflated too), of each
  captured model request, and the place that a path belongs to.
- `run-oc.ts`, `run-pi.ts`: one run in OpenCode and in Pi over the repository's e2e harness classes, the mock provider
  and the direct-host fixture. The probe tool is written by the run: `.opencode/tool/probe.ts`, and a Pi extension.
- `batch.sh`: the forty runs. `table2.ts`: the table of kind by place. `table.ts`: one line a run, every hit.
- `run-saved.ts`: a listed tool's result that the harness cut and saved, read from the saved file by an unlisted tool.
  `run-task.ts`: the same through OpenCode's `task` with the explore agent. `run-bang.ts`: the person's own command in Pi.
- `reports/`: what each run found, as it wrote it. `tip-s1` holds the forty reports of `origin/main` `467b11a0b`;
  `tip-s2` the table of a second run with other markers; `prototype-s1` the table on the prototype's build;
  `saved-*`, `task-*`, `bang-*` the three roads, on the tip and on the prototype.

## Running it

```sh
export PATH=/opt/node/line-24/bin:$PATH
bun install --frozen-lockfile
cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked --release
bun run --cwd packages/opencode-plugin build
bun run --cwd packages/shm-native build && bun run --cwd packages/pi-plugin build
scratch=$(mktemp -d "$TMPDIR/h284.XXXXXX")
research-outside-h284/batch.sh "$scratch" "$scratch/out" s1 10      # forty runs, about 90 s on 96 cores
(cd research-outside-h284 && bun table2.ts "$scratch/out")
(mkdir -p "$scratch/r1" && cd packages/e2e-tests && TMPDIR="$scratch/r1" bun ../../research-outside-h284/run-saved.ts oc L "$scratch/saved" s1)
```

`H284_FIXTURE=<path>` names another build of the fixture, so a tip's binary and a prototype's can be held side by
side. A run needs `opencode` 1.19.6 and Node 24 on the path, and each run's `TMPDIR` is a directory of its own, which
the run searches whole and removes.

## Limits

One run a cell; the cells say present or absent. The daemon is the repository's direct-host fixture in release profile
with its deterministic summarizer, not `eidnara-host` from a payload. Memory capture is off. Nothing here is a test of
the repository: the expected values are read by a person from the tables.

## Later additions

- `run-bang-oc.ts`: the person's own command in OpenCode (`POST /session/:id/shell`), beside `run-bang.ts` for Pi.
- `run-report.ts`: a subagent runs the listed tool and reports its output word for word; the report is the result of
  `task`. Reports: `reports/bang-oc-tip`, `reports/report-tip`.
- `run-fail.ts`: a command of the model that prints a made-up line and fails, in Pi, under the four consents that let
  the daemon write a failed-command fact. Reports: `reports/fail-tip`.
- `packages/e2e-tests/tests/transient-saved-copy-opencode.test.ts` is the one file outside this directory that the seat
  added beside the prototype: the saved copy as a test, red on the tip's fixture and green on the prototype's.
- `run-restart.ts`: the saved copy with the daemon ended and started again between the cut result and the read.
  Reports: `reports/restart-tip`, `reports/restart-prototype`.
- `H284_STRUCTURED=1` makes Pi's probe return its details as `structuredContent` too. Reports: `reports/structured-tip`.
- `reports/prototype2-s1`: the twenty listed runs and the table on the build with the second prototype.
  `reports/final-s1`: the table, and the saved copy by `read` and by `task`, on the branch's last build.
