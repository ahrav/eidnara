OUTSIDE explore: the shared cases as programs with equal variants, a lane that needs no expectation of its own

## What I need

Nothing. This is an outside seat's finding for the lead: an idea with its measured comparison.

## What I have

Seat h392 (explore, fields; for the source's statement O4.4), 03:40 UTC on 31 December; host x86_64 (`uname -m`), 96 CPUs; default branch at `74b2e19ffc`; branch `eid-outside/eid-1/outside-h392-fields` at `e7f4618135`. The tables are `OUTSIDE-explore-table-1` and `OUTSIDE-explore-table-2`.

**The idea, from compiler testing.** A case file is a program in a small language, the suite its interpreter, the scripted provider and the real build its two machines. A compiler's tester does not only write programs with expected outputs: it makes, of one program, variants that must mean the same, and holds the compiler to answering alike (equivalence modulo inputs; the alpha-renaming of a language's bound names; the trace equivalence of a model checker's partial-order reduction; the frame rule of separation logic; a specification's invariance under stuttering). A case file fixes many choices that the contract does not weigh: its own names, the order of two independent neighbouring steps, what stands in a workspace that no step binds, whether a read-only call is sent once or twice, whether a gateway is bound again or the store restarted between two calls, the order of a list, the spaces of a query. Each such choice gives a variant, and the oracle needs no expectation of mine: a variant's result must equal its original's on the same provider. The variants are made from the files at each run, so a new file is covered with no line an author writes.

**What stands on the branch.** `crates/portable-conformance/tests/outside_h392/` (1,120 lines of test support) makes the variants of a `Case` under 27 kinds of change (table 1 names each with the contract's sentence behind it); 327 lines more drive whole directories in rounds and keep the records. `outside_h392_lane.rs` is the lane: the eleven shared-case files and every variant of each, in one run a directory, each variant held to its original's result. It runs with the crate's tests.

**For the statement: every result held.** On the two directories as they stand, 123 files, the generator made 2,438 and 2,834 variants that the loader takes. Run on eight providers (table 1), 20,296 variant runs, 17,611 of cases that the provider passes, 7,463 of those on a real build: the pinned build of release 1, the build of the commit on both directories, and the build behind the contract crate's client. No result turned on any real build, through the client, or on the release's scripted provider. That includes a restart of the store ahead of each Find and Read in turn (337 and 94 variants), each gateway bound again ahead of each of its calls (331 and 94), a neighbour workspace that holds the case's own bytes (143 and 169), names of which each opens the next, and each directory in the opposite order of its cases. The 74 base runs of each of three real cells, and the 24 through the client, gave one list of results each. One result turned, on the scripted provider that serves `write`, and it is a fault of the suite's run (`OUTSIDE-explore-equal-find-loses-the-count`, with a prototype of its repair). So what I expected of a real build did not come: I had bet on a file whose result turns under a renaming or a swap, and found none.

**Against the files as written: what they pass that a variant fails.** The comparison is on planted defects (table 2). Of the tree's own twelve (`portable_gateway/planted.rs`) the files as written show all twelve and the variants add none. Of ten more that I planted over the scripted provider, each of a class that one change aims at and each written before a run:

| | defects shown, of ten |
|---|---|
| the six shared-case files of `fixtures` as written | 0 |
| the same six with their variants | 7 |
| the five shared-case files of `fixtures-version-2` as written | 3 |
| the same five with their variants | 8 |
| all eleven shared-case files as written / with their variants | 3 / 9 |
| all 51 files of `fixtures` as written / with their variants | 6 / 10 |
| all 72 files of `fixtures-version-2` as written / with their variants | 7 / 10 |

The tenth that the shared-case files miss with their variants (a ranking by the count of a word in the query) breaks no sentence of the contract. The classes that the files as written pass, and four small files that close them for a provider that runs the files and no lane, are `OUTSIDE-explore-four-case-files`.

**What it costs** (table 2, part D). On the scripted provider the lane runs 294 variants of the release's six shared-case files in 0.97 s and 243 of version 2's five in 1.04 s, 4.2 s for the test with the making of the variants. On a real build of the commit, one daemon a directory: 537 variants in 276 s with every place of a swap, a rebind and a restart, or 391 variants in 172 s with the first place alone (one run each, this host, debug build). The fixed files of the release's directory run in 13 s there.

**What I would change.**

1. Take the lane on the scripted provider into the crate's tests as it stands on the branch (`each_shared_case_keeps_its_result_under_every_change_that_the_contract_does_not_weigh`): 4 s, no daemon, no expectation to maintain, and it holds each shared-case file that a ticket adds from its first commit. If 1,120 lines are too many for what they hold, the seven changes that showed a planted defect on a shared-case file are about half of them: the nested renaming of workspaces, the twin, the order of a Bind's lists, the query's spaces, the stutter held equal, the rebind and the swap.
2. Run the lane's twin on a real build where the campaign runs its long lanes and not in each pull request: `H392_LANE=one-place cargo test --locked -p daemon --test portable_build outside_h392::h392_each_shared_case` (3 minutes). It is the one place where a restart ahead of every call of every shared case is held on the build that ships.
3. A joint result could say that the run was of variants too, as one more member (the count of variants and of those that turned), so that "both ran the shared cases" also says under how many spellings.

**Limits.** A variant carries its file's expectations, renamed, and nothing more: a file that states no order holds none under any change, and the lane sees no defect that every spelling of a file passes. The ten defects are mine and aimed. The measurement is one host, debug builds, one run of record beside the staged runs; the real build is the lane's (development payload, test seeder), not a shipped archive. A change is "not weighed" by my reading of the contract's sentences, which table 1 quotes; two changes (a word twice, the words turned) rest on the suite's own ranking rule. I did not run variants through the tool mode or a client that is a program, and I made no variant that joins two cases into one or sends two gateways' calls at the same instant, which the trace reading also asks for (h313 and h320 took calls at once from another side).
