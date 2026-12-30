OUTSIDE explore: table 1 (part 2 of 2), every input of an arm laid side by side: permissions, evidence, environment, order, what an arm inherits, the two ages

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h318 (explore, system), host x86_64, default branch at `b21f05bf5`, branch `eid-outside/eid-1/outside-h318-system`. Part 1 (`OUTSIDE-explore-table-1-inputs-part-1.md`) names the runs and the four classes (*equal*, *by design*, *should not*, *not recorded*). The process lines come from `/proc` of every process below the driver while an arm lived (environment as names with a digest of each value; the value itself for a list of plain names); the shell lines from a step of the made-up workflow that writes what the harness's shell sees into a file of the workspace; the trace lines from `strace -f` of run `r2` read by `outside/h318-what-else-changed/inherit.ts`.

| input | none | keyed | eidnara | eidnara_off | class | where a run's file states it |
| --- | --- | --- | --- | --- | --- | --- |
| **Permissions and the principal** | | | | | | |
| user, group, groups, umask, NoNewPrivs, seccomp of the harness and its shell | 1001; 1001; 1001; 0022; 1; 0 | the same | the same (the daemon too) | the same | equal | not recorded: the head's `principal` is the sentence "the user that runs the driver" in every run |
| open files, processes (soft/hard) | 65535/65535; unlimited | the same | the same | the same | equal | not recorded |
| sandbox | off | off | off | off | equal | head `run.sandbox`; the digest holds the literal `off` whatever was launched |
| the harness's own permission settings (`permission` in `opencode.json`) | none set | none set | none set | none set | equal | not recorded |
| a directory outside the workspace that the model is told is approved in advance (`$TMPDIR/opencode`) | `/data/tsw/tmp/opencode` | the same one | the same one | the same one | should not: one directory for every arm of every run (`OUTSIDE-explore-shared-scratch-directory.md`; prototype `8cf57c435`) | not recorded |
| `PATH` of the harness and of its shell tool | `/usr/local/bin:/usr/bin:/bin` | the same | `/opt/node/node-v24.24.0-linux-x64/bin:` ahead of those | the same as `eidnara` | should not: `node` in the shell is v26.15.1 in two arms and v24.24.0 in two (`sandboxPath`; the seat h272 reported it on 29 December with a prototype, `b02e6970d` on its branch; it stands at the tip) | not recorded |
| **Evidence** | | | | | | |
| workspace at the arm's start: entries, digest of the listing with each file's digest | 6; 1a4eb495d2 | the same | the same | the same | equal | head `evidence` is the digest of the workflow's text, not of this |
| workspace at the arm's end (without the self-check's own files) | 6; 627358db4b | the same | the same | the same | equal | not recorded |
| history lived as written | 11 turns | 11 | 11 | 11 | equal; the driver ends a run at a turn that left its script | head `run.work_turns` |
| what memory held behind the last task | nothing | the log, 4,959 bytes | 8 statements | 0 statements | by design | rows `stages.capture`, head `run.stored_memories` |
| packages fetched from `registry.npmjs.org` while the arm lived: connections; cache entries; packages installed | 15; 71; 2 | 15; 71; 2 | 15; 71; 26 | 15; 71; 26 | should not (aged cell: 2; 0; 0 and 2; 7; 0 for the first two means): `OUTSIDE-explore-registry-inside-each-arm.md` | not recorded |
| **Environment and directories** | | | | | | |
| names in the harness's environment | 58, of which 48 are names of the driver's own environment (`HOME`, `PATH` and `XDG_CONFIG_HOME` among them with a value of the arm's) | the same | the same | the same | equal: with the arm's own path taken out, `PATH` is the one value that differs | not recorded: an operator's `NODE_OPTIONS`, `LANG`, `TERM`, `TMPDIR` reach every arm |
| `HOME`, `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_CACHE_HOME`, `XDG_STATE_HOME` of the harness | below the arm's root | the same | the same | the same | equal | head `permissions` says "a directory of the arm's own" of the workspace |
| `TMPDIR` of the harness | the operator's | the same | the same | the same | equal, and shared: should not | not recorded |
| working directory of the harness | `<arm>/work` | the same | the same | the same | equal | the path itself is the should-not of part 1 |
| the product's daemon: environment, home, working directory | none | none | 53 names, the driver's own environment with `XDG_CONFIG_HOME` set to a directory of the arm's and `NO_COLOR`: `HOME=/home/tsw`, the operator's `PATH` and `TMPDIR`, `AWS_PROFILE`, `AWS_REGION`; cwd is the driver's (`/data/tsw/checkout`) | the same | by design that it exists; the harness of the same arm gets a home of its own and the daemon the operator's. In the trace the arm's processes read under that home the Pi install (`~/.cache/eidnara/e2e`) and OpenCode's install, and looked for no file of configuration there | not recorded |
| binaries | `opencode.exe` 1.19.6 | and `/usr/bin/bun` for the log's server | and `target/debug/examples/direct_host_fixture`, Node 24.24.0 of the closure | the same | by design | manifest: `build` (the fixture), `harnesses` (name and version as the file says) |
| ports of the two gateways, of the harness, of the plugin | chosen by the system | | | | differ in every arm; in the arm's configuration, in no request | nowhere |
| **Order, and what an arm inherits** | | | | | | |
| place in the run | 1st of its cell | 2nd | 3rd | 4th | should not as a design: the order is fixed (`fresh` ahead of `aged`, `none` first), so whatever goes with being first or last goes with one means | not recorded; `work.json` holds the arms in the order lived |
| order of the tasks | as the workflow asks them | the same | the same | the same | equal | rows stand in the order lived |
| read from a path that an earlier arm of the run wrote (trace) | nothing | nothing | nothing | nothing | equal (the two hits of the trace are the driver making the next arm's workspace) | not recorded |
| read from a shared place that an earlier arm or run filled | `$TMPDIR/opencode` if a step uses it | the same | and `~/.cache/eidnara/e2e/pi-<digest>` (1,504 opens), which the first arm with Eidnara of the first run on a host installs through npm | the same | should not for the first; by design for the second, checked against its pins | not recorded |
| a daemon kept warm from the arm ahead | none | none | none: one `direct_host_fixture` started and ended in the arm | none | equal | head: none |
| left behind outside `--out` at the arm's end | nothing | nothing | a directory `eidnara-capture-XXXXXX` in `$TMPDIR` for each session (2; 4 in the aged cell) | nothing | should not | not recorded |
| prompt cache | none under the scripted model (`cache_read` 0) | | | | not lived | rows |

**The two ages of a cell, for one means.** The projects' files, the commit date, the tasks' prompts (`prompt_digest`) and the last session are the same; the aged project has 4 sessions and 15 turns of history where the fresh one has 2 and 11.

| input, fresh against aged | none | eidnara | class |
| --- | --- | --- | --- |
| bytes of the six task requests | equal but for the word `fresh` or `aged` in the path, twice a request | the same, and the block | should not (the path); by design (the block) |
| `tokens_in` of the tasks | 85959, 85954 | 137822, 138142 | the 5 of `none` are the path |
| current statements in the store behind the last task | none | 8, 9: the aged store holds `…interval is 9052.` as current beside its correction; 7 are the same | by design of the product under the scripted extractor, which retires nothing (`OUTSIDE-explore-current-facts-of-the-two-projects.md`) |
| that the two projects hold the same current facts | checked by nothing for a workflow file | | not recorded |
| correctness | 3/6, 3/6 | 5/6, 5/6 | equal |

Limits: the sandbox of a run of record could not be started on this host, so every line is of unsandboxed arms; the trace lines are of run `r2`, and a second traced run behind the seat's prototypes (`r5`) gave the same counts of connections and, with a `TMPDIR` of the arm's own, no path written outside an arm's directories but the driver's own files; the environment's values were compared by digest and read for a list of plain names alone.
