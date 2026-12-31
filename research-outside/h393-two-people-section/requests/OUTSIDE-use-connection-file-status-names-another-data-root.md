OUTSIDE use: with `host.connection_file` in the one user file of a login, the second person is served the first one's store, `eidnara daemon status` names the second person's own data root as running, and `/eidnara-status` names no store

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h393 (use, ergonomics; O2.3). Build: default branch at `74b2e19ffc`, made and packed by the README's Install block on this host (x86_64), Pi 1.10.0, a scripted model.

**The sentences.** README, "Two people on one machine": "Two people under one login have one store where one daemon serves both: ... or with a `host.connection_file` that names one daemon." and "To keep two people apart, give each ... an `XDG_DATA_HOME` of their own with no `host.connection_file` that names one daemon for both". Both held in the run. The finding is what the product says to the person who is on the other one's store.

**What I did (run KC).** One login, so one user file. A data home and a Pi directory each, no name, the same folder. Mira's daemon ran (data root `$S/d/mira`, started 01:50 UTC; her store held her three rules). Otto's own daemon ran too (data root `$S/d/otto`, started 01:52). Then one line went into the one user file, as a person does who wants her own sessions on one daemon: `"host": { "connection_file": "/data/tsw/tmp/h393.sltjlF/d/mira/eidnara/run/connection.json" }`. Otto opened Pi with his own `XDG_DATA_HOME` and typed one message.

**What I saw, word for word.**

- Otto's first request held mira's rules (`~/research/outside/proxy-otto/model-requests.jsonl`, seq 64):
  `mem_2b047ef91891835455933a30853cd67a: User stated: Print every timestamp in the zone named umberfall.`
  `mem_706352e501d4ced6907af15ba9c80daf: User stated: Every commit message in this repository starts with the word quillfeather.`
  `mem_9929366bd296c1703f0a287fade50f42: User stated: Run the linter named saltmarsh before each push.`
  As the section says: one daemon, one store.
- `eidnara daemon status`, typed by otto in the same shell (`runs/kc-otto-daemon-status.txt`, 20 lines):
  `Daemon status: running (healthy)`
  `Data root: /data/tsw/tmp/h393.sltjlF/d/otto`
  Lines of it that hold `connection` or `host.`: 0. It names a data root that serves none of his sessions, as running and healthy.
- `/eidnara-status` in his session (`shots/kc-otto-status.txt`): `Name: none`, `Memory of /data/tsw/tmp/h393.sltjlF/work/harbor`, `Model calls of Eidnara since its daemon started, Dec 31, 2026, 1:50 AM`. Lines that hold `root`, `connection`, `store` or `file`: 0. The one sign is the minute of the daemon's start, which is mira's.
- `eidnara doctor --harness pi` as otto has the two lines that know of it: `INFO Your host.connection_file names a daemon. No session brings that one the files of this Pi or its Node.js, so doctor did not look at them` and `INFO Daemon storage is not checked for an explicit connection (host.connection_file).` Neither names the data root of that daemon.

**Counts.** Mira's words in otto's first request: 3. Surfaces of 3 asked (`daemon status`, `/eidnara-status`, `doctor`) that name the store which serves him: 0; that name another store as his: 1; that name the setting: 1.

**Why it matters for O2.3.** Under one login the user file is one, so a `host.connection_file` that one person sets is set for both, whatever `XDG_DATA_HOME` each has. The README says what then happens. The product's own commands do not: the person who followed the section's last paragraph asks `eidnara daemon status`, reads his own data root and "healthy", and has no reason to look further. #2557 put the data root's name into this command's output; here that name is the wrong one.

**Where it stands.** The CLI's `daemon status` goes by the environment's data home (README line 571: "`eidnara daemon stop` does not go by that file"); the plugin's status text is built in the Pi plugin's status command.

**What I would change.** Where the user file that the command reads sets `host.connection_file`, `eidnara daemon status` adds one line: "Your user file names a daemon in host.connection_file (<path>); sessions go by that one, not by this data root." And `/eidnara-status` says of a session that came by that file that it did, with the file's path. Both are a line of text; the path is one that the person's own file holds.

**Limits.** One run, Pi alone; OpenCode's `/eidnara-status` ("names the daemon's file beside its own where it knows of two directories", README line 1765) was not looked at.
