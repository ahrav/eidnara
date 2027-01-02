# Outside seat h718 (attack, faults): one `write` under a failing daemon, and a lookup that fails

Seat h718 of the campaign eid-1, 2 January 2027, for the source's statement O5.1 (explicit memory writes and
corrections work across harnesses, and a retried write takes effect once). Host x86_64, a debug build of the default
branch's tip `41390cbc6598192a1b0969810e7de421b24ae880`. Nothing here is a ticket's change and nothing here lands: the
branch holds the seat's harness, its outputs, three failing tests and one prototype.

The default branch moved to `5d200d9327d443557848305525249d40274681d1` during the bet (seven merges; the four code
places of the finding are unchanged by them). `evidence/tip2-*.txt` are the finding's runs, the three tests and a sample
of the kill arm (477 trials, each holds) on a build of that tip, and `evidence/tip2-opencode-session.txt` the OpenCode
session there.

## What the bet asked and what it found

The contract's `write` of `memory` (version 2, `eidnara-host gateway`) and the tool mode's `memory_write`, held to
`docs/portable-contract.md`, "A write sent again", and to the README's "A lost daemon", while the daemon fails at each
storage call between the taking-in of one write and its answer.

- 5,610 trials in six arms (the daemon ended by SIGKILL at the N-th call; one call answered `EIO` or `ENOSPC`; the
  tool mode under the same kill; the sending gateway ended while the daemon is held; the product's `stop`, `restart`
  and a SIGTERM inside the write; the next start itself cut at the N-th call). The fault was met in 3,987, and every
  trial holds: one record, the resend `written` with the first key and revision at its first send.
  `evidence/condensed.txt` has one line a sweep, `evidence/table.txt` the classes of rows of each sweep.
- An operator's `workspace import` of one exported file (15 records, 20 revisions) with the daemon ended at the N-th
  call, or one call answered `EIO`, and the same command run again behind a new start: 2,083 trials, the kill inside
  the import in 863, and each ends with `done`, 12 memories shown and 20 rows of which 12 are live
  (`evidence/import.txt`, `evidence/import-counts.txt`). The daemon's clock moved 7 times between a write and its
  resend (`evidence/clock.txt`), and the daemon ended between two calls of one tool server (`evidence/between.txt`):
  they hold as well.
- One finding came of the same method at another place: a lookup of the checkout's `.git` that fails (EIO, ENOMEM)
  for the length of a Bind is read as "no entry", so a mapped Bind takes the directory itself, or a checkout above
  it, as another project. A `write` is then `written` though the checkout's own file turns memory off, a write sent
  again is stored a second time, and the inner of two nested checkouts reads the outer one's memory.
  `evidence/gitlook*.txt`, `evidence/pathdiff-*.txt` and `evidence/plugin-root.txt` are the runs;
  `evidence/gitlook5-no-tracer.txt` is the same with no tracer, `.git` being a link into a closed directory.

## The three commits on the product's code

- `crates/portable-gateway/src/identity.rs`, test
  `a_git_lookup_that_fails_for_another_cause_than_absence_refuses_the_bind`: no tracer, `.git` is a link into a
  directory that the user may not search. It fails at the tip (`left: Some(".../repo/pkg/app")  right: None`).
- The prototype behind it: `holds_git` takes absence alone (`NotFound`, `NotADirectory`) as no entry and refuses the
  Bind with `directory_unresolved` for any other failure. `evidence/proto-gitlook*.txt` are the same runs on the
  prototype's build.
- `crates/daemon/src/config.rs`, test
  `a_git_lookup_that_fails_for_another_cause_than_absence_leaves_memory_off_below_the_checkout`: the daemon's side,
  which fails at the tip and has no prototype here. Not done either: the plugins' `nearestGitAncestor`, and the
  contract's sentence on a lookup that fails.

## Files

| file | what it does |
| --- | --- |
| `lib.ts` | one gateway process driven by lines; the daemon's process id; a command run to its end |
| `sweep.ts` | arms 1 and 2: `bun sweep.ts <room> <out.jsonl> <put\|correct\|retire> <kill\|eio\|enospc\|none>[:<call>] <fromN> <toN> <workers>` |
| `arms.ts` | arms 3, 4 and 5: `bun arms.ts <room> <out.jsonl> <tools\|gateway\|stop> <form> <call> <fromN> <toN> <workers>` (`H718_STOP=stop\|restart\|term`) |
| `startkill.ts` | arm 6: `bun startkill.ts <room> <out.jsonl> <call> <fromN> <toN> <workers>` |
| `run-errors.sh`, `run-arms.sh`, `run-stops.sh`, `run-starts.sh` | the sweeps as they were run |
| `summary*.sh`, `condense.ts` | the classes of rows of one sweep; one line a sweep with the rows that do not hold |
| `probe.ts`, `late.ts`, `late2.ts` | one write behind one failed sync, sent again or not, and the daemon's end behind it |
| `gitlook.ts`, `gitlook2.ts`, `gitlook3.ts`, `gitlook4.ts`, `gitlook5.ts` | the failed lookup: a write sent again; the checkout's switch, plain gateway and tool mode; a checkout inside a checkout; the same with no tracer |
| `imp-setup.ts`, `imp-sweep.ts`, `imp-sweep-err.ts`, `summary-import.sh` | the import arm: the source workspace and its file; the sweep with a kill; the sweep with `H718_IMP_FAULT=error=EIO` |
| `clock.ts`, `clock/cc-shim` | the clock arm; the program is the tip's build linked with `clockshim.c` of seat h696 (`outside/h696-faults/` on its branch) ahead of libc |
| `between.ts`, `big.ts` | the daemon ended between two calls of one tool server; one `put` of 120,000 bytes, traced |
| `pathdiff.ts` | every path looked up during one mapped Bind and write, each made to fail by itself |
| `plugin-root.ts` | the plugins' own resolver of a project's root, called as a function |

`<room>` is a directory of the seat's own under `$TMPDIR` that holds `payload/` (a development payload: `bin/tool`,
`notices.txt`) and `config/`; each worker makes its data root below it. `H718_HOST` names the program, else
`target/debug/eidnara-host` of the checkout at `/data/tsw/checkout`. The scripts need `strace` and leave to trace a
process of the same user (`kernel.yama.ptrace_scope` 0), `sqlite3`, `jq` and Bun 1.3.14.

## Limits

- A debug build started with the tree's own test variables (`EIDNARA_HOST_TEST_ALLOW_SELF_EXEC`), not the README's
  installed payload. One host, XFS on a local device.
- A process that ends keeps what it wrote in the page cache, so no arm models a power cut or a device that loses a
  synced page.
- The tracer counts calls for each thread and each kind of call, so a sweep names a kind; the union of the sweeps
  covers each call of one write's path on the seven store files, and no call outside those files.
- Under the kills and the errors, the memory tool of Pi and of OpenCode and a typed rule were not run. For the failed
  lookup a Pi session and an OpenCode session were run (the last two entries of this page).
- The errors of the `.git` lookup came from a tracer on one path or from a closed directory, not from a failing
  device or mount.

## Added behind the first page

- `gitlook6.ts`, `gitlook7.ts`: the operator's `workspace show`, `erase-record`, `delete-memory`, `archive` and
  `export` with `--directory` under the same failed lookup, with no tracer.
- `gitlook8.ts`: the nested checkouts on the shipped payload of `eidnara-2026.12.29`
  (`evidence/gitlook8-release-payload.txt`).
- `late-reply.ts`: a sync that holds for longer than a write's deadline, and the lines sent meanwhile.
- `pathdiff2.ts`: `pathdiff.ts` with the data root's own paths among the lookups (`H718_DATA_ROOT_TOO=1`).
- `packages/e2e-tests/tests/h718-git-lookup-pi.test.ts` (outside this directory, since it takes the package's own
  harness): a real Pi session started in a folder below a checkout whose file turns memory off, with the lookup of the
  checkout's `.git` failing. Three of its cases fail at the tip: the memory tool answers `applied`, a typed rule waits
  to be read for memory, and with memory on a create said again during one failed lookup is stored a second time. The
  fourth holds: a rule typed while the lookup fails is taken in at the next turn, under the checkout's project
  (`evidence/pi-session-all.txt`: 1 pass, 3 fail). It needs `bun run --cwd packages/pi-plugin build` and
  `bun run --cwd packages/shm-native build:native` first.
- `packages/e2e-tests/tests/h718-git-lookup-opencode.test.ts`: the same in a real OpenCode session (the road of the
  repository's own `start-directory-opencode.test.ts`): a session in a subdirectory of a checkout whose file turns
  memory off, the server started anew ahead of each session. With the lookup working the memory tool refuses; with it
  failing the tool answers `applied` and a live row stands under the subdirectory's project
  (`evidence/opencode-session.txt`: 0 pass, 1 fail).
- `gitlook9.ts`: a correction and a retire of a memory that stands, sent under a Bind made while the lookup fails (no
  tracer, memory on): the Read, the `correct` and the `retire` each answer `missing`, and the Find `complete` with no
  result; once the lookup works the memory reads as before and the same `correct` under its `write_id` is `written`
  (`evidence/tip2-gitlook9-correct-retire.txt`, on the build of `5d200d9327`).
