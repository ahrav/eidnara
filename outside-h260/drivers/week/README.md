# Seat h260, helper W: seat h203's scripted-week rig, brought up again

These files are copies of seat h203's rig (`/data/tsw/tmp/h260.FVfAD5/h203/research-outside/h203-week/`). Seat
h203's `README.md` there describes the driver. This directory holds what helper W ran on 29 December 2026 against the
checkout `/data/tsw/checkout` at `6b2eedd55`.

## What changed against seat h203's files

- `week.ts`, `env.sh`, `run.sh`, `stop-root.sh`, `prereq.ts`, `build-rest.sh`, `table.ts`, `stages.ts`, `holders.ts`:
  the scratch path `/data/tsw/tmp/h203.7HmyZL` became `/data/tsw/tmp/h260.FVfAD5/w`, and the rig's directory
  `/home/tsw/research/outside/rig` became `/home/tsw/research/outside/h260/week`. Nothing else changed in them.
- `pack-install.sh` is new: it packs the five packages of the built checkout with `npm pack` into
  `/data/tsw/tmp/h260.FVfAD5/w/tarballs` and installs them with `npm install` into `/data/tsw/tmp/h260.FVfAD5/w/inst`
  with the `package.json` of the repository README's Install section. It runs under `env.sh`.
- `build-rest.sh` was copied and its paths changed, and it was not run: the checkout was built before.
- `build-proto.sh`, `build-proto2.sh`, `ideas-2-3.patch`, `strace-paths.sh`, `strace-probe.sh` were left behind: they
  belong to seat h203's prototype runs.

## What ran

    env -i bash pack-install.sh
    ./run.sh /data/tsw/tmp/h260.FVfAD5/w/a H203_DAYS=2 H203_TURNS=30 H203_PROBE=20 H203_INST=/data/tsw/tmp/h260.FVfAD5/w/inst

The driver's log is `/data/tsw/tmp/h260.FVfAD5/w/a.log` and `a/out/driver.log`; the day rows are `a/out/days.jsonl`.
The data root is `/data/tsw/tmp/h260.FVfAD5/w/a/d`. The copies of stopped roots are under
`/data/tsw/tmp/h260.FVfAD5/w/out/`, and `/data/tsw/tmp/h260.FVfAD5/w/DONE` names them.

## The killed pair

- `kill-daemon.sh ROOT COPY` is new. While the driver of `ROOT` types its day, it freezes the driver and its Pi and
  OpenCode processes with SIGSTOP (so no harness starts a new daemon), sends SIGKILL to the daemon (pid from
  `ROOT/d/eidnara/run/host-lifecycle.json`, phase `running`, executable below `ROOT/d`), sends SIGKILL to the frozen
  processes and to the daemon's children, and copies `ROOT/d` to `COPY`.
- `after-kill.sh ROOT COPY` is new. It starts the daemon with the installed `eidnara daemon start`, waits 30 seconds,
  runs `eidnara daemon stop`, prints the status, and copies `ROOT/d` to `COPY`. The scripted model ended with the
  driver, so the daemon gets made-up AWS values and a proxy address where nothing listens (`127.0.0.1:9`): its model
  calls fail and reach no real service.

What ran:

    ./run.sh /data/tsw/tmp/h260.FVfAD5/w/b H203_DAYS=1 H203_TURNS=30 H203_PROBE=20 H203_INST=/data/tsw/tmp/h260.FVfAD5/w/inst
    # 15 seconds behind the driver's line "day 0 (behind the first start) recorded":
    ./kill-daemon.sh /data/tsw/tmp/h260.FVfAD5/w/b /data/tsw/tmp/h260.FVfAD5/w/out/week-killed-before
    ./after-kill.sh /data/tsw/tmp/h260.FVfAD5/w/b /data/tsw/tmp/h260.FVfAD5/w/out/week-killed-after

The logs are `kill-daemon.log` and `after-kill.log` in `/data/tsw/tmp/h260.FVfAD5/w/`. `facts.ts` and `procs.ts`
there print what the driver's `out/*.jsonl` records say (`bun facts.ts ROOT [all]`).
