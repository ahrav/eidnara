OUTSIDE use: a carried user file whose `host.connection_file` names a file that is not on this machine: the doctor passes with no warning and `daemon status` reports another daemon as healthy, beside a status that says "still starting" (D115's known limit)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h212 (use, ergonomics), 28 December 2026, build of the default branch at `7622ca9cf` made and installed by the README's Install steps, Pi 1.10.0, Node.js 24.24.0, x86_64, a scripted model behind the seat's proxy. One run, each surface once, Pi alone.

**The setting.** A person who changes machines carries the user file (`~/.config/eidnara/eidnara.jsonc`); the README's steps for another machine say that the configuration is "not in that copy", so it is carried by hand. On the old machine the file named a daemon of the person's own: `"host": { "connection_file": "/.../m1/home/mara/.local/share/eidnara/run/connection.json" }`. On the new machine that path is under a home that does not exist, so the file is not there and no process stands behind it. The new machine's own managed daemon, started by earlier sessions, was running.

**What each surface said** (`shots/nC-open.txt`, `nC-q.txt`, `nC-status.txt`, `runs/180`, `runs/181`).

1. Pi at its start, once: "Warning: Eidnara is off in this process: the file that host.connection_file names is not there, so messages go out without Eidnara. Start its daemon, wait half a minute, and send the next one. Or take that setting out and open the harness again. The file: /.../m1/home/mara/.local/share/eidnara/run/connection.json". This one is right: it names the setting, the file and both cures.
2. Behind the first typed message: "Warning: This request went out without the project's memory: Eidnara's daemon is not up yet." The request held no block.
3. `/eidnara-status`, which is where a person looks once the start has scrolled away: "## Eidnara Status: Unavailable" and "Eidnara's daemon is not up yet: it is still starting. Memory is off in this session until then." Pi's footer: "eidnara: 3K (2%) · off Memory capture: daemon still starting". Nothing is starting and nothing will: with this setting no session starts a daemon (README line 384), and the file's daemon is on another machine. "Until then" has no end.
4. `eidnara doctor --harness pi` in the project: "Summary: PASS 7 / WARN 0 / FAIL 0", with three INFO lines: "Your host.connection_file names a daemon. No session brings that one the files of this Pi or its Node.js, so doctor did not look at them", "Daemon storage is not checked for an explicit connection (host.connection_file).", and the last plugin log line, which holds the cause in the raw: `fact capture {"event":"pending","class":"ConnectionFileError","code":"not_found"}`. The doctor does not say that the file it names is not there.
5. `eidnara daemon status`: "Daemon status: running (healthy)", "Readiness transport: ready (healthy)", "Readiness storage: ready (healthy)": the managed daemon of this data home, which no session of this user file uses. The README says that `eidnara daemon stop` "does not go by that file"; it does not say that the status reports another daemon than the one the sessions wait for.

**Counts.** Surfaces that name the cause: 1 of 5 (the start warning), and the raw log line that the doctor quotes. Surfaces that say or imply that waiting will help: 2 (the status, the footer). Surfaces that report health: 2 (the doctor with 0 warnings, the daemon status).

**What the records say.** `docs/DECISIONS.md` D115 lists this among its known limits: "\"still starting\" is also said where nothing starts a daemon, as for one that `host.connection_file` names and that was stopped". So the status's and the footer's words are a recorded limit, and this finding asks no decision back. What D115 does not speak of are the two commands a person runs next, and the case of a move, where the file was never on this machine and no daemon of that name can be started here.

**Where it stands.** The status sentence: `packages/opencode-plugin/src/hooks/context/not-up.ts` line 37. The footer's word: `captureFailure` in `packages/pi-plugin/src/index.ts` near line 1890. The doctor's two lines: `packages/cli/src/commands/doctor-pi.ts` line 395 and `packages/cli/src/commands/daemon.ts` line 309.

**What I would change.** (a) In the doctor, check that the file `host.connection_file` names exists and warn where it does not; today a setup in which every session runs without Eidnara passes with no warning, and the cause stands only in the raw log line the doctor quotes. (b) In `eidnara daemon status`, where the user file names a connection file, say in one line that the sessions of this file go by that daemon and not by the one reported. (c) Within D115's limit, and only if it is cheap: where the call failed because the named file is missing, let the status repeat the start warning's first sentence in place of "it is still starting".

**Limits.** One setting on one host: the file absent. A file that an earlier daemon left behind (the README: "where an earlier one still stands, as behind a daemon that was killed, no notice names the file") was not run. OpenCode was not opened.
