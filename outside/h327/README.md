# Outside seat h327 (use, usability), campaign eid-1: the update in the middle of the story

This directory stands on the seat's own branch and is no part of any tree that lands. It holds what the seat's requests
(`~/requests/OUTSIDE-use-*.md` on the seat's host, copied under `requests/`) cite.

The bet (the lead's, dealt 06:29 UTC on 30 December 2026, for the source's statement O5.5): the source's story of a
decision recorded in one harness, retrieved and corrected in a second, and used by a host's task that resumes, walked
across an update of Eidnara with one part updated first and the others a session later, in each order a person can
reach from the README's update steps; reversed, and in a folder with no repository. Walked on 30 December 2026,
08:57 to about 09:45 UTC, on one x86_64 host, with three builds, each built in one tree and installed by the README's
Install block: R = `eidnara-2026.12.28.4` (a932e6fb7), N = `eidnara-2026.12.29` (64398ec5b), T = `origin/main` at
47104b754; Pi 1.12.0 and OpenCode 1.19.6.

- `rig/walk.ts`: one telling, `bun walk.ts <lane> <port> <order> <PO|OP> <repo|plain> [tag]`, with `OLD` and `NEW` in
  the environment naming the two builds (default R and N). Its head says what each order is. `rig/lane.sh` runs
  tellings from R to N one after another on one lane; `rig/lane2.sh` does it for another pair
  (`OLD=N NEW=T lane2.sh <lane> <port> "<order> <PO|OP> <repo|plain>"`), and with `REOPEN_QUIET=1` the session of the
  mixed state is first opened again with nothing typed.
- `rig/tui-b.sh`, `rig/tui-c2.sh`: order B (R to N) and order C2 (N to T) typed into the terminals of Pi and OpenCode
  in a tmux pane, one screen a step.
- `rig/table.ts`, `rig/sum.sh`: one row a telling (`bun table.ts`, `bun table.ts -NT`), and one telling step by step.
- `rig/build.sh`: the README's Install block in the one build tree, tarballs by build.
- `rig/lib.ts`, `rig/peer2.ts`, `rig/eventstream.ts`, `rig/tty.ts`, `rig/host_task.rs`, `rig/killcell.sh`,
  `rig/mkhome.sh`, `rig/setup-home.sh`, `rig/pe.sh`, `rig/steps-*.json`: seat h288's rig
  (`eid-outside/eid-1/outside-h288-usability`, itself from seat h225's) with this seat's paths: the person's shell,
  a Pi session over its RPC mode, an OpenCode session over its own server, the scripted model behind a proxy, the
  host's task. `lib.ts` here also keeps a Pi session's id, so that `pi --session <id>` can open that session again.
- `out/<order>-<PO|OP>-<repo|plain>.json`: the 28 tellings from R to N; `out/*-NT.json`: the 28 from N to T;
  `out/B-OP-repo-RN.json`: one more with the quiet reopen. One member a step: what was typed, what each side said.
  `out/*.log` is the telling's own log, `out/*-logs/daemon.log` the daemon's log of its data root.
- `out/*.first-run-wrong-reopen.*`: four tellings of the reversed order whose first run opened the newest Pi session
  again (`pi --continue`) in place of the session of the mixed state; kept because they show what `--continue` does.
- `out/tuiB-*`, `out/tuiC2-*`: the tellings typed into the terminals. `*-first-run-*`: runs whose later screens are
  void because the rig's quit did not leave the harness; their first screens stand.
- `out/hand-*.txt`: `eidnara setup` and `eidnara doctor` run by hand over a home whose registrations name another
  install directory, for N over R, T over N, and the prototype's doctor.
- `peer-logs.tar.gz`: every request the scripted model was sent.
- `out/*-RN2.json`, `out/*-NT2.json`, `out/second-run-compare.txt`: the second run of every telling and its rows laid
  beside the first run's (`rig/compare.sh`). `out/E-*.json`: order E, the story begun behind the update; `out/Ec-*.json`: the
  same with every step done in place and one terminal left open. `out/Zi-*.json`, `out/Zr-*.json`: the update in place
  with every step, and with `eidnara daemon restart` for the two stops.
- `readme-update-steps.patch`: one passage for the README's update steps; it applies to 47104b754.
- `requests/`: the seat's requests as filed, the three parts of the table and the result among them.

One prototype stands in the product's tree on this branch, as its own commit: `packages/cli/src/commands/doctor-opencode.ts`
with its test, for the finding `OUTSIDE-use-doctor-passes-a-registration-of-another-install.md`.

No benchmark and no other change to the product. The paths are those of the seat's scratch directory. The rig starts
daemons under data roots of its own and uses no login, no provider and no key.
