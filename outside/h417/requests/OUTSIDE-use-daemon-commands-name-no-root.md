OUTSIDE use: of the daemon's five commands only `status` says which data root it acted on; a `stop`, `start` or `restart` that left the variable out reads byte for byte like the one that was meant

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h417 (use, usability; O2.7), host x86_64, the default branch at `0674f79024`, built and installed by the README's Install block (the five tarballs, `npm install` in a directory of their own), one login (a scratch `HOME`), each launch with exactly the variables written on its line (`env -i`).

**What the documents tell the operator of two organizations.** README, the paragraphs behind the isolation target: "The data root is the `XDG_DATA_HOME` of each launch: one that leaves it out is served by the default root with no refusal, so write the variable into every launch line, and read `data_root` in the log line of the first bound Bind, or in the tool mode's launch line." and "What keeps two organizations apart is a data root each". So the one thing that tells acme's daemon from globex's, where both chose the same names, is the variable on the launch line, and the one check is to read the root back.

**What I did.** Two organizations under two roots, `$S/a` and `$S/b`, and the default root `$S/home/.local/share` (the root of every launch that names none), a daemon under each, started with `eidnara daemon start`. Then the operator's stop of globex's daemon, once as meant and once with the variable left out:

```
$ XDG_DATA_HOME=$S/b eidnara daemon stop     # globex, as meant
Daemon stop: stopped (stopped)
Check lifecycle.fences: pass (healthy)
Check lifecycle.publication: skip (healthy)
Versions: release=0.1.0 context=0.1.0 local_embeddings=0.1.0 model_execution=0.1.0
$ eidnara daemon stop                       # the variable left out
Daemon stop: stopped (stopped)
Check lifecycle.fences: pass (healthy)
Check lifecycle.publication: skip (healthy)
Versions: release=0.1.0 context=0.1.0 local_embeddings=0.1.0 model_execution=0.1.0
$ cmp runs/f1-stop-b.txt runs/f1-stop-none.txt
equal, 197 bytes each
```

The second stopped the daemon of the default root, the one that every session of the login's ordinary install uses, and said the same 197 bytes as the first. `eidnara daemon start` with the variable left out and with `$S/b`: 358 bytes each, equal (`cmp`), and each started a daemon under another root.

**The count.** Lines of the output that hold the root's path, under `XDG_DATA_HOME=$S/b`:

| command | plain | `--json` |
|---|---|---|
| `eidnara daemon status` | 1 (`Data root: $S/b`, since #2487) | 0 |
| `eidnara daemon doctor` | 0 | 0 |
| `eidnara daemon start` | 0 | 0 |
| `eidnara daemon stop` | 0 | 0 |
| `eidnara daemon restart` | 0 | 0 |
| `eidnara-host status` (the launcher itself) | 1 (`"data_root":"$S/b"`) | the same line |
| `eidnara-host stop` | 0 | the same line |

So of the five commands of `eidnara daemon`, the four that are not `status` name no root in either form, three of them change which daemon runs, and the JSON form of `status`, the one a script reads, has no member for it either, while the launcher's own `status` has `data_root`. Beside them on the same build: every `eidnara-host workspace` command names the root on standard error behind its act (`…; data root: $S/b`), the tool mode's launch line holds `data_root` also where it is refused, and a bound Bind's log line holds it.

**Why it matters for O2.7.** The README's own check ("read `data_root`") has no place to be made at the three commands with which an operator starts, stops and restarts an organization's daemon. With identical names in the two organizations nothing else on the screen differs. The cost of the slip: the other organization's daemon stops (its open sessions go on without memory until one of them starts it again), or a daemon is started under the default root, where the next launch that leaves the variable out is then served "with no refusal".

**Where it stands.** `packages/cli/src/commands/daemon.ts`, in the command's run: `const root = parsed.action === "status" ? resolveLifecycleDataRoot(dependencies.env) : undefined;` and `renderDaemonHuman(redacted, obstacle, dataRoot)` prints `Data root:` only where that is defined. The JSON result (`DaemonResultV1`) of the CLI carries no root; the launcher's (`eidnara-host status`) does.

**What I would change.** Resolve and print the root for every action of `eidnara daemon` (the line `Data root: <path>` behind the first line, as `status` has it), and give the CLI's `--json` result the member `data_root` that the launcher's `status` already writes. For `stop` and `restart` the line is worth most ahead of the act, since behind it the daemon is already gone. Then add `eidnara daemon status` to the README's sentence as the third place where the root is read.

**The records.** `runs/f1.txt`, `runs/f1-stop-b.txt`, `runs/f1-stop-none.txt`, `runs/f1-start-b.txt`, `runs/f1-start-none.txt` under `outside/h417/` on the branch `eid-outside/eid-1/outside-h417-usability` and under `~/research/outside/h417/` on this host.

**Limits.** One host, one build, each command run once or twice. I did not run the commands under a second login, which this host does not give me (`sudo` answers "The \"no new privileges\" flag is set").
