OUTSIDE explore: the result table of seat h435, part 1 of 3: each act of O2.6 on one workspace, in one shared data root and with a data root each, with the command, what it printed, and what the neighbour's files, answers and times did

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h435 (explore, fields), host x86_64 (`uname -m`; AMD EPYC 9R14, 96 cores, one socket; the data roots, the scratch directory and the build tree stood on xfs on one NVMe device, `/dev/nvme0n1p1`, mounted at `/data/tsw`; `cp -a` clones extents there), 31 December 2026, 12:10 to 14:20 UTC. Build: default branch at `9946d526c0`, `cargo build -p daemon --bin eidnara-host --locked --release`, `bun run --cwd packages/shm-native build:native`, `bun scripts/build-host-payload.ts --release --out <dir>`: payload-manifest digest `b911c35f9feb75c7746cffacf77b53d6423f0a6ff32ea00ae50e3fa4a54f758d`, launcher sha256 `9d3e88545a3120117f80514f862b78bf43962ad35ae900c19b8f6fe6618fa2be`. Each `eidnara-host` ran as `env XDG_DATA_HOME=<root> XDG_CONFIG_HOME=<scratch>/cfg HOME=<scratch>/home <payload>/payload/bin/eidnara-host ...` (`rig/host.sh`), under no configuration file. Scripts and records: branch `eid-outside/eid-1/outside-h435-fields`, `outside/h435/rig/` and `outside/h435/runs/`; the same under `~/research/outside/h435/`.

**Fixture.** B = `ws-b`: 200 records (`bravoqz rule 0000000: the harbor service listens on port 20000 and rotates its logs weekly ubravoqz0000000`, and so on) and one written with `"author":"pat","own":true`. A = `ws-a`: 10,000 records of the same form with the marker `alfaqz`. All through `eidnara-host gateway --seed`, one process a statement, eight at a time. B's fifty questions are fifty Finds for the terms `ubravoqz0000001`, `ubravoqz0000004`, ... (one record each), three passes through one gateway, once bound with `"versions":[1]` as `sam` and once with `"versions":[2]` as `pat`; a state's figure is the median over the questions of each question's median (`rig/ask.ts`). Behind each act the walk waits until the files of the root stand unchanged in two looks 3 s apart, twice in a row (`quiet` in `rig/lib.sh`: the daemon writes artifact files and store pages about 5 s behind a write), then hashes every file of the root that holds B, asks, waits and hashes again (`rig/snap.sh`, `rig/snapdiff.sh`).

**Layouts.** `shared` (`rig/shared.sh x1 10000`, `x2`): one root, one daemon, A and B in it, the product's commands. `each` (`rig/each.sh x1 10000`, `x2`): B in a root and a daemon of its own, A in another; the product's commands inside A's root, and then the acts on the root itself. Walks `x1` of both layouts ran at the same time on cores 0 to 23 and 24 to 47, and so did `x2`. Figures are `x1 / x2`.

**Table 1: the acts on A.**

| act | shared: command and what it printed | shared: time | each: command and what it printed | each: time |
| --- | --- | --- | --- | --- |
| create | the first `gateway --seed` under `ws-a`: `{"object_id":"mem_...","revision":1}` | 42 / 62 ms | `mkdir -m 700 <root>`; `eidnara-host start --payload-dir ... --payload-manifest-digest ...`: `"ok":true,"state":"running","reason":"started"`; then the first `gateway --seed` | 2,530 / 2,866 ms and 42 / 41 ms |
| write 9,999 more | `gateway --seed`, eight writers: 9,999 written, 0 failed (0 / 2 statements were answered by a busy or starting store and sent again) | 192 / 277 s | the same in A's root: 9,999 written, 0 failed (1 / 2 sent again) | 194 / 274 s |
| show | `workspace show --workspace ws-a`: `{"memories":10000,"kept_for_one_person":0,"state":"open"}` | 27 / 24 ms | the same line | 27 / 28 ms |
| archive | `workspace archive --workspace ws-a --operator op1`: `{"state":"archived","at":"2026-12-31T12:30:30Z"}` | 16 / 18 ms | the same command in A's root | 17 / 16 ms |
| archive, as an act on the root | none | | `eidnara-host stop` and `mv <root> <aside>`; back: `mv` and `eidnara-host start` | 238 + 3 ms; 3 + 347 ms |
| transfer | `workspace export --workspace ws-a --operator op1 --to <file>`: exit 1, `eidnara-host workspace: the workspace holds more than one export can carry (8192 revisions at most); nothing was written; data root: ...` | 158 / 155 ms | the same refusal in A's root; then `eidnara-host stop`, `cp -a <root> <copy>`, `eidnara-host start` under the copy; A's fifty questions asked of the source and of the copy give one sha256 (`24b67b04e4d5...`), 50 results each | refusal 154 / 157 ms; stop 237 ms, copy 1,338 / 1,348 ms, start of the copy 3,793 / 3,792 ms |
| restore | `workspace restore --workspace ws-a --operator op1`: `{"state":"open"}` | 21 / 23 ms | the same | 29 / 29 ms |
| delete | `workspace delete-memory --workspace ws-a --operator op1`, five times: four times `{"cause":"claim_artifacts","joined":[],"state":"pending"}` with exit 1, then `{"joined":[],"state":"done"}` | 25.0 s four times and 14.2 s / 12.4 s: 114.3 / 112.5 s | `eidnara-host stop`; `rm -rf <root>` | 238 + 692 ms / 237 + 683 ms |
| show behind the delete | `{"memories":0,"kept_for_one_person":0,"state":"open"}`; B: `{"memories":201,"kept_for_one_person":1,"state":"open"}` | 24 ms; 11 ms | A's root is gone; B's root answers the same line for B | |

At 300 records (`runs/shared-s300`, `runs/undo-*`) `workspace export` wrote a file of 143,358 bytes (`{"records":300,"revisions":300,"retired":0,"kept_for_one_person":0,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":0,"joined":0,"daemon_written":0},"state":"written"}`, 23 ms) and `delete-memory` answered `done` in one run of 3.4 to 7.5 s.

**Table 2: the neighbour B behind each act on A.** "files" is the count of files of B's root (in `shared`: of the one root) whose sha256 differs from the look before the act, with files added and removed; the root's own late work and B's own asking are in the looks before, not in this count.

| behind | shared: files changed, +added, -removed | shared: Find v1 / v2, ms (x1) | (x2) | each: files of B's root changed | each: Find v1 / v2, ms (x1) | (x2) |
| --- | --- | --- | --- | --- | --- | --- |
| B alone, three idle looks | 0, and once 2 (its own log) | 0.80, 0.86, 0.80 / 0.83, 0.87, 0.86 | 0.80, 0.77, 0.78 / 0.88, 0.82, 0.86 | 0, and once 2 (its own log) | 0.83, 0.77, 0.77 / 0.90, 0.85, 0.86 | 0.77, 0.80, 0.77 / 0.86, 0.84, 0.85 |
| create A | 3, +2 | 0.79 / 0.87 | 0.80 / 0.83 | 0 of 419 | 0.80 / 0.80 | 0.73 / 0.78 |
| write 9,999 | 4, +19,998 | 0.86 / 4.80 | 0.85 / 4.56 | 0 of 419 | 0.80 / 0.86 | 0.73 / 0.82 |
| archive A | 3 | 0.86 / 4.73 | 0.82 / 4.74 | 0 of 419 | 0.78 / 0.81 | 0.76 / 0.85 |
| export A (refused) | 0 | 0.85 / 4.68 | 0.83 / 4.64 | 0 of 419 | 0.82 / 0.84 | 0.80 / 0.84 |
| restore A | 3 | 0.84 / 4.72 | 0.83 / 4.57 | 0 of 419 | 0.82 / 0.81 | 0.76 / 0.81 |
| copy of A's root, started | | | | 0 of 419 | 0.78 / 0.87 | 0.78 / 0.83 |
| A's root moved aside | | | | 0 of 419 | 0.82 / 0.86 | 0.78 / 0.83 |
| A's root moved back, started | | | | 0 of 419 | 0.75 / 0.79 | 0.77 / 0.82 |
| delete A | 7, -20,000 | 0.86 / 1.33 | 0.85 / 1.29 | 0 of 419 | 0.74 / 0.80 | 0.76 / 0.85 |
| a second look | 0 | 0.83 / 1.30 | 0.80 / 1.25 | 0 of 419 | 0.76 / 0.78 | 0.76 / 0.85 |
| the daemon started again | | 0.83 / 1.28 | 0.78 / 1.28 | | 0.81 / 0.85 | 0.85 / 0.85 |

The files that changed in `shared` are `eidnara/context/kernel/kernel.sqlite`, its `-wal` and `-shm`, `eidnara/context/kernel/acknowledged-commits`, the artifact objects under `eidnara/context/kernel/artifacts/objects/`, and for the delete also `eidnara/context/store.db` with its `-wal` and `-shm` (`runs/shared-x1/snaps/*.diff`). B's fifty answers gave the sha256 `71c3991fd2c0...` in every state of every walk, 50 results, every outcome `complete`.

**Table 3: the bytes.**

| | shared (x1 / x2) | each (x1 / x2) |
| --- | --- | --- |
| the root with B alone, without the payload's copy | 14.98 / 14.69 MB in 419 files; `kernel.sqlite` 7.51 / 7.48 MB | B's root 14.74 / 14.78 MB in 419 files; `kernel.sqlite` 7.51 / 7.52 MB |
| with A's 10,000 records | 302.6 MB in 20,419 files; `kernel.sqlite` 276.2 MB | A's root 276.0 / 295.8 MB; B's root as before |
| behind A's delete | 362.5 MB in 419 files; `kernel.sqlite` 361.5 / 361.6 MB, 10,077 / 10,064 of 88,249 / 88,284 pages free | A's root: 0; B's root as before |
| A's marker `alfaqz` under the root before the delete | 60,000 occurrences in 20,001 files (30,000 in `kernel.sqlite`) | the same in A's root; 0 in B's root |
| A's marker behind the delete | 0 in every file, also with the daemon stopped | no root; 0 in B's root |
| B's marker `bravoqz` | 1,203 occurrences in 401 files before and behind | the same in B's root, 0 in A's |

On this file system a `cp -a` clones extents: the copy of a root that had been started and held nothing took 0 MB of the device (`df --output=used` before and behind, `sync` between), where that root's first start had taken 709 MB, the launcher's own copy of the payload. So the copies of Table 1 show what a copy of a root costs where clones are to be had, and `ws.sh transfer`, which moves the bytes through `tar` and compares both sides, shows the other case (3.25 s for 281 MB in 20,012 files; part 2, Table 4).
