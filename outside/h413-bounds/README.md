# The bounds of one data root, read as shares between tenants

Research files of the outside seat h413 (explore, system; statement O2.3), 05:54 to about 09:50 UTC on 31 December
2026, host x86_64, default branch at `408858314f`. Nothing here is a product file, and no check of the tree reads it.

The seat's question: every count, byte budget and record of fixed size that the daemon keeps is counted under
something, the whole data root, a project, a bare session id or a reader. Two organizations on one data root meet in
each count that is not their own. What is a tenant who used nothing refused, delayed or made to lose there?

| file | what it holds |
| --- | --- |
| `census.tsv` | 30 bounds by what each is counted under, where it stands, what happens at it, the words of the refusal, the document that says it, and the evidence |
| `runs/run-census-default-branch.txt` | every `BOUND` line of the seat's tests on the default branch's `lib.rs` (the branch at `a34beef33f` for that file) |
| `runs/run-census-prototype.txt` | the same on the branch's head, with the prototype |
| `runs/run-pages-856b3d6ce6.txt`, `runs/run-bounds-tip.txt`, `runs/run-bounds-prototype.txt`, `runs/run-deleted-record-tip.txt`, `runs/run-applying-before-rule-3.txt`, `runs/run-two-served-routes-at-abc1a330ba.txt`, `runs/run-two-served-routes-at-d27995ee2d.txt`, `runs/run-behind-a-restart.txt` | the lines of single runs, as the requests cite them |
| `runs/wire-tip-fixture.log`, `runs/wire-tip-fixture-wait-602s.log`, `runs/wire-prototype-fixture.log`, `runs/wire-head-fixture-d27995ee2d.log` | the wire test against a fixture daemon process of the default branch's `lib.rs` (with the ten minutes waited out once), of the prototype at `039e72244e` and of its last form |
| `runs/prototype-reader-aware-collector.patch`, `runs/prototype-third-rule.patch`, `runs/prototype-served-routes.patch`, `runs/prototype-first-page-between-served-routes.patch` | the prototype's product lines alone, a patch for each of its four commits |
| `runs/prototype-last-form-without-the-third-rule.patch`, `runs/run-census-without-the-third-rule.txt` | the last form less the rule for a series that applies, as one patch against the default branch's `lib.rs`, and the seat's tests and the library suite on it; no commit of the branch |
| `requests/` | the seat's requests as filed |

The tests stand in `crates/daemon/src/bounds_census_tests.rs` (in process, they print `BOUND` lines and assert
little; three tests assert: `a_series_of_another_reader_takes_no_pass_from_the_sessions_own_route` and
`a_series_that_applies_for_another_reader_holds_no_pass_of_the_sessions_own_route_back` are held by the prototype
alone, and `a_series_of_a_served_route_of_another_reader_is_left_intact` by the default branch and the prototype)
and in `crates/daemon/tests/bounds_census_wire.rs` (a fixture daemon process over the wire, `WIRE` lines).

```
cargo test -p daemon --all-features --locked --lib --no-run
target/debug/deps/daemon-<hash> bounds_census --nocapture --test-threads 1
EIDNARA_DIRECT_HOST_FIXTURE_BIN=<a fixture binary> cargo nextest run -p daemon --all-features --locked \
    --test bounds_census_wire --success-output final
```

The commits of the branch, in order: the first runs (`856b3d6ce6`), the counts of the data root (`a34beef33f`), the
prototype's first two rules (`039e72244e`), the seed collector and capture's bounds (`30a81a447e`), the wire test and
the record of deleted sessions (`86a03f0101`), the prototype's third rule with the run of a series that applies
(`abc1a330ba`), the prototype's last form, in which two routes that the daemon serves under two readers meet as on
the default branch (`d27995ee2d`), the run behind a restart of the daemon (`da52fc65d1`), the first-page rule between
two served routes as on the default branch (`16e87820d3`), and these files.

`runs/run-census-default-branch.txt` ends with the two tests that the prototype holds and the default branch fails,
with their words; 46 of the 46 `BOUND` lines of the run at `a34beef33f` stand unchanged in it.
`runs/run-two-served-routes-at-abc1a330ba.txt` holds the run that the first clause of `039e72244e` fails, and
`runs/prototype-served-routes.patch` the lines that take that change out.
