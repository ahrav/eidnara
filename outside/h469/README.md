# Outside seat h469 (explore, fields): dead rows ahead of a search's cut

An evidence directory of an outside seat of the campaign eid-1, 31 December 2026, 18:07 to about 22:00 UTC, host
x86_64 (96 cores). Nothing under it is for landing, and the branch opens no pull request. The findings and the table
are requests to the campaign's lead; their texts are copied into `requests/` (start with `OUTSIDE-explore-result.md`).

The bet, for the source's statement O3.1: a search road returns fewer live records than its limit once enough rows
that a correction, a retirement, a stale mark or a deletion ended match the same words, as a database's top-k does over
dead versions; and the time of a search grows with them. The default branch stood at `77cc66a206`.

## The branch's commits

- "Outside seat h469: three measurements of dead rows ahead of a search's cut", "the Find measurement has a kind of
  memories marked stale" and "the search tool's words for an empty ranking whose lexical lane stopped at its scan
  bound": the measurements, at the default branch's kernel and plugin.
  - `crates/daemon/tests/portable_gateway/h469_dead_rows.rs` (registered in `portable_gateway.rs`): the gateway's Find
    over eight live memories while retired, superseded, unmatched retired, stale-marked or live filler rows grow.
  - `crates/daemon/tests/h469_route_lag.rs`: the `retrieval.query` route while the projection still holds the rows of
    retired records, by the lexical lane's scan bound.
  - `packages/opencode-plugin/src/tools/eidnara-search/h469-stale-places.test.ts` (listed in `native-tests.txt`): the
    search tool on a standard installation as memories marked stale grow.
- "Prototype (outside seat h469): the scan asks the stale marks while it holds the rows": the search tool keeps the
  memories known to be stale in a group of their own and asks the marks behind a crowded merge.
- "Prototype (outside seat h469): the matching walk reads a scope's live rows through an index of them": two partial
  indexes on `decisions` and the walk's statement over them. One kernel test fails by design, the schema digest's pin.
- "Prototype (outside seat h469): the tool mode says where a Find's answer is full of records marked stale": the
  gateway's tool mode gives such an answer a sentence of its own; no ranking changes.
- "Prototype (outside seat h469): an empty ranking whose lexical lane stopped at its scan bound goes to the stored
  rows": the search tool's share of the ranked route's case; the cause stands with the daemon's lexical lane.

## The files here

- `runs/`: every run's lines as printed. `tip-*` at the default branch's sources, `proto-*` with a prototype.
  - `tip-retired-a` to `-d`, `tip-foreign-a`, `tip-corr-a`, `tip-filler-a`, `tip-retired-v2`, `tip-corr-v2`,
    `tip-stale-a`, `tip-stale-v2`: the Find measurement by kind; `proto-retired-a` to `-c`, `proto-foreign-a`,
    `proto-corr-a`, `proto-filler-a`, `proto-retired-v2`: the same under the two indexes.
  - `tip-route-lag-c`: the ranked route behind a retirement (`-a` and `-b` stopped at the fixture's own bounds);
    `trial-route-lag-rank-budget`, `trial-retrieval-tests`, `trial-route-tests`: the same run and the tree's tests
    with the one line of `trial-lane-rank-budget.patch`, which is on no commit.
  - `tip-legacy-stale-a`, `-b`: the search tool's places at the tip; `proto-legacy-stale-a` to `-e`: with the prototype.
  - `tip-generated-a`, `proto-generated-a`: 300 generated stores against a ranking that knows every mark.
  - `tip-tools-process`, `proto-tools-process`, `proto-tools-unit`, `clippy-gateway`: the tool mode's case of a full
    answer of stale records, on the default branch's `tools.rs` and with the prototype.
  - `tip-route-tool-a`: the tool's answer to an empty ranking at its scan bound, with the default branch's
    `route-search.ts`; `proto-route-tool-b`: with the prototype.
  - `proto-kernel-all`, `proto-kernel-tests`, `proto-gateway-tests`, `proto-daemon-tests`: the tree's tests on the
    kernel prototype; `ts-*`, `proto-search-tests.log.tail`: the plugin's checks with the search prototype (the long
    logs are kept by their last lines); `clippy-*`, `fmt-check`.
- `tools/`: `run-find.sh` (one kind of the Find measurement), `batch2.sh` to `batch7.sh` (the orders the runs were
  made in, with the builds between), `table2.awk` (the table rows from a run's lines), `plan.sql` (the walk's
  statement over a table of the same columns, for SQLite's plan).
- `requests/`: the bet, the findings, the two parts of the table and the result note, as filed.

## How to run

- `EIDNARA_DIRECT_HOST_FIXTURE_BIN=target/release/examples/direct_host_fixture H469_KIND=<retired|foreign|corr|filler|stale>
  H469_STAGES=<counts> [H469_VERSION=2] cargo test --release --locked -p daemon --test portable_gateway
  h469_dead_rows_table -- --ignored --nocapture`, behind `cargo build --release --locked -p daemon --example
  direct_host_fixture --features direct-host-fixture`.
- `cargo test --release --locked -p daemon --test h469_route_lag -- --ignored --nocapture`.
- From `packages/opencode-plugin`, with `/opt/node/line-24/bin` first on the path: `bun test
  src/tools/eidnara-search/h469-stale-places.test.ts`.
