# Outside seat h458: the records

This directory is the evidence of one outside seat of the campaign eid-1 (lens explore, word fields, the source's
statement O2.1), taken on 31 December 2026 on an x86_64 Linux host at the default branch's `d515c65a30`. It is no
part of the product and lands nowhere: the branch that holds it is the seat's own,
`eid-outside/eid-1/outside-h458-fields`, and opens no pull request.

What the seat did: it read the store's history as a database reads a replication position. A host that keeps a key
and a revision is promised their meaning "within one store"; the seat put a copy of a store back, wrote it again,
and asked which check tells that store from a continued one: the store's id and commit position, the same with the
transaction id at that position, or a digest chained over the commit log's transaction ids. It then built the
chain into the Kernel, the daemon's `kernel.project.show`, the gateway's line of a bound Bind and
`eidnara-host workspace show`, and measured what a Bind pays.

| File | Holds |
| --- | --- |
| `requests/` | the seat's requests to the lead as they stood when the branch was pushed |
| `runs.log` | every scenario: the statements sent, each answer whole, the three checks, the prototype's lines; `$S` is the scratch directory |
| `gw.sh` | one gateway, one Bind, then Reads and Finds under its handle |
| `lib.sh`, `env.sh` | the seeding statements, the copy of `context` and its return, the kept pairs, the checks (the tip's debug build) |
| `libp.sh`, `envp.sh` | the same on the prototype's debug build, with the bound line and the kept position |
| `envr.sh`, `bindtime.sh`, `measure.sh` | the two release builds on one data root, and the time of thirty bound Binds a set |
| `measure-kr.out`, `measure-kr3.out`, `measure-kr5.out`, `measure-final.out` | a Bind's time on the tip's and the prototype's release build at about 10, 1,000 and 100,000 commits (the store's position alone) |
| `measure-own.out`, `measure-reader.out` | the same with the workspace's own position beside the store's, also on the root of 10,000 and 10 memories: the project's whole set of scopes, then the reader's own |
| `cost.out` | the three runs of `store_position_cost` at 1,000 to 1,000,000 commits |
| `seedbig.sh`, `scoped-cost.out` | a release root of 10,000 and 10 memories in two workspaces, and the time of one workspace's chain on it |

The standalone reader is `crates/kernel/examples/store_position.rs` (read-only), and the timing harness of its cost
is `crates/kernel/examples/store_position_cost.rs`; no check runs either. The prototype in the product is
`crates/kernel/src/position.rs` with its test `crates/kernel/tests/kernel_store_position.rs`, and the lines marked
"Prototype of the outside seat h458" in `crates/daemon/src/kernel_routes/show.rs`,
`crates/daemon/src/bin/eidnara-host.rs` and `crates/portable-gateway/src/` (`route.rs`, `lib.rs`, `serve.rs`,
`show.rs`). Sixteen tests of the daemon fail on this branch by the prototype: fourteen of
`crates/daemon/tests/workspace_lifecycle` that hold `workspace show` to its exact members, and two of
`crates/daemon/tests/portable_gateway` that hold the gateway to no request beside the ones they name; the
request `OUTSIDE-explore-position-prototype` lists them. `portable_isolation` passes.
