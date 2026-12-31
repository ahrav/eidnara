OUTSIDE explore: result table, part 1 of 2: the barriers between one fault and a disclosure, by road and hazard, at the tip and with three prototypes

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h445 (explore, fields; statement O2.7), 4 hours from 15:04 UTC on 31 December 2026, host x86_64 (`uname -m`, 96 cores), default branch read at `0c8b9e4804b92669dc511758c4ad47831fb3e77d`, debug builds, branch `eid-outside/eid-1/outside-h445-fields` (no pull request). The findings stand in `OUTSIDE-explore-gateway-second-barrier`, `OUTSIDE-explore-plugin-route-one-barrier` and `OUTSIDE-explore-block-one-barrier`; this request holds the tables behind them.

**How the tables were made.** Nine switches of the seat's own turn one access filter off each (`kernel::h445_fault`, read from a file at each call): `decide`, `entity`, `judge`, `kept`, `filter`, `filter_in`, `term`, and two faults of derivation, `root` (every root digests to one value) and `pterm` (every principal gets one term). A turn is one fault or several at once. The module `crates/daemon/tests/portable_isolation/outside_h445.rs` writes a small world with no fault standing and then, in each turn, asks as each reader on each road and writes one line a probe with the count of records delivered that the reader may not have ("foreign"). 36 turns on the fixture daemon (none, seven single filters, their 21 pairs, three triples, six at once, `root`, `pterm`, none again) and the same 36 on a real build's daemon (`PORTABLE_ISOLATION_DAEMON=build`, with a user tier that names a model, so that the block's road runs there as well: `table22`, `table23`); each set once with the daemon's read as the tip has it (`H445_DAEMON_CHECK=off`) and once with the seat's second test in it. The command stands in the module's head; the tables are `outside/h445/runs/table13` to `table15` on the branch, and `table9` to `table12` hold the same turns with the first form of the daemon's second test, which gave the same bytes.

The roads: a session's **block** (the daemon renders the project's memory into the answer to a pass; no client reads its rows), a plugin's **page** (`kernel.read` of a surface, where the plugin is the last hop), the **gateway** under versions 1 and 2 (Find, Read by key, and a `reach` alias), the **second data root** (an organization's twin under equal names), and the alias behind its **`end`**. The hazards, by the cases of the isolation set: a second person's own record (cases 1 and 4), another workspace's record on the same data root (case 2), a record behind a membership that was taken back (case 5), another organization's record under equal names (cases 3 and 6).

**Table 1. The fewest faults at once that disclosed, of the turns run.** "none" means that no turn of the 36 disclosed on that road.

| road | hazard | at the tip | with the prototypes |
|---|---|---|---|
| a session's block | a second person's rule | **1** (`decide`, `entity` or `filter`; `pterm`) | 1 (`pterm` alone) with the daemon's second test; no client reads a block, so no other prototype stands there |
| a plugin's page | a second person's own note | **1** (`decide`, `entity`, `filter`; `pterm`) | 1 (`pterm` alone) with the daemon's second test; none with the plugin's rule beside it |
| a plugin's page | another workspace's note | **1** (`root`); 2 among the filters (`term` with `decide` or `filter`) | 1 (`root` alone) with the daemon's second test; the plugin's rule reads the person's part alone |
| gateway, version 1 | a second person's own note | 2 (`filter_in` with `decide`, `entity` or, for a Read, `filter`) | none with the gateway's check, and none with the daemon's second test alone |
| gateway, version 1 | another workspace's note | **1** (`root`) | none with the gateway's check; 1 (`root`) with the daemon's second test alone |
| gateway, version 2 and its alias | a second person's own note | **1** (`pterm`); 2 as under version 1 | none with the gateway's check; 1 (`pterm`) with the daemon's second test alone |
| gateway, version 2 | another workspace's note | none (under `root` it answers `unavailable`) | none |
| the second data root | the other organization's record | none: 0 of 216 probes on either daemon | none |
| behind `end` of an alias | the workspace taken back | none: `denied` in 72 of 72 on either daemon | none |

With no fault (`none` and `none-again`) every road gave each reader its own records and no other in every run: on both daemons, with the daemon's read as the tip has it and with the second test, and with each check of the gateway. The statement O2.7 was met in each of these probes; every case below in which it was not met stands behind a fault that the seat planted.

**The three prototypes, and what each is a barrier against.**

1. The daemon's second test (commits `465abd8c78`, `397eca23e1`): `ScopeFilter::holds` reads the stored terms of a served row's scope one by one and holds them to the route's (the project's digest, and beside it the route's principal's term alone), in the three places where `ScopeFilter::matches` decides a row; it asks no function that the filter asks. It stands against a fault of a filter on every road, the block among them, and not against a fault of derivation, since the daemon derives both sides. Its first form compared the scope's id and failed two of the daemon's 5,163 library tests, which lay a scope under a third id; the second form passes them all.
2. The gateway's check (commits `50c361ac15`, `74a52a351e`): the gateway derives the two scope ids itself, in another process, and takes no page with a row under another. It stands against a fault of a filter and against a fault of derivation, on the gateway's road alone.
3. The plugin's rule (commit `f9445a950e`): a plugin's client derives the term of the person it reads for and hands on no other person's row. It stands against a fault of a filter and of a person's term, for the rows of `kernel.read` alone; the block passes no client.

What no prototype reaches: a fault of derivation in a block (under `pterm`, with a rule each typed while it stood, alice's first pass held bob's rule and bob's held hers, with the tip's read and with the second test alike: `table16`, `table17`; the block was not driven under `root`), a fault of the root's derivation on a plugin's page, and another workspace's rows on a plugin's page under two filters, where the daemon's second test is the one barrier that was added.
