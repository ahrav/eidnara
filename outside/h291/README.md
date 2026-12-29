# Outside seat h291 (explore, fields): the pointer that holds nothing

For no pull request. This directory keeps the seat's requests to the campaign's lead as they were filed
(`requests/`) and the logs of its runs (`records/`), so that they outlive the seat's host. The bet was dealt for the
source's statement O3.2: a reference-only source leaves identifiers and permitted metadata alone in the store, and the
host rechecks access and fetches the current revision when needed.

The measurements are the five tests of `crates/daemon/tests/outside_h291_roads.rs`, on a debug build of this branch
(cut from the default branch's tip `64398ec5b`, x86_64). Each line they print starts with `h291`:

    cargo test --locked -p daemon --test outside_h291_roads -- --nocapture --test-threads 1

| Test | What it prints | Request |
| --- | --- | --- |
| `the_roads_of_the_tip_by_what_they_store` | twenty documents handed over by identifier and metadata on eleven roads, and where each marker stands under the data root in three encodings | `OUTSIDE-explore-table-roads.md` |
| `a_reference_source_and_a_host_that_rechecks` | the prototype's cases by what a reader was given, the scan, the ranking over metadata alone, the tool mode's reply | `OUTSIDE-explore-table-cases.md` and the findings |
| `a_lease_bounds_how_long_a_find_names_what_the_host_no_longer_shows` | a gateway with a lease against one without, over one index | `OUTSIDE-explore-lease-on-a-reference.md` |
| `the_hosts_revision_orders_the_writes_of_a_reference_where_receipts_do_not` | one sequence of writes with late lines, under receipts and under the order by revision | `OUTSIDE-explore-late-refer-rolls-back.md` |

The prototype is behind three launch variables of `eidnara-host gateway` and changes nothing without them:
`EIDNARA_PROTOTYPE_HOST_REFERENCES=1` (the source `host_references`, the form `refer`, the report `stale`, the label
`reference`), `EIDNARA_PROTOTYPE_REFERENCE_LEASE_MS` (a lease on each reference) and
`EIDNARA_PROTOTYPE_REFERENCE_ORDER=revision` (the host's revision orders the writes, and no receipt is kept). Its
index is the outside seat h224's (`crates/portable-gateway/src/references.rs`), reused.

Start with `requests/OUTSIDE-explore-result.md` and `requests/OUTSIDE-explore-smallest-ticket.md`.
The fifth test, `a_reference_under_a_binding_made_while_memory_is_off`, lays a project whose own file turns memory
off beside one with no such file, and prints what a `refer` and a Find of the references answer under each
(`OUTSIDE-explore-smallest-ticket.md`, point 9).
