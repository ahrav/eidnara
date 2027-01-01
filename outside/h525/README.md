# Outside seat h525: explore, fields, for the source's statement O3.4

The records of one bet of 1 January 2027 on the default branch at `c3d6bb2bfd`: the one record of a host's remote
system that reaches one Find by two roads, as a reference of the local index (`host_references`) and as a live
candidate (`host_records`), beside `memory`; read as a log-structured merge tree reads a key that stands in its fresh
layer and in an older one (the newest copy shadows the older before the result is cut). Nothing under this directory
is part of the product, and this branch opens no pull request.

The one change to the product's tree on this branch is the prototype in `crates/portable-gateway/src/find.rs` (commit
`4063944e0b`): where the gateway's process holds the variable `EIDNARA_PROTOTYPE_SHADOW`, a reference whose key stands
among the candidates that a Find searches is no result of that Find. Without the variable every answer is the tip's.
It is for measurement and not for landing.

- `requests/`: the bet, the findings, the result table and the result note, as filed, with the lead's answers.
- `corpus.ts`: makes the corpus from the repository's own records at one commit: 162 memories (the entries of
  `docs/DECISIONS.md` and of "Done" in `docs/ROADMAP.md`, as seats h451 and h495 made them), 1,180 records (the merged
  pull requests, each with its title, the instant of its merge and the instant and subject of each commit it brought)
  and 1,915 questions. `corpus/` holds it, the records gzipped (the programs read `records.json` unzipped).
  `excluded-commits.txt` names, by hash alone, the 24 commits of the branch of pull request #1448 (seat h495's list),
  which the lead's bound takes out; the program drops them before it asks git for any subject.
- `lib.ts`: the seat's paths, one gateway as a child, the remote's state at an instant (`copyAt`: a record exists
  from its first commit, is `open` until its merge, and holds the subjects of the commits made by then; a reference's
  fields are the title and the state, a live candidate's are those and the subjects), and the model of the build's
  terms and counts for ASCII (seat h495's `terms.ts`).
- `seed.ts`: writes the memories by the product's seeding mode. `seeded.json` is what it printed.
- `handin.ts`: hands in the remote's records of one instant as references under one principal, and writes the host's
  own list of them (`ledger-<index>.json`, gzipped here): `level` (the instant of the questions, 2027-01-01T00:00Z),
  `day` (24 hours before), `week` (7 days before), `repair-start` (as `day`, for `repair.ts`).
- `drive.ts`: one `eidnara-host gateway`, one binding under an index's principal, and for every question at `limit`
  5, 10, 16 and 32 the roads `live` (memory and the live page), `index` (memory and the index), `naive` (all three in
  one Find), `overask` (the same asked for twice the limit, at most 32) and `ledger` (the live records that the
  host's list does not hold level, beside the index). `--order=mrh` names `host_references` ahead of `host_records`,
  `--page=30` cuts the tracker's page at 30, `--v1` binds version 1.
- `analyze.ts`: holds every answer against the seat's model of the build's one ranked list and against the target
  (each record of the remote once: by its live copy where the host sent one, else by the index's copy) and writes the
  tables: `tables-tip-<index>.md`, `tables-proto-<index>.md` (the prototype's gateway with its variable),
  `tables-plain-day.md` (the prototype's build without it), `tables-tip-repair.md`, `tables-day-mrh.md`,
  `tables-day-p30.md`.
- `same.ts`, `same.log`: two runs held against each other Find by Find. `times.ts`, `times.md`, `series-time.sh`,
  `series-time.log`: the times, the tip and the prototype in the order tip, prototype, prototype, tip, three rounds.
- `repair.ts`: the road "hand in ahead of the Find" (the writes and their time); `runs/repair.jsonl.gz`.
- `cases.ts`, `cases2.ts`, `cases/`: five made-up cases word for word at the tip and on the prototype. `probe.ts`: the
  first look. `stats.ts`: how the remote stands at two instants.
- `runs/`: each run, one line a Find in a short form (question, road, limit, the limit asked, the count and the bytes
  sent, the time, the results as `m:`, `h:` (a live candidate) or `r:` (a reference) key@revision, the reports),
  gzipped. The gateway's own log of each run stood under `~/research/outside/runs` on the seat's host.
- `logs/`: the builds, the payloads, the check of the eight locked inputs, and the repository's checks as they ran on
  the prototype.

Added behind the first commit of these records:

- The second commit that changes the product's tree, `0d2c9fc54f` (`README.md`, `docs/portable-contract.md`): the
  words for a host that takes both roads in one Find, true of the tip as it stands. `logs/docs-*.log` are the checks
  that ran with them in the tree.
- `drive.ts` takes `--limits=1,2` and `--gateway-args=--scan-bound,170`; `tables-day-l12.md` is the first,
  `reports.ts` and `reports-sb170.log` hold the second (the two runs by their reports alone, where the model does not
  speak). `audit.ts`, `audit.log`: every answer of every run against the client rules that need no model.
- `cases2.ts --hand-in-again`, `cases/c5-tip-hand-in-again.txt`: case c5 with the contract's hand-in done first.
- `gone.ts`, `gone.log`, `runs/gone-*.jsonl.gz`: 120 of the remote's records gone for the reader, and the three roads
  of the fourth finding (`retire`, `tombstone`, `known`).
- `runs/repair-2.jsonl.gz`: the second run of `repair.ts`, which gives a write's time by its kind.
  `runs/recheck-time.jsonl.gz`: the times once more at 09:57 UTC, with three times the references in the workspace.

- `random.ts`, `runs/random-tip.jsonl.gz`, `runs/random-proto.jsonl.gz`: 600 made-up cases from one seed (records that were
  not picked by hand), the prototype's rule and the host's rule held against the target on each.
- `verify.ts`: the rows of the findings' tables made again from the analysis tables and looked up in the requests.
- `series-time2.sh`, `series-time2.log`, `times2.md`, `runs/time2-*.jsonl.gz`: the doubled Find's time against the plain one's.
- `runs/*-dl10.jsonl.gz`, `reports-dl10.log`: the Find of all three under a deadline of 10 ms.

The scripts name the seat's own paths (`/home/tsw/research/outside`, the scratch directory in `scratch-path`, the
builds under it) and run under Bun 1.3.14 with the Node of line 24 first on the PATH.
