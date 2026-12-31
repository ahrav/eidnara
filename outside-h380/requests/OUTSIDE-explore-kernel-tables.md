OUTSIDE explore: eleven of the Kernel's 42 tables have no writer in the shipped binary

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h380 (explore, system), statement O3.1, host x86_64, default branch at `7230f25668`, binary sha256 `e3a0c586…a589`. A count that follows from the linker census (`OUTSIDE-explore-linker-census.md`) and that no ticket takes: for each table of `crates/kernel/src/schema.rs`, the functions of `crates/kernel/src` that insert into it outside test modules, and whether the binary holds one of them.

**The run.** The 42 tables are the `CREATE TABLE` names of `schema.rs`. The writers are every `INSERT` or `REPLACE ... INTO <table>` in `crates/kernel/src` outside `#[cfg(test)]` modules, each with its enclosing function (50 statements; no statement builds a table's name at run time, and the schema itself inserts into `kernel_format_marker` and `writer_fence` alone). A table is written by the binary where the function list of `nm --defined-only -C target/debug/eidnara-host` holds one of its writers. The lists stand in `~/research/outside/kernel-tables/`.

**What I saw.** 31 tables have a writer in the binary. Eleven have none:

| Table | Writer in the source | In the binary |
| --- | --- | --- |
| `artifact_purge_tombstones` | `delete_artifact_inner` (`crates/kernel/src/cas/deletion.rs:447`) | not linked |
| `deletion_backfill_barriers` | `upsert_barrier` (`deletion.rs:1018`) | not linked |
| `deletion_backfill_barrier_consumers` | `upsert_barrier` (`deletion.rs:1044`) | not linked |
| `outbox_publication` | `mark_outbox_published_through` (`crates/kernel/src/outbox.rs:556`) | not linked |
| `candidate_scores` | none; 1 `INSERT` in the tests | |
| `entities` | none; 2 in the tests | |
| `entity_aliases` | none; 3 in the tests | |
| `predicate_schemas` | none; 3 in the tests | |
| `relation_registry` | none; 2 in the tests | |
| `asserted_edges` | none, in source or tests | |
| `propositions` | none, in source or tests | |

The first three are the tables of the deletion that `OUTSIDE-explore-unshipped-ends.md` names, and the schema guards them with eight triggers (four on the tombstones, three on the barriers, one on their consumers). `outbox_publication` has a reader in the binary (`published_watermark`, `outbox.rs:871`), which finds no row. `propositions` is read once (`crates/kernel/src/slice/write.rs:1214`, `require_optional_live`): a decision that names a proposition must name a live one, and since none can be written, a write that names one is refused and every decision in a store of this build holds `proposition_id` as NULL; the wire's `insert_decision` still carries the member (`crates/daemon/src/kernel_routes/commit.rs:356`).

**What it means for O3.1.** The record that the Kernel keeps of a deletion by bytes (`artifact_purge_tombstones`), and its proof that each consumer passed that deletion (the two barrier tables), stay empty in every store that this build writes; what the README and the operations document say of "purge tombstones" (a restore "is refused before anything is displaced when the backup lacks a purge this store committed", `docs/memory-reviewer-operations.md:334`) holds of no store that the product wrote.

**What I would change.** Nothing in the schema: the baseline is fixed, and a store of another baseline is refused (`docs/memory-reviewer-operations.md`, "Nothing migrates a family to another baseline"). The count is a fact for the rulings on the unshipped parts: a table with no writer costs an empty B-tree page and its triggers, and it says at a glance which of the Kernel's designs the product has not taken up. If the memory store's declaration of row ends (`row_ends.rs`) is ever extended to the Kernel's tables, these eleven are its first rows: "no writer in the product".

**Limits.** Writers are found by the text of the statements and the nearest `fn` above them; a table that only an `UPDATE` touches would count as unwritten, and I found none such among the eleven. No store that the product wrote was opened to count rows: the claim is that the binary holds no code that inserts them. One debug build.
