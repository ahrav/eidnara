# h704: the stock of one day, counted twice

A prototype of the outside seat h704 (explore, fields) of campaign eid-1, for the source's statement O3.3. It is
no check of the repository and no ticket's change. It lands nowhere.

It runs one day of one person in one harness on an installed build (the directory in which `npm install` of the five
tarballs ran), with the scripted Bedrock peer of `src/bedrock-peer`, and takes the stock of what the day leaves:

- `h704-day.ts` (one level up): the day. A typed rule, a `read` and a `bash` call with planted marks, a search, a
  fold, a host on `eidnara-host gateway` with one candidate of its own, a list, an erase, a stop and a start. `listed`
  writes `retention.transient_tools: ["read", "bash"]` into the user's own file. `H704_MODE=crash` kills the daemon
  inside the summarizer's run, `H704_MODE=link` makes a `cp -al` of the stopped data root and goes on,
  `H704_MODE=join` runs util-linux's `hardlink` with its defaults over it in the copy's place, `H704_SOURCE=1`
  turns `source_capture.enabled` on, and `H704_SEARCH=1` sets ranked search up with the test-only admission records
  that `H704_ADMISSION` writes (the built example `search_admission_records` of the daemon crate).
- `census.ts`: the physical count. Every entry below the day's home and temporary directory with its size and
  SHA-256, every SQLite store table by table and cell by cell, each mark in each form.
- `ledger.ts`: the kernel's count. Every path that a process of the day opened for writing, created, renamed,
  removed, truncated or bound, from `strace -f -ttt -y`, with the program that did it.
- `table.ts`: the two joined by place. A path that no rule places is printed, so the world is closed.
- `snoop.ts`: keeps a hard link to each file that is made and removed between two points, so its last bytes can be
  read. The product reads a file with a second name as missing, so a day with the snoop ends its erase as `pending`.
- `run-day.sh`: one day under all of them.
- `second-name.sh`: one second name (a hard link) at a time on each file of a stopped data root, and what
  `eidnara daemon start`, `eidnara daemon status` and the daemon's log say to each.

```sh
H704_ROOM=/some/short/dir H704_INSTALL=/where/npm/install/ran NOSNOOP=1 \
  packages/e2e-tests/release-checks/h704/run-day.sh OpenCode listed ol
# then: $H704_ROOM/runs/ol/{day.log,table.tsv,stores.tsv,ledger.json,census/*.json,peer-requests.json,host-answers.json}
```

What the days of 2 January 2027 showed stands in the seat's requests `OUTSIDE-explore-table-1.md` to `-6.md`,
`OUTSIDE-explore-the-search-places-stand.md`, `OUTSIDE-explore-a-second-name.md`, `-2.md` and `-3.md`, and
`OUTSIDE-explore-the-kernels-count.md`.

Limits: Linux, `strace` with the right to trace its children, one host. The ledger sees opens and not the bytes of a
write. The census sees plain bytes, UTF-16, hex, base64 and SHA-256 of whole texts, and a cell of raw DEFLATE; a mark
that is split or compressed otherwise is not seen.

## The refused roads

`offer.ts`, `offer-class.ts` and `offer-stopped.ts` start the installed `eidnara-host gateway` on a data root whose daemon
runs and write lines of the portable contract to it: a capture `offer` and a `write` under `host_records`, whose class
in Bind is `transient`, beside controls under `memory`; a Bind and a part with a member that states a class; and the
same lines with the daemon stopped behind Bind (the script waits for the file named last). Each text holds a mark of
its own, to be searched for afterwards.

```sh
bun offer.ts <eidnara-host> <home> <data home> <config home> <work directory>
bun offer-stopped.ts <eidnara-host> <home> <data home> <config home> <work directory> <file to wait for>
```

## A snapshot put back

`link-dest.sh` makes two snapshots of a stopped data home with `rsync`, the second with `--link-dest`, and starts the
product on the live data home, on the newest snapshot put back by `mv` (whole, and `eidnara` alone) and on one put back
by a copy. It deletes nothing and puts the day's own data home back. `second-name.sh` walks the files of
`.eidnara-coordination` too, the two lock files among them.

```sh
./link-dest.sh <data home> <home> <config home> <install directory> <a new directory on the same file system>
```

## A copy of its own

`copy-up.sh <data home>` is the prototype of an idea from file systems: under a stopped data home each file that has a
second name gets a private copy under the same name (copied beside itself with owner, mode and times, renamed over
the name), but for the payload's copy, the harness closures' files and the bootstrap, which are written once. It
prints the files, the bytes and the milliseconds. The measured comparison stands in the seat's request
`OUTSIDE-explore-a-copy-of-its-own.md`.
