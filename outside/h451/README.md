# Outside seat h451: explore, fields, for the source's statement O3.4

The records of one bet of 31 December 2026 on the default branch at `0c8b9e4804`: the merge at the cut of a Find
over `memory` and `host_records`, read as a scheduler reads two flows that share one link. Nothing under this
directory is part of the product, and this branch opens no pull request.

The one change to the product's tree on this branch is the prototype in `crates/portable-gateway/src/find.rs`
(commits `812e37a979`, `afcb544f69` and `705524fc1d`, the last with one test in
`crates/daemon/tests/portable_gateway/scripted.rs`): the variable `EIDNARA_PROTOTYPE_MERGE` of the gateway's process
chooses how a version 2 Find orders a memory and a candidate that hold equally many terms (`sources`,
`round-robin`, `least-served`). Without the variable, and on a version 1 binding, the order is the tip's. It is for
measurement and not for landing.

- `requests/`: the bet, the findings, the result table and the result note, as filed.
- `corpus.ts`, `corpus-b.ts`: make the two corpora from the repository's own records at one commit. `corpus/` holds
  159 memories (the entries of `docs/DECISIONS.md` and of "Done" in `docs/ROADMAP.md`), 1,124 live records (the
  merged pull requests) and 1,564 questions; `corpus-b/` holds the older 562 pull requests as memories, the newer
  562 as live records and 1,020 questions. `corpus-terms.ts` is the model of the build's terms and counts.
- `seed.ts`: writes a corpus's memories by the product's seeding mode, one statement a memory.
- `drive.ts`: one `eidnara-host gateway`, one binding, and for every question the spanning Finds at `limit` 1, 2, 5,
  10 and 32 with `sources` in both orders, each with the page of live records a host would have fetched; with
  `--per-source` also each source alone at `limit` 32, with `--v1` a binding of version 1, with `--reverse` the
  page in the opposite order. `rerun.sh` is the series as it ran last, on the build of `705524fc1d`.
- `analyze.ts`: holds the model against the build's own answers, audits every answer against the list its rule
  gives, and writes the tables. `table-a.md` is the first corpus, `table-b.md` the second, both of the build of
  `705524fc1d`.
- `show.ts`: one question as each run answered it. `find-case.ts`, `pairs-count.ts`: two small counts. `abba.ts`:
  the medians of the runs that time the prototype with no variable against the tip's gateway in a balanced order.
- `labelled.ts`: lays the repository's labelled set (the 60 memories and 24 questions of
  `packages/e2e-tests/tests/fixture-production-search.test.ts`) over the two sources ten ways and counts under each
  rule how often the answering record is a result; `labelled.md` is its table and `results/labelled.jsonl.gz` its rows.
- `compact.ts` wrote `results/`: a run's results in a short form, one line a Find (question, limit, order of
  `sources`, count of live records sent, then the results: `m:` a memory by its seeding name, `h:` a pull request).
  `results/runs` is the first corpus and `results/runs-b` the second. A run that repeats another (`tip-b`,
  `proto-rr-b`, `proto-ls-b`, the timing rounds) gave the same results and is left out. The whole answers and the
  gateway's log of each run stood under `~/research/outside/runs` on the seat's host.
- `logs/`: the repository's own test target `portable_gateway` as it ran on the prototype: with no variable at
  `afcb544f69` (377 passed) and at `705524fc1d` (378 passed), and with `least-served` in the test's environment at
  `812e37a979` (13 failed), at `afcb544f69` (2 failed) and at `705524fc1d` (2 failed, the new test passed); the
  last two series' own output; the medians of the balanced timing runs; and the two tests of the real-build target
  `portable_build` that run the case files of both versions, with no variable at `705524fc1d` (2 passed).

The scripts name the seat's own paths (`/home/tsw/research/outside`, the scratch directory in `scratch-path`, the
builds under it) and run under Bun 1.3.14.
