# Outside seat h422 (use, ergonomics; statement O5.1)

The operator's count of an explicit write, read from a shell: `eidnara projects` and `eidnara projects --json`
(pull request #2593, on the default branch since 08:06 UTC on 31 December 2026, newer than every earlier seat's build),
held against each explicit write and correction that the statement O5.1 names. Build of the default branch at
`4a6ff1b9eb`, host x86_64, 31 December 2026 from 08:17 UTC. No pull request belongs to this branch, and this
directory is a seat's measurement: it belongs to no tree that a ticket lands.

## What stands here

| Path | Holds |
| --- | --- |
| `result-table.md` | every cell: who, where, what was sent or typed, the answer, the operator's number before and behind, and each sentence of the documents with the cells that hold or contradict it |
| `records/phase-*.txt`, `phase-*.jsonl` | the cells as the runs printed them, one file a phase (B to Y); a `.jsonl` is a real-Pi walk as its driver wrote it, the `.txt` beside it the same as a page |
| `records/e2e-*.txt`, `e2e-*.record` | the seat's end-to-end tests run by run, at the tip and at each prototype; a `.record` holds every line that `eidnara projects` printed in the run |
| `records/prototype-*.txt` | the walks' data roots under a command and a daemon built from each prototype, and the crate tests of the fourth |
| `rig/env.sh`, `rig/tool.ts`, `rig/mcp.ts` | the fixture daemon on a data root of the seat's own, the plugins' own `eidnara_memory` body and the words typed behind `/eidnara-memory-mark` in a process a call (after seats h354, h383 and h395), and a client of the gateway's tool mode (seat h383's) |
| `rig/pi-walk.ts`, `rig/show.ts`, `rig/table.ts` | one real Pi 1.10.0 in RPC mode on that daemon with the suite's mock provider in the model's place, `eidnara projects` and `workspace show` run behind each step; the page and the table rows of a walk |
| `steps/*.json` | the steps of each real-Pi walk |
| `requests/` | the seat's requests as filed |

The tests, in `packages/e2e-tests/tests/` (none has an entry in `mode-manifest.json`):

| Test file | Harness | Tip | With the prototypes |
| --- | --- | --- | --- |
| `operators-count-two-harnesses.test.ts` | OpenCode 1.19.6 and Pi 1.10.0, one daemon, one project | 2 pass, 1 run | 2 pass, 3 runs |
| `operators-count-findings.test.ts` | Pi 1.10.0, `eidnara-host` | 3 fail, 3 runs of 3 | 3 pass, 3 of 3 at the fourth prototype and 1 run at the head |
| `operators-count-deleted-session-opencode.test.ts` | OpenCode 1.19.6, `opencode session delete` | 2 fail (the archived note's case 1 run, the path's case 3 runs) | the archived note's case passes 3 of 3; the path's case fails 3 of 3, since no prototype keeps the path |

The prototypes, each a commit on this branch:

| Commit | Change |
| --- | --- |
| `fdd80b9f45` | the command names the data root that it asked, in the list, in the JSON and in the refusal for an absent connection file |
| `42a41d4ac8` | the advice for a gone directory says what a checkout inside another checkout needs |
| `d3e2393104`, `ab9b60d2a7` | `eidnara projects --directory <dir>` prints the line of the project that holds a directory, also where the store keeps no path for it |
| `ad1de3c47f`, `278528846d` | `host.projects` counts the memories that were retired with no successor and whose text is kept (an agent's archive leaves one), as `retired`, apart from the stored ones; the command prints `retired, text kept: N` (the first commit's word was `archived, text kept`, which the records of that hour show), and a project that has one stays in the list |
| `72339df930` | where the list is cut at 256, a project that holds a memory or a waiting message is chosen ahead of a directory with a session root alone |
| `4ff3d1b73e` | the README's paragraph on the command says what the prototypes changed |

## The findings, as filed with the lead

1. "memories stored" leaves out a memory that the agent archived, whose text stays stored: a project reads 0 over a
   stored text. (`OUTSIDE-use-archived-memory-leaves-the-stored-count`)
2. Such a project can be missing from the list altogether, while `workspace export` still writes its text.
   (`OUTSIDE-use-archived-project-missing-from-the-list`)
3. Deleting a project's session takes the project's path out of the list while its memories stay.
   (`OUTSIDE-use-session-delete-takes-the-projects-path`)
4. For a host with tool access alone the list names no project: each line is a bare digest that no command prints for
   a directory or a workspace and none takes. (`OUTSIDE-use-tool-only-host-projects-are-bare-digests`)
5. The advice for a directory that is gone does not reach the memories where the project lay inside another checkout,
   and the line then says "here". (`OUTSIDE-use-gone-directory-advice-misses-a-nested-checkout`)
6. The command names no data root: under another data home it says "start the daemon first", and its list reads alike
   for every data home. (`OUTSIDE-use-projects-names-no-data-root`)
7. The list reads alike for a project that the operator archived and for one that is open.
   (`OUTSIDE-use-list-does-not-say-archived`)
8. The 256 lines can all be directories with nothing stored, while the one project that holds a memory is among those
   "not shown". (`OUTSIDE-use-256-lines-of-empty-directories`)
9. From a shell the operator can count a project's memories and cannot read them: the one command that prints them
   needs the workspace archived first. (`OUTSIDE-use-shell-counts-and-cannot-read`)

The prototypes and their tests: `OUTSIDE-use-prototype` and `OUTSIDE-use-additions`. The table: `OUTSIDE-use-result-table-1` to `-3`.
The seat's three test files at the head `72339df930`, one run together: 6 pass, 1 fail (the project's path behind a
session's delete, which no prototype answers).

## To run

```bash
export PATH=/opt/node/line-24/bin:$PATH          # Node 24 first; Bun 1.3.14
bun install --frozen-lockfile
cargo build --release -p daemon --bin eidnara-host --locked
cargo build --release -p daemon --example direct_host_fixture --features direct-host-fixture --locked
bun run --cwd packages/shm-native build:native && bun run --cwd packages/shm-native build:js
bun run --cwd packages/opencode-plugin build && bun run --cwd packages/pi-plugin build && bun run --cwd packages/cli build
cd packages/e2e-tests && bun test tests/operators-count-two-harnesses.test.ts tests/operators-count-findings.test.ts \
  tests/operators-count-deleted-session-opencode.test.ts
```

The rig's cells: `source outside/h422/rig/env.sh` with its `S` set to a scratch directory that holds a copy of `rig/`,
`up0 <root>`, then `cell`, `cmdcell`, `seed`, `projects` and `three` as `records/phase-*.txt` show them, a real-Pi walk
with `bun rig/pi-walk.ts <connection.json> <data home> <project> <principal or -> <steps.json>`, and `down <root>`.
