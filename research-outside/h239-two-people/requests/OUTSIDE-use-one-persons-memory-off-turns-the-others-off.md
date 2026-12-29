OUTSIDE use: on one data root, one person's `memory.enabled: false` turns the other person's memory off; the other's status names no cause, the doctor passes 9 of 9, and the list's hint says "your own configuration file"

## What I need

Nothing. This is an outside seat's finding for the lead. It is the run that `OUTSIDE-use-status-advice-restart-takes-the-daemon-from-the-other-person` named as not run.

## What I have

Seat h239 (use, usability). Build: default branch at `823552134`, installed by the README, Pi 1.10.0, x86_64, a scripted model, made-up text. Two people, mira and otto, each with a home and a user file of their own (a `principal` each), one data root, one project directory (arrangement 3c of the bet; both are one uid). The daemon was last started by mira (06:45 UTC), so it reads mira's user file.

**The run.**

```
07:08     mira adds to HER user file:  "memory": { "enabled": false }
07:08:42  daemon's log: daemon: the user's configuration file …/h/mira/.config/eidnara/eidnara.jsonc was read whole and turns memory off
otto, whose own file says nothing of memory, opens Pi in the folder (no notice at the start; footer `eidnara: 3K (2%) · on`) and types:
          Tag every release with the word alderwick.
otto: /eidnara-memory-mark list
          …/shared/harbor has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list.
          The daemon may read memory as off for this project. Its log names your own configuration file at its start and at each change of
          whether that file turns memory off, and warns of a file that it could not read whole.
otto: /eidnara-status
          Counts: 0 history_segments · memories 0
          Automatic capture is off: it takes nothing from what you say in this session now.
otto: eidnara doctor --harness pi
          PASS user eidnara.jsonc is valid JSONC: …/h/otto/.config/eidnara/eidnara.jsonc
          Summary: PASS 9 / WARN 0 / FAIL 0
07:09     mira takes the line out again
07:09:48  daemon's log: … was read whole and leaves memory on
otto, a new session, a rule typed:  /eidnara-status -> memories 1 / Capture is on: Eidnara takes in what you say in this session for memory.
```

**The count.** Otto's typed rule while mira's line stood: 0 capture jobs in the store, 0 memories. Surfaces that told otto that a file turns memory off: 2 (the status, as a fact; the list, as a guess). Surfaces that told him which file, or that it is not his: 0 on the screen; the daemon's log alone has the path, and the list's hint calls it "your own configuration file". The doctor, the one command that names files and reasons, checked otto's file and passed 9 of 9.

**Where the path misleads.** A person told "capture is off" looks in their own file, finds nothing that turns it off, runs the doctor and gets a clean pass. The README has the rule ("its own file says what the plugin does, and the daemon's file what the daemon takes in, keeps and sends to a model … `eidnara doctor` looks at its own file", lines 1405-1410), and OpenCode's status names the daemon's file (the other finding), but in Pi nothing on the screen leads from "capture is off" to another person's file. The switch also works the other way round with no word: whoever restarts the daemon decides whether the other person's sessions keep memory.

**Where in the code.** The hint: `packages/opencode-plugin/src/shared/memory-list.ts:45`. The status line: `memoryStatusText` in `packages/opencode-plugin/src/shared/memory-capture.ts:310-331` ("Automatic capture is off: …"), which has no file to name.

**What I would change.** (a) Where the daemon's user file is not the plugin's own, let the status line and the list's hint name it: "Capture is off by the daemon's user file, …/h/mira/.config/eidnara/eidnara.jsonc, which is not the file of this session (…/h/otto/…)". (b) Let `eidnara doctor` ask the running daemon which user file it reads and warn where it is another one than its own, with what that file turns off. (c) In the hint, say "the daemon's configuration file" in place of "your own".

Evidence on the seat's branch `eid-outside/eid-1/outside-h239-usability`, under `research-outside/h239-two-people/`: `shots/moff-otto-r1.txt`, `shots/moff-otto-list.txt`, `shots/moff-otto-status.txt`, `runs/moff-otto-doctor.txt`, `shots/moff-otto-after-status.txt`, `shots/typed.log`.
