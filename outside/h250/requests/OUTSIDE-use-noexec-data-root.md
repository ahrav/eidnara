OUTSIDE use: a data root that refuses to execute files reads as "internal_error, report bug" on every surface

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h250 (use, ergonomics), condition 3 of the work laptop: the home directory lies on a file system that refuses to execute files, and a second place allows it. Build: `origin/main` at `532923fca776c43ba5387160766a2edce79a460a`, built and installed by the README's Install block, Pi 1.12.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14, host x86_64.

**What I saw.** The daemon is started from a copy of its binary under the data root (`$XDG_DATA_HOME/eidnara/lifecycle/generations/<digest>/payload/bin/eidnara-host`), and the data root is `~/.local/share` unless the person moves it. The clone, the install directory, the toolchains and the harnesses stood in the place that allows execution; nothing but the default data root stood in the home. When the exec of that copy is refused with EACCES, which is what the kernel answers for a file on a `noexec` mount, no surface names the cause or the cure:

| surface | its words, whole |
|---|---|
| `eidnara daemon start` (exit 1) | `Daemon start: stopped (internal_error)` / `Remediation: report_bug` / `Check artifact.current_generation: pass (healthy)` / `Check lifecycle.fences: pass (healthy)` / `Check lifecycle.publication: skip (healthy)` |
| `eidnara daemon start --json` | `"ok":false,"state":"stopped","reason":"internal_error","remediation":"report_bug"` |
| `eidnara daemon doctor` | `Daemon doctor: stopped (not_running)` / `Remediation: run_daemon_start` |
| `eidnara doctor --harness pi` | `Summary: PASS 8 / WARN 0 / FAIL 0`, with `INFO Daemon stopped (not_running). A harness starts it when a session needs it. Where one said that it did not start, its notice names the reason.` |
| Pi, at the first typed message | `Eidnara is off in this process: its daemon did not start (internal_error). Suggested fix: report bug. Run `eidnara doctor --harness pi` for details.` and the status line `Memory capture: unconfirmed` |
| Pi, `/eidnara-status` | `Session status is unavailable: managed daemon demand failed: internal_error` |
| OpenCode, the agent's search | `Error: Memory hit an internal error; see the plugin log.` / `The summaries of this session could not be searched.` |
| OpenCode, toast | `Eidnara memory capture: Capture incomplete. Some facts are not confirmed saved. See Eidnara logs.` |
| plugin log (both) | `[managed-start] a start of the daemon failed: internal_error` / `Eidnara is off in this process: its daemon did not start (internal_error). Suggested fix: report bug. Run `eidnara doctor --harness opencode` for details.` |
| daemon log `$XDG_DATA_HOME/.eidnara-coordination/eidnara.log` | empty |

So the notice sends the person to the doctor, the doctor passes 8 of 8 and sends them back to the notice, `daemon doctor` says to run `daemon start`, and `daemon start` says to report a bug. Count: 10 surfaces, 0 that name the permission, the file or the data root; 4 starts refused in the run, 4 times `internal_error`. The rule typed in Pi was not stored (`Memories` line absent, no capture call reached the model).

**The cure, which no word leads to.** With `XDG_DATA_HOME` set to a directory (mode 0700) in the place that allows execution, the same walk worked as written: the rule was stored in the first Pi session (`Memories: 1`), stood in the `<project-memory>` block of the second Pi session and of the OpenCode session (session records `c3c-pi1`, `c3c-pi2`, `c3c-oc1`). The README names `XDG_DATA_HOME` for containers and for moving the store, and nowhere says that the data root must allow execution. Moving it also moves OpenCode's own sessions and sign-in, as the README's paragraph "Another `XDG_DATA_HOME` on the same machine" says.

**How the condition was made, and its limit.** This seat may make no mount and no namespace on its host (`unshare: unshare failed: No space left on device`), so no real `noexec` file system stood under the home. Two means in its place: (1) a preloaded shim of the seat's own that refuses `exec*` and `posix_spawn*` of files below the home with EACCES, which reached the harness processes: under it the OpenCode plugin's exec of the data-root copy (`/proc/self/fd/3`) was refused twice, and gave the OpenCode rows above; (2) because the launcher is started with an environment of two variables and so without the shim, `strace -f -e trace=execve -e inject=execve:error=EACCES -p <launcher>` attached to each launcher (`eidnara-host start --payload-dir ...`), which made the one exec below it fail: `execve("/proc/self/fd/3", ["eidnara-host", "serve"], ...) = -1 EACCES (Permission denied) (INJECTED)`, 4 of 4 launchers. The launcher itself came from the install directory and ran. With the shim alone, before I saw that it does not reach the launcher, the daemon started and the two Pi sessions of the walk worked; the Pi and command rows above are therefore from the runs with strace's injection, and the OpenCode rows from the run with the shim. The cure was walked twice: in the first try (`c3b-*`) my injector was still attached and refused the first start, so I threw that try out and walked again on a fresh data root once it had ended (`c3c-*`). What this leaves unestablished: a real `noexec` mount also refuses to map `payload/native/shm_native.node` and ONNX Runtime from the data root; with the daemon never started those were not reached, so further stops behind the first are not ruled out. On the cured walk the running daemon mapped 0 executable files from below the home (`/proc/<pid>/maps`).

**The commands.** In the person's shell of condition 3 (`HOME` of its own, install directory and `PATH` in the second place), with `XDG_DATA_HOME` below the home:

```
rig/inject-noexec.sh 40 probe/c3inj "$C/x/inst" &      # attaches strace with the injection to each launcher
eidnara daemon start; eidnara daemon start --json; eidnara daemon doctor; eidnara doctor --harness pi
bun rig/session.ts pi c3-noexec-pi "$C/home/proj/shop" "$C/peer" 'We deploy from the release branch.' '/eidnara-status'
```

Records under `~/research/outside/evidence/c3/` on the seat's host: `c3-start-injected.out`, `c3inj.*.strace`, `c3-start.strace` (the launch without injection: node execs `/proc/self/fd/3 start --payload-dir <install dir>` with 2 variables, that process execs `/proc/self/fd/3` as `eidnara-host serve`), `c3-noexec-pi.txt`, `c3-oc1.txt`; the rig under `~/research/outside/rig/` (`h250shim.c`, `inject-noexec.sh`, `session.ts`).

**Where in the code it stands.** `crates/daemon/src/bin/eidnara-host.rs`, `cmd_start`: the failure of `spawn::spawn_detached(...)` (line 2148) is answered `resolved_but_failed("stopped", "internal_error")` with the comment "The result reason vocabulary is closed, so the cause goes to stderr"; `remediation_for` (line 196) maps `internal_error` to `report_bug`. The same table already holds `"no_data_dir" | "unsupported_filesystem" => Some("set_data_directory")`. The launcher's stderr line with the cause did not reach the person: `eidnara daemon start` printed the six lines above and nothing else, and the daemon log stayed empty.

**What I would change.** (1) Answer an exec of the generation's binary that fails with EACCES or EPERM with the reason the vocabulary already has for a data root that cannot serve, `unsupported_filesystem` with `set_data_directory`, or a reason of its own, in place of `internal_error`. (2) Have the notice of Pi and OpenCode, `eidnara daemon start` and `eidnara doctor` say for that reason what a person can act on: that the file system of the data root (its path) does not allow programs to run, and that `XDG_DATA_HOME` moves it. (3) Have `eidnara doctor --harness <h>` report the last refused start: today it passes while every start fails. (4) One sentence in the README's platform paragraph: the data root needs a local file system that allows execution, since the daemon runs from a copy below it; company machines and hardened images often mount `/home` with `noexec`.
