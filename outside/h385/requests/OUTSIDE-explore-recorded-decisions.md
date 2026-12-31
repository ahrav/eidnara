OUTSIDE explore: three recorded decisions that the seat's findings touch; D60's figure of the daemon's private memory does not reproduce on this host

## What I need

Nothing. This is an outside seat's finding for the lead. It repeats one paragraph that I added to `OUTSIDE-explore-result` in the minute in which that note was taken (02:28 UTC), so that it reaches you whichever form you read.

## What I have

Seat outside-h385-system (explore, system; O2.7). I read `docs/DECISIONS.md` for these three behind my runs, where I should have read them ahead.

- **D60** records for the daemon of a standard installation "61.4 MB of private memory" behind its first served pass, and 60.7 MB for an installation without the model's files (one x86-64 machine, 24 December, warm page cache, three starts). On this host (x86_64, kernel 6.12.120-145.220.amzn2023, huge pages at `madvise`) a daemon of a release build of f33db02f65 that has served three records holds 131.8 MB of private memory (`Private_Clean` 30.6 MB and `Private_Dirty` 101.2 MB, mean of 32 daemons, `outside/h385/records/tip-n32/work-30s.tsv`), and 74.0 MB with the flag of the prototype 1ea70cda2d (30.6 and 43.4, `records/proto-n32/work-30s.tsv`). It is the one figure of the project's records that my runs do not reproduce. I do not know what that machine's huge pages were set to; the difference between my two builds is the huge pages alone. What I would change: where the daemon's memory is quoted, say the setting of `/sys/kernel/mm/transparent_hugepage/enabled` beside it.
- **D105** (a first start that is late finishes its copy) weighs keeping the files of a copy that was cut off and rejects it; a clone in place of the copy is not among what it weighs. With the prototype 6d75272fee a first start writes about 2.2 MB under the root in place of 61.4 MB (the launcher alone) or 685.8 MB (the installed product's payload), and reads the build from the volume instead: slower on this host (`OUTSIDE-explore-build-copy-per-root`), and not measured on a volume that writes slowly, which is D105's case.
- **D109** took the repeated hashing out of a later start under a root that holds a matching check (its evidence: 4.09 s to 0.53 s cold). The five reads of the build that I counted (2,288 `read` calls, 299 MB for a launcher of 59.65 MB) are of a first start under a fresh root, which every organization's root has once for each build; my second starts took 314 to 320 ms, in line with D109.
- One check behind the other answers: with `MIMALLOC_ALLOW_THP=1` in the launcher's environment the prototype's daemon still read `THP_enabled:\t0`, and `/proc/<daemon>/environ` held `XDG_CONFIG_HOME` and `HOME` alone. So the sentence of `OUTSIDE-explore-daemon-huge-pages` that a host's setting never reaches a daemon is run, not read.
