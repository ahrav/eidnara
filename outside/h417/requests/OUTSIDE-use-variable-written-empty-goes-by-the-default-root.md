OUTSIDE use: the variable written with a value that names no root (empty, as an unset shell variable leaves it; a relative path) is refused by the launcher, the gateway and the `workspace` commands, and served by the default root with no word by `eidnara daemon start|stop` and by a Pi session

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h417 (use, usability; O2.7), host x86_64, the default branch at `0674f79024`, installed by the README's Install block, Pi 1.12.0 behind a scripted model, one login (a scratch `HOME`), each launch with exactly the variables on its line.

**What the documents tell the operator of two organizations.** README: "The data root is the `XDG_DATA_HOME` of each launch: one that leaves it out is served by the default root with no refusal, so write the variable into every launch line". The slip that this sentence does not name is the commonest one of a shell: the variable is on the line and its value is empty, as in `XDG_DATA_HOME=$GLOBEX_DATA eidnara daemon start` typed in a shell where `GLOBEX_DATA` was never set. The contract's Deployment section says of such a value: "A value that is set and is no absolute path, the empty value among them, names no data root: the host command's `start`, `stop`, `restart` and `status` answer the state `unavailable`, the reason `no_data_dir` and the remediation `set_data_directory` and name the value on standard error, and a gateway binds no request".

**What I did, and saw word for word** (`runs/empty-value.txt`, `runs/gw-empty.txt`, `runs/pi-w5.log`; `$S` is the seat's scratch directory, `$S/home` the login's home):

```
$ XDG_DATA_HOME= eidnara-host status
eidnara-host: XDG_DATA_HOME="" is not an absolute path; a harness given this value goes by $HOME/.local/share
{"schema":"eidnara.daemon/v1","command":"status","ok":false,"state":"unavailable","reason":"no_data_dir","remediation":"set_data_directory",…
$ XDG_DATA_HOME= eidnara daemon start
Daemon start: running (started)
Check artifact.current_generation: pass (healthy)
$ XDG_DATA_HOME= eidnara daemon status | head -2
Daemon status: running (healthy)
Data root: $S/home/.local/share
$ XDG_DATA_HOME= eidnara daemon stop
Daemon stop: stopped (stopped)
```

The same four with `XDG_DATA_HOME=globex-data` (a relative path): the same answers, and no directory `globex-data` was made anywhere. The gateway under the empty value answers its Bind `daemon_unreachable` and says on standard error `eidnara-host gateway: no data directory (XDG_DATA_HOME="" is not an absolute path; a harness given this value goes by $HOME/.local/share), so Bind answers daemon_unreachable`; `eidnara-host workspace show` answers `eidnara-host workspace: no data directory; nothing was written`.

In Pi (`bun rig/pi-walk5.ts w5`), one session for each value, each with one typed rule:

```
# 1. XDG_DATA_HOME="" pi   (empty)
  captured: true
  told by the product: ["[setStatus] eidnara: 0 (0%)","[setStatus] eidnara: 0 (0%) · off","[notify] This request went out without the project's memory: Eidnara's daemon is not up yet.","[setStatus] eidnara: 20 (0%) · off"]
  $ eidnara-host workspace show --directory <folder>   (no variable: the default root): {"memories":1,…} | eidnara-host workspace: read; nothing was written; data root: $S/h-w5/.local/share
# 2. XDG_DATA_HOME="globex-data" pi   (relative)
  captured: true
  told by the product: ["[setStatus] eidnara: 0 (0%)","[setStatus] eidnara: 0 (0%) · on","[setStatus] eidnara: 20 (0%) · on"]
  $ eidnara-host workspace show --directory <folder>   (no variable: the default root): {"memories":2,…} | … data root: $S/h-w5/.local/share
```

**The count.** Seven kinds of launch, two values each:

| launch | empty or relative value | names the value or the root |
|---|---|---|
| `eidnara-host status` (the launcher) | refused: `unavailable`, `no_data_dir` | yes, the value, on standard error |
| `eidnara-host gateway`, a Bind | refused: `daemon_unreachable` | yes, one plain line |
| `eidnara-host workspace show` | refused: "no data directory; nothing was written" | no, neither the value nor the variable's name |
| `eidnara daemon status` | served by the default root | yes: `Data root: $HOME/.local/share` |
| `eidnara daemon start` | starts a daemon under the default root | no |
| `eidnara daemon stop` | stops the daemon of the default root | no |
| a Pi session | served by the default root; 2 of 2 typed rules stored there | no: 0 of the 7 things the product told in the two sessions |

Three refuse, four go by the default root, and of those four one says where it went. The launcher's own line knows the split ("a harness given this value goes by $HOME/.local/share") and says it at the launches that refuse, where it is not needed, and not at the launches that go on.

**Why it matters for O2.7.** The default root is where the login's first organization lives when it was installed as the README's Install has it, with no variable. The second organization's launch line then holds the variable, as the README's sentence asks, and a slip in its value puts the second organization's rules into the first's memory (and gives its sessions the first's rules), stops the first's daemon, or starts one there. The README's sentence "one that leaves it out is served by the default root with no refusal" reads as if a line that holds the variable were safe.

**Where it stands.** The harness's and the CLI's resolution of the data home (`resolveLifecycleDataRoot` in `packages/opencode-plugin/src/shared/host-lifecycle/paths.ts`, used by `eidnara daemon`, and `packages/opencode-plugin/src/shared/data-path.ts`, which the Pi plugin imports) falls back to `$HOME/.local/share` for a value that is no absolute path; the launcher (`crates/daemon/src/bin/eidnara-host.rs`) refuses it and words the split. The split is on purpose: the head of `paths.ts` reads "That root differs from `eidnara-host` on purpose: an `XDG_DATA_HOME` that is set and not absolute is ignored here, and the host refuses it." So the finding asks for the word, not for another resolution. The contract's sentence above is about the launcher and the gateway; the README's section "Taking Eidnara out" says of the harness "the data home, which is `~/.local/share` where `XDG_DATA_HOME` is not set, is empty or is no absolute path".

**What I would change.** Have `eidnara daemon start|stop|restart` and the plugins say once, where the variable is set and names no root, what the launcher already says: the value, and that the launch goes by `$HOME/.local/share`. In Pi a notice once in a session; in the CLI one line on standard error. Add to the README's sentence: "one that leaves it out, or writes it empty or as a relative path". `eidnara-host workspace` could name the value in its refusal as the gateway does.

**Limits.** One host, one build, one run a cell. OpenCode not run. The launches were made with `env -i`, so nothing but the line's own variables reached them.
