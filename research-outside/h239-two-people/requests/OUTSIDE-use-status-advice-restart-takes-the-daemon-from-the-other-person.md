OUTSIDE use: with two people on one data root, OpenCode's status tells each in turn to run `eidnara daemon restart`, which takes the daemon from the other; Pi's status says nothing of it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h239 (use, usability). Build: default branch at `823552134`, installed by the README, Pi 1.10.0, OpenCode 1.19.6, x86_64, a scripted model, made-up text. Two people, mira and otto, each with a home and a user file of their own (`~/.config/eidnara/eidnara.jsonc`, written by `eidnara setup`), both with `XDG_DATA_HOME` on one directory, both in one project directory (arrangement 3b of the bet; both are one uid). The daemon was started by mira's first session at 06:16 UTC, so it read mira's user file.

**The run.**

```
otto, OpenCode, /eidnara-status (06:40):
  ⚠ configuration root mismatch: the daemon reads /data/tsw/tmp/h239.btWK33/h/mira/.config/eidnara/eidnara.jsonc and this plugin reads
  /data/tsw/tmp/h239.btWK33/h/otto/.config/eidnara/eidnara.jsonc; run `eidnara daemon restart`.
otto, OpenCode's sidebar, all session long:
  ⚠ configuration root mismatch: run `eidnara daemon restart`
otto, shell (06:43:44), while mira had a Pi session open in the same folder:
  $ eidnara daemon restart
  Daemon restart: running (started)
  Effects: stop_committed=true start_committed=true
daemon's log: 2026-12-29T06:43:44Z daemon: the user's configuration file …/h/otto/.config/eidnara/eidnara.jsonc was read whole and leaves memory on
mira, her open Pi session, next typed turn: no notice; footer `eidnara: 3K (2%) · on`; /eidnara-status: no line about the daemon's file
mira, OpenCode, /eidnara-status (06:44):
  ⚠ configuration root mismatch: the daemon reads …/h/otto/.config/eidnara/eidnara.jsonc and this plugin reads …/h/mira/.config/eidnara/eidnara.jsonc; run `eidnara daemon restart`.
mira, shell (06:45:01):
  $ eidnara daemon restart        ->  Daemon restart: running (started)
daemon's log: 2026-12-29T06:45:01Z daemon: the user's configuration file …/h/mira/.config/eidnara/eidnara.jsonc was read whole and leaves memory on
otto, OpenCode, /eidnara-status (06:45): the first warning again, word for word.
```

**The count.** 2 restarts by the status's own advice, and the state behind them is the state before them; the warning can be cleared for one person only by setting it for the other. Surfaces that named a path of the other person's home to a person: 3 (OpenCode's status dialog, the OpenCode plugin's log, the daemon's log). Surfaces of Pi that said that the daemon follows another person's file: 0 (`/eidnara-status`, the footer, `eidnara doctor --harness pi`, the session's notices), though in Pi the same holds: the daemon takes in, keeps and sends to a model by the file of whoever started it last.

**Where the path misleads.**

1. The advice is right for one person who moved `XDG_CONFIG_HOME`, and wrong for two people: each restart ends the daemon under the other person's open sessions and makes the daemon read the restarter's file, keys and proxy variables. Whose switch on memory, capture, summaries, reviews and transient tools holds for both then goes by who restarted last, and neither is told when it changed.
2. The README gives another cure for the same state, and the status does not name it: "with two files, set a switch on memory, capture, summaries or reviews, and the list of transient tools, in both. … To keep two configurations apart, give each an `XDG_DATA_HOME` of its own as well, and so a daemon of its own." (lines 1405-1411).
3. Pi says nothing, so a person who uses Pi alone on such a data root never learns that another person's file decides what the daemon keeps of their sessions. The README names OpenCode's status alone ("OpenCode's `/eidnara-status` names the daemon's file beside its own where it knows of two directories").

**Where in the code.** `packages/opencode-plugin/src/shared/fold-authority-status.ts:19` (`ROOT_MISMATCH_WARNING`) and the sentence built around it; `packages/pi-plugin/src` holds no such line.

**What I would change.** (a) In the warning, give both cures and say what the restart does: "run `eidnara daemon restart` if that file is not meant to count: the daemon then reads this plugin's file, for every session on this data root. If someone else's sessions use that file, give each of you an `XDG_DATA_HOME` of your own." (b) Say the same in Pi's `/eidnara-status` and in `eidnara doctor`, which today "looks at its own file". (c) After a restart under another configuration directory, tell an open session once that the daemon now reads another file.

Not run: a user file of mira's that turns memory or capture off, to show otto's sessions following it.

Evidence on the seat's branch `eid-outside/eid-1/outside-h239-usability`, under `research-outside/h239-two-people/`: `runs/a3b-otto-look-oc.txt` (otto's status, first), `runs/a3b-restart-otto-restart.txt`, `shots/a3b-restart-mira-after.txt`, `shots/a3b-restart-mira-pi-status.txt`, `shots/a3b-restart-mira-oc-status.txt`, `runs/a3b-restart-mira-restart.txt`, `shots/a3b-restart-otto-oc-status.txt`, `shots/typed.log`.
