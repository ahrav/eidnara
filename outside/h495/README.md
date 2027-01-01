# Outside seat h495: explore, fields, for the source's statement O3.4

The records of one bet of 1 January 2027 on the default branch at `479679e536`: the road by which the records of a
host's remote system reach a Find over `memory` and `host_records`, read as a distributed search engine reads a query
over its shards (each shard answers its best k by the coordinator's sort key; the coordinator merges). Nothing under
this directory is part of the product, and this branch opens no pull request.

The one change to the product's tree on this branch is the prototype in `crates/portable-gateway/src` (commit
`27f0e2181b`: `find.rs`, `lib.rs`, `serve.rs`): where the gateway's process holds the variable
`EIDNARA_PROTOTYPE_TERMS`, a found answer on a version 2 binding names `terms`, the terms the Find counted, and in
each result `matched`, its count of them. Without the variable, and on a version 1 binding, an answer is the tip's.
It is for measurement and not for landing.

- `requests/`: the bet, the findings, the result table and the result note, as filed.
- `corpus.ts`: makes the first corpus from the repository's own records at one commit: 161 memories (the entries of
  `docs/DECISIONS.md` and of "Done" in `docs/ROADMAP.md`, as seat h451 made them), 1,148 live records (the merged pull
  requests, each a title and the subjects of its commits) and 1,950 questions. `corpus/` holds it, the records
  gzipped (a commit's subject among them names the marker that the repository's commit hook refuses in a text file;
  the programs read `records.json` unzipped). `corpus-c.ts` makes
  the second remote, the 13,044 commits that those merges brought (`bun corpus-c.ts 479679e536 corpus-c`; its 8.9 MB
  are not kept here). `excluded-commits.txt` names, by hash alone, the 24 commits of the branch of pull request #1448,
  which the lead's bound on this seat takes out; both programs drop them before anything of them is kept.
- `terms.ts`: the two rules for a query's terms that a host can take from the repository (the reference function's,
  and the document's for this build) and the build's count, for ASCII.
- `seed.ts`: writes the memories by the product's seeding mode. `seeded.json` is what it printed.
- `drive.ts`: one `eidnara-host gateway`, one binding, and for every question each road at `limit` 1, 2, 5, 10 and 32:
  `page`, `words100`, `words1024`, `tournament`, `ref`, `doc`, `sentinel` (the tip's contract) and `checked`, `probe`,
  `signature` (the prototype's members). Its head comment and the comments of the roads say what each does.
  `series-a.sh`, `series-c.sh` and `series-w.sh` are the runs as they ran; `series-*.log` is what they printed.
- `analyze.ts`: holds every road's last answer against the whole remote's (the tournament's through the tip's
  gateway) and writes the tables: `table-a.md` (the first remote), `table-c.md` (the second), `table-v1.md` (a
  version 1 binding). `peek.ts` is the short count of one run; `holds.ts` counts the records that hold a term.
- `svc.ts`: a service in the form of the example `live_question`, for the cases `e01` to `e03`. `show.ts`, `say.ts`:
  one question word for word. `unicode.ts`: five made-up cases outside ASCII.
- `cases/`: the example above and at the bound (`e01`, `e02`), the stock client on the prototype's answers (`e03`),
  one question through the prototype (`p01`), the probe by one-word candidates at the tip and on the prototype
  (`s01`), the cases outside ASCII (`u01`), the records that hold a term (`h01`).
- `runs/`: each series' first run, one line a Find in a short form (question, road, step, limit, the count and the
  bytes sent, the time, the results as `m:` or `h:` key@revision, the reports, the terms and counts where the answer
  names them), gzipped. A repeat gave the same results and reports in every Find and is left out; the gateway's log
  of each run stood under `~/research/outside/runs` on the seat's host.
- `logs/`: the repository's checks as they ran on the prototype at `27f0e2181b`.

The scripts name the seat's own paths (`/home/tsw/research/outside`, the scratch directory in `scratch-path`, the
builds under it) and run under Bun 1.3.14.

Added behind the first commit of these records:

- The second prototype commit, `bcc64bd992` (`crates/portable-contract/src/client.rs`,
  `crates/portable-conformance/examples/live_question.rs`): the client keeps the `terms` an answer names, and the
  example, where its service's answer is over the bound, asks the service for her best 32 records by those terms.
  `cases/e04` to `e07` are its runs; `svc.ts` answers the ask `best`.
- `drive.ts` has three roads more: `words100` and `words1024` (a host that asks its tracker with the question's
  words) and `sqldoc` (the service a SQLite table). `series-w.sh` and `series-s.sh` are their runs; `sel.ts` gives the
  time of the service's selection; `table-v1.md` is a version 1 binding.
- `live.ts`, `bound.ts`, `stopped.ts`: whose records the whole remote's answers hold, a Find at the candidates' bound,
  and a Find of `host_records` alone under a stopped daemon (`cases/l01`, `b01`, `d01`; `q01` is the database's time).
- `corpus-q/` and `corpus-qc/` hold the one question of the example's cases, for the tournament that its results are
  held against (`runs/q-tip`, `runs/qc-tip`); their records are those of `corpus/` and of the second remote.
