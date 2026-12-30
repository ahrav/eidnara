OUTSIDE use: behind a missing host.connection_file one notice says it once, and the status, the footer and the doctor say "still starting" or pass

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h300 (use, usability), bet "do what it says". Build: `origin/main` at `a611e993f0d3`, installed by the README's Install block on this x86_64 host, Pi 1.10.0, a scripted Bedrock peer. One run in RPC mode; the user's file names `"host": { "connection_file": "<data root>/nowhere/connection.json" }`, a file that is not there (as behind a stop of that daemon).

**The sentence**, once at the first typed message: "Eidnara is off in this process: the file that host.connection_file names is not there, so messages go out without Eidnara. Start its daemon, wait half a minute, and send the next one. Or take that setting out and open the harness again. The file: …/nowhere/connection.json"

**First way, with the one start command the product has.**

```
$ eidnara daemon start
Daemon start: running (already_running)
(35 s)
> From now on always run clippy.
 Noted.
> /eidnara-status
## Eidnara Status: Unavailable
Eidnara's daemon is not up yet: it is still starting. Memory is off in this session until then.
```

The footer of that Pi reads "Memory capture: daemon still starting" five times over the session; `/eidnara-memory-mark list` says "Memory is unavailable because the daemon is not running. (unavailable:daemon_absent)"; `eidnara daemon status` says "running (healthy)" (the managed daemon, which this session does not use); `eidnara doctor --harness pi` ends "Summary: PASS 7 / WARN 0 / FAIL 0" with "INFO Your host.connection_file names a daemon. …" and no word that the file is absent. Nothing starts a daemon for that file, so "still starting" stays for as long as the person waits. A person who started that daemon by a way of their own can follow the notice; `eidnara` names none, and its `daemon start` answers of another daemon.

**Second way cures.** With the key taken out and Pi opened again the list answers. The two rules typed meanwhile are in no memory, as the notice said they would not be.

**Where.** `packages/opencode-plugin/src/shared/host-lifecycle/start-notice.ts` near line 188 (the notice); the not-up status text (`NOT_UP_STATUS`) in `packages/pi-plugin/src/commands/eidnara-status.ts`; the footer's "daemon still starting"; `packages/cli/src/commands/doctor-pi.ts` (the INFO line).

**What I would change.** The sentences that would have been true. Status and footer in this state: "Eidnara is off in this session: the file that host.connection_file names is not there (<path>). Nothing starts that daemon from here." Doctor: "WARN host.connection_file names <path>, which is not there: sessions run without Eidnara until that daemon is started where it was started, or the key is taken out." Notice: "Start its daemon where you started it before (`eidnara daemon start` starts another one, which this setting does not use), …".

A limit: seat h150 walked broken daemon states by the product's words; whether this state was among its ten I could not read.

Records: `~/research/outside/out/c8-01-connfile.txt`, `c8-02-connfile-follow.txt`, `c8-03-connfile-out.txt`.
