OUTSIDE explore: table, part 1 of 2: one project in two worlds, cells (a) and (b), in Pi and in OpenCode

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h215 (explore, system), 28 December 2026, 21:53 UTC onward, host x86_64 (`uname -m`). Build: the default branch's tip `d46840105`, release build, packed and installed by the README's Install steps into a directory of its own for each world (payload manifest digest `373889bd...`, `eidnara-host` SHA-256 `d641e536...`); Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14. A scripted model of my own behind my proxy (after seat h212's rig), made-up text, one made-up repository `lanternquay` with one commit (`603a5bf...`). Each cell was run once.

**What I could not lay, and what stands in its place.** This worker allows no namespace: `unshare -U true` answers "unshare failed: No space left on device", `unshare -m true` and `unshare -p --fork true` "Operation not permitted", `bwrap --unshare-user --unshare-pid ...` "Creating new namespace failed: nesting depth or /proc/sys/user/max_*_namespaces exceeded (ENOSPC)"; the session itself runs inside a `bwrap` sandbox with no capability. `newuidmap` has no set-user-id bit here, so there is no second user id either. In their place:

- **A mount namespace's effect on paths**: each world is a tmux server under a supervisor of my own, `~/research/outside/rig/twoworld.c` (seccomp user notification; 230 lines of C; no product code is changed or preloaded). A path under a prefix named with `-H` answers ENOENT to every process of the world (`open`, `openat`, `openat2`, `stat`, `statx`, `access`, `readlink`, `chdir`, `execve`, `mkdir`, `unlink`, `connect`, `bind`, `inotify_add_watch` and their `at` forms). The host world runs with `-H <scratch>/i` (the box's home and its workspace); the box with `-H` for the host's home, whole or but for the data root.
- **A process namespace's effect on liveness**: with `-P` a process outside the world answers ESRCH to `kill(2)` and `pidfd_open(2)`, and `/proc/<pid>` answers ENOENT. The box runs with `-P`; the host world without it, as a host sees a container's processes, and with it in the reverse run of part 2. The numbers stay the host's: a record's process id is never a small number that means another process outside.
- **The repository under another path**: no bind mount is to be had, so the box's `/workspace` is a hard-link copy of the host's checkout at `<scratch>/i/workspace` (`cp -al`): the same files by inode, the same first commit, another path. Two things differ from a bind mount: later edits are not shared but for a file I hard-link by hand, and the copy's `.git` is young, which brings one status line (below).
- **Another user id** (cell e): not laid at all.
- **One network**: both worlds share the loopback; a container's own network namespace is not laid.

Paths below: `<host>` is `<scratch>/o/home/mara` (the person's home on the host; the repository at `<host>/repo`, the data root at `<host>/.local/share`), `<box>` is `<scratch>/i/home/dev` (the ephemeral home inside; the repository at `<scratch>/i/workspace`). The project ids are the SHA-256 of the root's path: `f666cc95...` for `<host>/repo`, `3cdb039b...` for `<scratch>/i/workspace`, `92ac3fda...` for the third checkout of part 2.

### Cell (a): a data root of its own inside, the repository shared (22:27 to 22:28 UTC; OpenCode 23:16)

Box: `twoworld -H <scratch>/o -P`, `XDG_DATA_HOME=<box>/.local/share`.

| field | host side | box side |
|---|---|---|
| does a daemon start | its own, up since the first host session (pid 15019) | yes, a second one, in the box, on the box's root (pid 15549; with OpenCode pid 184719) |
| which daemon a session reaches | the host's | the box's |
| lock and liveness across the boundary | `Daemon status: running (healthy)` | `Daemon status: running (healthy)`; the box asked for no path and no process of the host (its supervisor log holds one line, the end) |
| one project or two | `f666cc95...` in the host's store | `3cdb039b...` in the box's store: two projects in two stores |
| which rules reach a session | its own: `mem_f9badfc6...: User stated: Write every lanternquay commit message in the imperative mood.` | Pi, first request: no block. Later sessions, Pi and OpenCode alike: the one rule stated inside (`Run the linter named quibble before each lanternquay push.`; OpenCode's sidebar `Memories 1`, `Count of .../i/workspace`). None of the host's. |
| what is stored twice | no text. The product's own files stand once a root: 1.1 GB in the host's (`lifecycle` 669 MB, `harness-closures` 349 MB for Pi and OpenCode, `host-bootstrap` 74 MB) | 887 MB in the box's (`lifecycle` 669 MB, `harness-closures` 143 MB for Pi, `host-bootstrap` 74 MB) |
| status and doctor | `eidnara doctor --harness pi`: `Project: <host>/repo. Memory is kept under this path; another worktree or clone has its own.`, `Summary: PASS 10 / WARN 0 / FAIL 0` | `/eidnara-status`: `Memory of <scratch>/i/workspace`, and `This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list ...` (the rig's young `.git` brings this line; a bind mount of an older checkout would not). Doctor: `Project: <scratch>/i/workspace. Memory is kept under this path; another worktree or clone has its own.`, `PASS 10 / WARN 0 / FAIL 0` |

Reading: as README's container paragraph says ("In a container the daemon and its store are inside it"). Each side is whole and says so; the rule typed outside is in no request inside, and the surfaces say that memory goes by path. No finding.

### Cell (b): the host's data root mounted in at its own path, one daemon outside, none inside (22:29 to 22:37 UTC; OpenCode 22:53 to 22:56)

Box: `twoworld -H <host>/repo -H <host>/eidnara-install -H <host>/.config -H <host>/.pi -H <host>/.cache -H <host>/.gitconfig -H <host>/.local/state -H <host>/.npm -H <scratch>/tmp-host -P`, `XDG_DATA_HOME=<host>/.local/share`.

| field | host side | box side |
|---|---|---|
| does a daemon start | the one daemon (pid 15019), started by the host's first session | none; `eidnara daemon start` inside answers `Daemon start: running (already_running)`, exit 0 |
| which daemon a session reaches | its own | the host's: the publication's socket path resolves, since both name the root by one path. Pi and OpenCode sessions inside are served by it. |
| lock and liveness across the boundary | `running (healthy)` | `running (healthy)`, every check `pass (healthy)`. The box cannot see pid 15019 and never asks for it: no `kill` and no `/proc/<pid>` in its supervisor log for `status`, `doctor`, `start` or a session. The lifetime lock and the socket decide. |
| one project or two | `f666cc95...` | `3cdb039b...`, in the same store: one repository (first commit `603a5bf...` on both sides), two projects by two paths |
| which rules reach a session | its own four, then five (Pi and OpenCode share them: OpenCode's `Memories 4`, `Count of .../o/home/mara/repo`). None of the box's. | Pi, first request: no block. Then its own alone (request 42 of OpenCode inside: `mem_e40acf84...: ... quibble ...` and `mem_28e864c1...: ... marrow ...`; sidebar `Memories 2`, `Count of .../i/workspace`). None of the host's. |
| what is stored twice | `Use the logger named marrow for every lanternquay warning.` stands under `f666cc95...` (typed in the host's OpenCode) and under `3cdb039b...` (typed in the box's Pi): one sentence, one repository, one store, two memories | the same. The product's own files stand once (one root). OpenCode's own directory `opencode` under the shared root is one for both, so the box's OpenCode asked once for `<host>/repo` (ENOENT): that is OpenCode's list of projects, not Eidnara's. |
| status and doctor | `Project: <host>/repo. Memory is kept under this path; another worktree or clone has its own.`, `PASS 10 / WARN 0 / FAIL 0` | `Memory of <scratch>/i/workspace`; `Project: <scratch>/i/workspace. Memory is kept under this path; another worktree or clone has its own.`, `PASS 10 / WARN 0 / FAIL 0` |
| what the daemon reads of the project | the project's files | nothing: 107 calls for `<scratch>/i/workspace`, its `.eidnara/eidnara.jsonc` and `.json`, `.git` and `docs` in the first two turns, each ENOENT (`~/research/outside/runs/tw-host-before-prototype.log`); the daemon's log says `source capture memory decisions: decisions_head_unavailable (1)` and no word of the directory |

With a switch in the project's own file (one file, hard-linked into both trees):

| the project's file | host session | box session |
|---|---|---|
| `{ "memory": { "auto_capture": false } }` | nothing read for memory; status `Automatic capture is off: it takes nothing from what you say in this session now.` | nothing read for memory (the plugin reads the file itself); the status prints no line on capture at all |
| `{ "memory": { "enabled": false } }` | no block, nothing read; `Memory is off (memory.enabled = false in the project's file ...` | the same, with the box's path |
| `{ "enabled": false }` | no block, nothing read; `memories 0`, `Automatic capture is off` | **block of 6 lines with a memory, the typed line read for memory, `memories 2`, `Capture is on`**; doctor on both sides: `The daemon turns this project's memory off where the value is not true.` |

The last row is my finding `OUTSIDE-explore-project-switch-lost-behind-a-joined-daemon.md`, and the worst cell of the table: a no that is not followed, with a doctor that says it is. Through the gateway's tool mode, which has no plugin, the middle row fails as well (23:38 UTC, the tip's gateway and daemon): with `{ "memory": { "enabled": false } }` a launch on the host mapped to `<host>/repo` finds `"results":[]`, and a launch in the box mapped to `<scratch>/i/workspace` finds three memories; both launches say `"outcome":"bound"`, `"mapped":true`.

Reading of cell (b): one daemon serves both worlds and nothing breaks. The project is two projects, and every surface says that memory goes by path; none says that this repository has memory under another path in this same store, which the plugin could know (it computes `git:603a5bf...` for both). What the daemon "reads in its own container", as README words it, is nothing at all for the session of the other world.

### Cell (b), second form: the host's data root under another path inside (22:44 to 22:46 UTC; Pi)

Laid for the inside alone, by renaming the root under the running daemon (see the finding for the limit).

| field | box side |
|---|---|
| does a daemon start | no: the lifetime lock is held by the host's daemon (pid 19024). `eidnara daemon start`: `Daemon start: running (authentication_failed)`, exit 1 |
| which daemon a session reaches | none. Nine `connect` calls to `<host>/.local/share/eidnara/run/setup.sock`, the publication's path, each ENOENT; the socket stood in the box's own root all the while |
| lock and liveness | `eidnara daemon status`: `Daemon status: running (no report)`, `Check lifecycle.publication: pass (healthy)`, `Check readiness.transport: warn (host_status_unobserved) remediation=inspect_daemon_process`, exit 0. `eidnara daemon stop`: `running (authentication_failed)`, exit 1 |
| which rules reach a session | none: no block (request 37) |
| status and doctor | Pi at its start: `Warning: Eidnara is off in this process: its daemon did not start (authentication_failed). Suggested fix: inspect daemon process.` Footer: `eidnara: 3K (2%) · off Memory capture: unconfirmed`. Doctor: `WARN The daemon runs but gave no report.`, `PASS 9 / WARN 1 / FAIL 0` |

This is my finding `OUTSIDE-explore-data-root-at-another-path-reads-authentication-failed.md`. OpenCode was not run in this form.

Part 2 holds cells (c), (d), (e), the cell where both worlds name the project by one path, the prototype's rows, what I looked for and did not find, and the limits.
