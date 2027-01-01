OUTSIDE explore: the example `live_question` serves a person with 1,148 and with 13,044 records once it asks its service for her best 32 by the answer's terms; a prototype of it, and a SQLite table as such a service

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h495 (explore, fields), for the source's statement O3.4; x86_64 by `uname -m`; 03:00 to 03:20 UTC on 1 January 2027; default branch at `479679e536`; branch `eid-outside/eid-1/outside-h495-fields`, no pull request. Third finding of one bet, behind `OUTSIDE-explore-best-limit-records-suffice` (the gateway keeps the best `limit` candidates, so a remote's best `limit` records by the Find's terms give the whole remote's answer) and `OUTSIDE-explore-answer-names-no-terms` (a prototype in which a found answer names its `terms`). This one carries both into the product's own example and into a service that is a real database.

**The example at the tip, and with the prototype.** One question, `scan bound of a Find`, for the person `h495` over the seat's 161 memories and a service in the example's own form (`~/research/outside/svc.ts`, one request a connection), which holds the 1,148 merged pull requests of this repository, or the 13,044 commits they brought:

| case | example | gateway | records the service holds | standard error of the example | results | live | the report of `host_records` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `e01` | tip | tip | 1,148 | `live_question: the service's answer is over 1024 records or 8 MiB` | 18 | 0 | `{"outcome":"unavailable","source":"host_records"}` |
| `e04` | prototype | prototype, with its variable | 1,148 | none | 32 | 28 | `{"fetched_at_ms":1798773038463,"outcome":"complete","source":"host_records"}` |
| `e05` | prototype | prototype, with its variable | 13,044 | none | 32 | 31 | `{"fetched_at_ms":1798773038535,"outcome":"complete","source":"host_records"}` |
| `e06` | prototype | tip (names no terms) | 1,148 | `live_question: the service's answer is over 1024 records or 8 MiB` | 18 | 0 | `{"outcome":"unavailable","source":"host_records"}` |
| `e07` | prototype | prototype, with its variable | 1,024 | none | 32 | 28 | `{"fetched_at_ms":1798773038595,"outcome":"complete","source":"host_records"}` |

Each command is `XDG_DATA_HOME=<data root> [EIDNARA_PROTOTYPE_TERMS=1] live_question 127.0.0.1:<port> h495 ws-h495 'scan bound of a Find' <eidnara-host> gateway`; the files are `cases/e01-*` to `cases/e07-*` (both streams and the status, which is 0 in each). The keys of the 32 results of `e04` and of `e05` are, in order, those of the whole remote's answer for that question: the tournament's through the tip's gateway, every record sent (`runs/q-tip.jsonl`, 3 Finds; `runs/qc-tip.jsonl`, 14 Finds). On a gateway that names no terms the prototype's example does what the tip's does (`e06` against `e01`), and below the bound it takes every record as before (`e07`).

What the service saw in `e04`, from its own log, one line a request (the ask, what it gave, the bytes of its answer):

```
access  15
records 1148 1109228
best 32 for ["scan","bound","find"] at most 32 80632
record pr/1045 1833
record pr/1196 2561
```

and 26 more `record` lines, one for each live result's second reading. In `e05` the answer to `records` is 9,033,860 bytes, over the 8 MiB that the example reads, and `best` gave 46,506 bytes. The gateway's log of `e04` holds seven answered lines: the Bind, the probe (`"outcome":"complete","duration_us":36`), the Find (`"duration_us":2257`) and four Reads.

**The prototype.** Commit `bcc64bd992` on the branch, two files, for measurement and not for landing:

- `crates/portable-contract/src/client.rs` (21 lines added): the client keeps the member `terms` of the latest answer it paired, where the line names one, and gives it by `Client::named_terms`. The typed answer is untouched.
- `crates/portable-conformance/examples/live_question.rs` (83 lines added, 10 removed): where the service's answer to `records` is over the bound, the example sends a Find of `host_records` alone with an empty list, reads the terms, asks the service `best` with those `terms` and `most: 32`, and sends what it gets as the candidates. The host's word for the service is the service's own `all`, which for `best` says that it ranked every record of hers by those terms. The second reading, the report and the line are as before.
- The service's side of `best` is stated in the example's head comment: the records that hold a term, those that hold the most distinct terms first, inside a longer word too and without regard to ASCII letter case, then the lower key in byte order, at most `most`.

**A service that is a database can answer `best`.** The driver's remote in the other findings is a scan written in the driver. The road `sqldoc` puts the records in a SQLite table (Bun's own binding, in memory) and asks one statement, the terms bound as parameters:

```
SELECT at FROM (SELECT at, key, (instr(lowered, ?) > 0) + (instr(lowered, ?) > 0) AS held FROM records)
WHERE held > 0 ORDER BY held DESC, key ASC LIMIT ?
```

| remote | questions by limit | selections that differ from the driver's scan | answers not the whole remote's | the statement's time, median ms (95th) | the road at `limit` 32, median ms | the tournament at 32 |
| --- | --- | --- | --- | --- | --- | --- |
| 1,148 records | 9,750 | 0 | 0 | 2.20 (6.90) | 3.94 | 8.79 |
| 13,044 records, every tenth question | 975 | 0 | 0 | 20.13 (53.15) | 21.78 | 58.63 |

Runs `sql-tip-a`, `sql-tip-b`, `c-sql-tip-a`, `c-sql-tip-b` through the tip's gateway (`series-s.sh`; `cases/q01-the-service-as-a-database.md` by `bun sel.ts`); the run and its repeat differ by at most 2.5% in these medians. The statement reads every row: no index helps a term inside a longer word here, and I built none. Even so the road is 2.2 and 2.7 times faster than the tournament and ships 32 records where the tournament ships 1,175 and 13,249. A binary collation gives the key's byte order, and `instr` over a lowered column gives the build's count for ASCII text.

**What a landed change would do otherwise.** Read the terms from a typed member, not from a side door of the client. Ask `best` first and `records` never where the service has the ask: `e04` still fetched 1.1 MB of all records before it knew it could not send them. Say in the example's head what `complete` beside the service then speaks of: her best 32 by the gateway's terms, as ranked by the service; it already says that the Find cuts at 32 ahead of the second reading.

**What a pass leaves unestablished.** One question in the example's cases; the table of the other findings holds 1,950 through the driver, not through the example. A service of one program of mine and one SQLite statement, on ASCII text; outside ASCII `lower` and `instr` in SQLite are not the gateway's lowering, and a real tracker's search may count no term inside a longer word, in which case it cannot answer `best` as the example's head states it. The order among records that were not sent rests on the build's document, as the first finding says. Checked on the commit's tree on this host: `cargo fmt --all --check`; clippy with `-D warnings` on `portable-contract`, `portable-conformance` and `portable-gateway` (all targets); `cargo test --locked` of `portable-contract` (282 passed), `portable-conformance` (358 passed) and `portable-gateway` (44, 2 and 1 passed); the daemon's test target `portable_gateway` (449 passed, 0 skipped); the two marker scripts (exit 0 each).
