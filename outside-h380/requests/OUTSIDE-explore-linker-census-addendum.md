OUTSIDE explore: addendum to the linker census: the whole modules that the shipped binary does not hold, and two checks of the method

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h380 (explore, system), statement O3.1, host x86_64, default branch at `7230f25668`, binary sha256 `e3a0c586…a589`. It adds to `OUTSIDE-explore-linker-census.md`, which the lead took as it stood at 23:41 UTC.

**The modules.** Of all modules of the five large crates with six or more own functions, eight have four fifths or more of them outside the binary (own functions, and those not linked; lines of the module's source):

| Module | Own functions | Not linked | Lines | What it is, in its own words |
| --- | --- | --- | --- | --- |
| `kernel::applicability` | 207 | 197 | 7,192 | "Applicability engine: resolves anchors and scopes against a live checkout." |
| `daemon::packing` | 83 | 83 | 1,764 | "Required occurrences complete before optional work, under an integer `ClaudeTokens` budget." |
| `daemon::vector_generation` | 48 | 46 | 1,425 | "Builds one immutable vector generation from the original rows a projection holds" |
| `daemon::vector_composition` | 29 | 29 | 795 | "Publishes and recovers one complete vector composition" |
| `retrieval::packing` | 18 | 18 | 866 | (the daemon's packing rests on it; its one generic function, `skip_and_continue`, is in the binary through `m0_compose.rs:15`) |
| `daemon::git_reconcile` | 12 | 11 | 497 | "One reconciliation episode over one repository's retained commit sources" |
| `daemon::vector_compaction` | 8 | 8 | 395 | "Compacts a composition's frozen prefix into one new base" |
| `daemon::vector_current` | 6 | 6 | 174 | "The current-generation owner: one verified view of the selected vector composition" |

The two that `vector_generation` has in the binary are `sha256_hex`, which the history summarizer borrows (`history_summarizer.rs:253`), and `check_identity`; the one of `git_reconcile` is `identity_field`, which source capture and the verifier borrow. Together 13,108 lines of source that no run of the daemon reaches. For O3.1 the first and the sixth matter (`OUTSIDE-explore-capture-anchor.md`, `OUTSIDE-explore-unshipped-ends.md`); the vector modules and the packing belong to the earlier retrieval program, whose open tickets name them (#617, "RP2.5 U4: Read complete vector views under physical lifetime pins", last changed on 15 September; #657 speaks of "the existing RP2.7 route and RP2.8 packing/handoff path"). I name them so that the count of the census is not read as scattered helpers: most of what the binary lacks is eight whole parts.

**Two more checks of the method.**

1. *What only a release build compiles.* The binary's source has three items under `#[cfg(not(debug_assertions))]` (`crates/daemon/src/bin/eidnara-host.rs:114`, `:125`, `:162`); each returns a constant. One branch under `if !cfg!(debug_assertions)` (`:3025`) refuses a payload directory without its digest. None calls into the parts named here, so the debug build's symbol table does not hide a road that the release build has.
2. *The names in the documents.* I looked up every backticked `Type::function` of the README and of seven documents under `docs/` in the census's lists: eleven name a function that the rlibs define and the binary does not hold (four in `docs/evaluator.md`, four in `docs/payload-pool-protocol.md`, two in `docs/memory-reviewer-operations.md`, one in `docs/compression-fidelity.md`). Of the two in the operations document, `KernelStore::backup` is the one that its section 5 calls a library operation, and `KernelStore::outbox_lag_excluding` has its sibling `outbox_lag_excluding_within_budget` in the binary. So this scan found no sentence that a run contradicts; a generic function such as `KernelStore::restore` shows in no rlib's list and is missed by it.

**Limits.** As the census: one debug build, one host; "not linked" says that the daemon cannot reach a function and nothing of what it does reach.
