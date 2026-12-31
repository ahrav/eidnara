# Outside seat h458: the records

This directory is the evidence of one outside seat of the campaign eid-1 (lens explore, word fields, the source's
statement O2.1), taken on 31 December 2026 on an x86_64 Linux host at the default branch's `d515c65a30`. It is no
part of the product and lands nowhere: the branch that holds it is the seat's own,
`eid-outside/eid-1/outside-h458-fields`, and opens no pull request.

What the seat did: it read the store's history as a database reads a replication position. A host that keeps a key
and a revision is promised their meaning "within one store"; the seat put a copy of a store back, wrote it again,
and asked which check tells that store from a continued one: the store's id and commit position, the same with the
transaction id at that position, or a digest chained over the commit log's transaction ids.

| File | Holds |
| --- | --- |
| `requests/` | the seat's requests to the lead as they stood when the branch was pushed |
| `runs.log` | every scenario: the statements sent, each answer whole, the three checks; `$S` is the scratch directory |
| `gw.sh` | one gateway, one Bind, then Reads and Finds under its handle |
| `lib.sh`, `env.sh` | the seeding statements, the copy of `context` and its return, the kept pairs, the checks |
| `envr.sh`, `bindtime.sh` | the release build's data root, and the time of thirty bound Binds |
| `cost.out` | the three runs of `store_position_cost` at 1,000 to 1,000,000 commits |

The prototype is `crates/kernel/examples/store_position.rs` (read-only; no schema change), and the timing harness
of its cost is `crates/kernel/examples/store_position_cost.rs`; no check runs either.
