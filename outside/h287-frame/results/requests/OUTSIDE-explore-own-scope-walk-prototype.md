OUTSIDE explore: a prototype for one operation: a version 2 Find reads its principal's own scope by that scope's rows; beside 9,986 records of a neighbour 4.3 ms becomes 0.95 ms, with every answer equal

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

This is the idea with its prototype and its measured comparison.

Seat h287 (explore, system), host x86_64. Tip = default branch at 205b64e83; prototype = the tip with the commits fc475a517, c72003e2e and 4794b10c9 of the branch `eid-outside/eid-1/outside-h287-system` ("Prototype: a matching walk reads two admitted scopes by their own rows"; `crates/kernel/src/admission.rs` 197 lines added and 18 taken out, comments among them; `crates/kernel/tests/kernel_matching.rs` 6 assertions with their comments and one test's store), both release builds, measured on the same snapshots of the frame walk (finding `OUTSIDE-explore-neighbour-time`).

The cause. `matching_decisions_within_budget` (`crates/kernel/src/admission.rs`) reads the decisions of exactly one admitted scope through the scope index (`walk_one_scope`) and any other number through the commit index (`walk_commits`), where, as its own comment says, the walk "passes over each decision of another scope": every decision of the store. A route that names a principal admits two scopes as soon as that principal holds one record of its own (the workspace's scope and `project:<digest>:principal:<digest>`), so each version 2 Find of such a principal walks the whole store. The tests pin that form on purpose (`a_principals_scope_leaves_the_other_readers_walks_to_one_scope`: "Its principal reads two scopes, by the commits"); what was not measured is what it costs beside other workspaces. On one daemon over the root with A's 9,986 records: version 2 as `pat` (one own record) 4.50 ms a Find, as `sam` or `quinn` (none) 0.83 and 0.85 ms, version 1 as `pat` 0.83 ms (`results/f2-v2-principal.txt`).

The prototype. `walk_scopes` reads up to two admitted scopes through the scope index, one statement a scope, and takes the row of the highest rowid next, so it meets the rows in the order in which `walk_one_scope` would meet them were they one scope's; the checks for a row out of the order of the commits, and the fall back to the commit index, are `walk_one_scope`'s. One scope still takes `walk_one_scope`; three or more still take the commit index.

The measured comparison, B's fifty questions (median of a Find over the fifty, each the median of three passes; `results/prototype-times.txt`):

| state of the root (tip's snapshots) | tip: Find v2 as pat, ms | prototype | tip: v2 by the unmapped id | prototype | Find v1 as sam, tip and prototype |
| --- | --- | --- | --- | --- | --- |
| B alone, three askings each | 0.80, 0.79, 0.77 | 0.83, 0.89, 0.85 | 0.66, 0.72, 0.71 | 0.74, 0.74, 0.75 | 0.73 to 0.81 and 0.78 |
| A holds 2,496 records | 1.66, 1.66 | 0.91 | 1.51, 1.50 | 0.77 | 0.81 to 0.84 and 0.81 |
| A holds 9,986 records | 4.23, 4.41 (and 4.40, 4.26) | 0.93, 0.96 | 4.06, 4.29 | 0.81, 0.77 | 0.80 to 0.89 and 0.83 to 0.92 |
| A deleted | 1.22, 1.25 | 0.96 | 1.12, 1.10 | 0.77 | 0.80 to 0.83 and 0.81 |

So the cost of a neighbour's records leaves the version 2 Find (0.83 to 0.96 ms from B alone to 9,986 records), and what stays is a fixed 0.06 ms that the prototype adds for B alone (0.83 to 0.89 ms against 0.77 to 0.80 ms: two statements and three lookups where a walk of 33 rows was cheaper); the lines cross near 200 decisions of other scopes. What every turn of the plugins pays is not touched by this (a Pi turn with a search still takes 301 ms beside A's records).

That the answers are the same:
- B's ten answer files are byte-equal to the idle asking in eight askings of the prototype (B alone three times, beside 2,496 records once and beside 9,986 twice, behind A's delete, the baseline `b1`), and at `o1-08-delete` they differ in the same two files as the tip's.
- A differential on a root made for it (`diffprobe.sh`, snapshot `d0`: B with 30 further shared records, 30 of pat's own of which one is corrected and one retired, and 10 of quinn's own, written in turn): sixty queries, each Find with its Reads, as pat, quinn and sam under version 2 and as pat under version 1, each with the default bound and with `--scan-bound 16` and `5`: 12 of 12 files equal between tip and prototype, 4,796 lines, 14 to 18 Finds a file cut by `scan_bound` in the bounded ones (`results/prototype-differential.txt`).
- `cargo test -p kernel --test kernel_matching`: 26 passed, once six assertions on the walk's form (`by_scope`) name the new form and the test of the commit walk's pass-over has a third scope of the project, which keeps it on the commit walk and holds the bound of two; every assertion on candidates, cuts, handed payloads and errors stands as written, so the cases that walk a second scope now hold the merged walk to their expected lists. `cargo test -p kernel --lib`: 204 passed. `cargo test -p daemon --test kernel_routes`: 172 passed. `cargo test -p daemon --test portable_gateway`: 344 passed. `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, `cargo fmt -p kernel -- --check` and `RUSTDOCFLAGS="-D warnings" cargo doc -p kernel --no-deps --all-features --locked`: clean.

What a pass leaves unestablished, and why this is a prototype: I ran four test targets, not the workspace's suite or the TypeScript checks; the statement of `walk_scopes` has read the first row's short payload before a scope whose terms do not load is judged (`walk_one_scope` runs twice to avoid that); the bound of two is the present case (a workspace and a principal), and a route with more scopes walks the commits as before; one host, two sizes, two or three askings a state.
