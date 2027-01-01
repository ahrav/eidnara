# Outside seat h570: explore, fields, for the source's statement O3.4

The records of one bet of 1 January 2027 on the default branch at `604c2afce4`: the position of the local index of a
remote system (`host_references`), that is what says whether the references that stand agree with the host's records.
Read as a database reads a replica (the source's position that it has applied stands in the store beside the rows),
as HTTP reads a cached copy (a validator shown to the origin) and as an index-only scan reads an index (trusted only
where a map says so). Nothing under this directory is part of the product, and this branch opens no pull request.

The one change to the product's tree on this branch is the prototype in `crates/portable-gateway/src/find.rs` (commit
`d0238b6a77`, and `407f26c247` for its test's clippy line): where the gateway's process names a key in the variable
`EIDNARA_PROTOTYPE_LEVEL_MARK`, the reference under that key is the host's level mark, whose `revision` is the host's
position in its system's changes at the last hand-in that it settled; a Find states the position the host knows now
as the revision of a candidate under the same key, and the report of `host_references` then reads `current` exactly
where the mark stood at that position in the state the references were read at. Without the variable every answer is
the tip's. It is for measurement and not for landing.

- `requests/`: the bet, the findings, the result table and the result note, as filed, with the lead's answers.
- `corpus/`: seat h525's corpus, unchanged (162 memories, 1,180 records with a state at any instant, 1,915 questions;
  made by its `corpus.ts` on `eid-outside/eid-1/outside-h525-fields`), the records gzipped here (the programs read
  `records.json` unzipped).
- `lib.ts`: the seat's paths, one gateway as a child (seat h525's), the remote's state at an instant (`copyAt`), the
  remote's position at an instant (`position`: one step for each record that came to be and one for each merge), the
  mark's key, and the model of the build's terms.
- `seed.ts`: the memories by the product's seeding mode. `stats.ts`, `lagstats.ts`, `feed.ts`: how the remote stands
  at the instants of the runs, and its steps by kind.
- `handin.ts`: the host. A whole hand-in of the remote's records of one instant as references under one principal,
  or a batch from where the host's own list stands (`--from-ledger`, the contract's road) or from where the store's
  mark stands (`--from-mark`); the mark handed in last; `--cut=N` ends the gateway's process behind N writes.
  `ledgers/`: the host's own lists, gzipped.
- `drive.ts`: one gateway, one binding, every question at the limits given, by the roads `plain` (the Find over
  `memory` and `host_references`), `stated` (the same with the host's position stated as a candidate under the mark's
  key), `probe` (the mark read back by a Find for its word) and `read` (the same by a `retire` at order 0).
- `phase-a.sh` to `phase-d.sh`, `series-time.sh`: the runs in their order; `logs/phase-*.log` is what each printed.
  A: the indexes of a day and a week before, the second workspace, the copy of the data root. B1: the level index,
  the batch that brings a day-old one level, the batch cut by `kill -9`. B4: every state that one store holds at
  once. B5: the cut batch taken up again; the data root put back from the copy; the contract's road and the mark's
  road behind it. B7: `workspace delete-memory`, and both roads behind it. C: a scan bound of 170; the archive and
  the restore. D: indexes 1, 3, 6, 12, 48 and 96 hours behind.
- `analyze.ts`: a set of runs held against the level index's answers (the run `level-proto`, road `stated`), record
  by record by key, with the words of the index's report and what the probe read; `tables/` holds what it printed.
  `words.ts`, `audit.ts`: the words of the index's report over runs. `same.ts`: two runs Find by Find. `example.ts`:
  one question across runs. `times.ts`, `bylimit.ts`, `times.md`: the times of the quiet series.
- `race.ts`, `runs/race-*.jsonl.gz`, `logs/race-*.log`: one gateway asks while another brings the index level.
- `markcost.ts`: the mark's own write. `cover.ts`: what a level index of titles and states can give of the remote's
  matching records (no gateway).
- `say.ts`, `cases/`: request lines sent word for word and their answers (`probe`, `two-writers`, `bare-mark`,
  `archived`).
- `runs/`: each run, one line a Find in a short form (question, road, limit, bytes sent, time, the results as `m:`,
  `h:` or `r:` key@revision, the reports), gzipped. The gateway's own log of each run stood under
  `~/research/outside/runs` on the seat's host.
- `logs/`: the builds, the payload, the check of the eight locked inputs, the phases, and the repository's checks as
  they ran on the prototype.

The scripts name the seat's own paths (`/home/tsw/research/outside`, the scratch directory in `scratch-path`) and run
under Bun 1.3.14 with the Node of line 24 first on the PATH.

Added behind the first commit of these records:

- The second commit that changes a file of the product, `345fdc0a40` (`docs/portable-contract.md`): the words for a
  host that has to know whether the store still holds what it handed in, true of the tip as it stands.
  `logs/docs-*.log` are the checks that ran with them in the tree.
- `phase-d.sh`, `runs/lag-*.jsonl.gz`, `tables/lag.md`, `logs/lagstats.log`: the lag series of the fourth finding.
- `series-novar.sh`, `times-novar.md`, `runs/novar-*.jsonl.gz`: the prototype's build without its variable against the
  tip's on identical lines, two rounds.
- `logs/limit5.log`, `runs/l5-tip.jsonl.gz`: the level index at limit 5. `logs/after.log`, `logs/after2.log`,
  `runs/after*.jsonl.gz`: the Find behind each kind of read of the mark, at two sizes of the store.
- `logs/audit.log`: the words of the index's report over every run file (`bun audit.ts`).
