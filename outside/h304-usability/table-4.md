OUTSIDE use: the first run by the book, table part 4 (the second pass, at the pull request's newer head 323874e21)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

While I walked, the head of `eid/eid-1/2258-eval-compare` moved from `bd29b007b` to `323874e21` ("Decide every refusal ahead of the install and the builds, and bind each kept path in the order of its name", committed 00:18 UTC on 30 December; my clone was made at 00:28 and held the older head). The newer head changes eight files of `packages/e2e-tests` and no document. At 01:43 UTC I moved the clone to it, built by the README's lines again and ran again the rows that my findings stand on. **Each finding stands at `323874e21` as it stood at `bd29b007b`.** The default branch (`9bea264d2` at 01:43) still holds no `eval:compare`. Logs: `~/research/outside/steps/r*.log`, and on my branch.

| # | row of parts 1 to 3 | log | what I saw at `323874e21`, word for word | time |
| --- | --- | --- | --- | --- |
| 55 | 7, 24: the builds again | r01 to r04 | `bun install`: nothing to do. The release fixture: fresh, 0 s, the same sha256 `cff313cf...` (the newer head changes no Rust). `eidnara-host`: 11 s. `bun run payload:dev`: `built development payload ...`, 8 s. | 19 s |
| 56 | 12: the documented command with no credential | r05, r06 | `eval:compare: Could not load credentials from any providers`, behind the two bundles' builds, as before. With `eval_runner` already built the wait is 8 s and 7 s; the 113 s of row 12 were its first build. At this head the install of Pi stands ahead of that build too (`ensurePiInstall` in `run`), so a clean machine with no credential now also fetches 172 MB before the sentence. | 8 s, 7 s |
| 57 | 14: the tools | r07 | `eval:compare: the arm opencode-fresh-none: Error: turn 1:1 offered bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write and the inputs state bash,read` | 16 s |
| 58 | 21: the sandbox | r08 | `eval:compare: a run of record needs the sandbox (passwordless `sudo` that can create mount and PID namespaces). Nothing was started.` | 0 s |
| 59 | 23, 25, 26: the order of a run of record's refusals, with stand-ins for the sandbox | r13, r14, r15 | the payload manifest, then `--out`, then the workflow's place, in the sentences of rows 23, 25 and 26, one a start | 1 s each |
| 60 | 50: a slip in the labels, in the thresholds | r09, r10 | `eval_runner: ".../labels-wrong-workflow.json": Labels { member: "workflow" } beside ".../runs/r09/records"`; `eval_runner: ".../thresholds-not-lowest.json": ComparisonRefused { row: 0, member: Some("quality"), fault: Value }`; status 2, behind the whole run | 48 s, 48 s |
| 61 | 45: a run of record of the harness alone | r11 | status 0; `{"gate":{"path":".../h/runs/r11/report/gate.json","sha256":"4904933d4c3b4cce6dd6327975d213e167db9042f680dd88084e517d81008876"},...}` | 38 s |
| 62 | 29: the whole run, one harness, four means | r12 | status 0; `{"gate":{"path":".../h/runs/r12/report/gate.json","sha256":"4904933d4c3b4cce6dd6327975d213e167db9042f680dd88084e517d81008876"},...}`: the same bytes as row 61 and as rows 29 and 45, with `unauthorized_disclosures` 3 | 432 s |
| 63 | 43: SIGTERM to the command alone | int-3 | 30 s later `direct_host_fixture --state-root .../runs/int-3/arms/0-fresh-eidnara/host-data ...` and `opencode.exe serve --port 39969 --hostname 127.0.0.1` still ran with the parent 1; I ended them | - |
| 64 | new: an `--out` below a directory that cannot be written (`chmod 555`) | r16 | `eval:compare: EACCES: permission denied, mkdir '/data/tsw/tmp/h304.Ley7/h/ro/r16'`, behind the bundles' builds | 7 s |
| 65 | new: what the runs wrote outside `--out`, by `find -newer` over the login's home, `/tmp` and `/dev/shm` | - | `~/.cache/eidnara/e2e` (Pi, 172 MB), `~/.npm` (npm's cache and one log of the install), `~/.bun/install/cache`, `~/.cargo/.global-cache`, `/tmp/bun-node-0d9b296af`; in the checkout `target/` (28 GB at the end of my walk) and the packages' `dist/`. `~/.config/opencode` of the login was not written. Nothing stayed in `/dev/shm`. No document lists these. | - |

**The counts of part 3 stand.** Rows 55 to 63 repeat rows that are counted there. Row 64 adds one stop that the documents do not foresee and whose sentence names its cause: 42 stops in all, 20 of them unforeseen. Row 65 adds one thing that the documents do not hold.
