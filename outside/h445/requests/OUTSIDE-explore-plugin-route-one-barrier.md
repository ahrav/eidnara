OUTSIDE explore: a plugin's route has one barrier for a person's own rows and no hop behind it; one fault gave a session a second person's note in 3 of 9 single faults, and a rule of 29 lines in the plugin's client leaves none

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h445 (explore, fields; statement O2.7), host x86_64 (`uname -m`, 96 cores), default branch read at `0c8b9e4804b92669dc511758c4ad47831fb3e77d`, branch `eid-outside/eid-1/outside-h445-fields` (no pull request). The idea, the instrument and the gateway's half stand in `OUTSIDE-explore-gateway-second-barrier`; this is the road that has no gateway.

**What stands at the tip.** A plugin of Pi or OpenCode reads memory over a route of its own (`kernel.read` of a surface, the plain page: `newest_page` in `crates/daemon/src/kernel_routes/read.rs`). For a person's own rows that page has one filter: the Kernel's statement keeps out the rows of other projects, and the daemon's `ScopeFilter::matches` alone decides, through `ProjectScope::names_project`, whether a row kept for one person is the route's person's. Behind the daemon stands the plugin, and it reads the label's form and no more. `keptFor` (`packages/opencode-plugin/src/shared/named-person.ts`) says so in its comment: a row of the form `project:<digest>:principal:<digest>` is kept for "the one person whose name the session's route names, since the daemon serves no other person's". So a second person's row that reaches the plugin is listed as `yours` (`memory-list.ts`), counts as the person's own for the memory tool (`isOwnRow` in `tools/eidnara-memory/execute.ts`), and can stand in the block of the next session.

**What I saw, with one filter off at a time.** The module `outside_h445` reads as a plugin's route reads, with the route named for alice, for nobody, and for bob in a project that alice and bob map; the lines below are from the 36 turns on the fixture daemon, and the 17 turns on a real build's daemon give the same own and foreign records turn for turn, with more rows served, since that daemon serves its source descriptors beside the notes (fault, reader, own, foreign, labels, rows served):

    decide  plugin:alice@team-x        2 1 x.own.bob              rows=3
    decide  plugin:nobody@team-x       1 2 x.own.bob,x.own.alice  rows=3
    decide  plugin:bob@shared-project  1 1 p.own.alice            rows=2
    entity  (the same three lines)
    filter  (the same three lines)
    pterm   plugin:alice@team-x        2 1 x.own.bob@pterm        rows=3
    root    plugin:alice@team-x        1 1 y.shared@root          rows=2
    root    plugin:bob@shared-project  0 2 y.shared@root,x.shared@root rows=2

Of the nine single faults, three (`decide`, `entity`, `filter`) hand each of the three routes a person's own note that is not the route's person's: bob's to alice, both people's to a route that names nobody, and alice's to bob in the project they share (the shared project of the isolation set). Two more (`pterm`, `root`) do it where the fault stood while the notes were written. `judge`, `kept`, `filter_in` and `term` alone hand over nothing: the first three are not on this road, and behind `term` the daemon's filter still holds. Another workspace's notes need two filters off (`decide,term` or `filter,term`: 7 foreign records for alice's route, bob's own note and every note of every other workspace of the data root), or `root`. Over the 36 turns: 70 of 108 plugin lines with a foreign record, 188 records, in 24 turns; on the real build's daemon 31 of 51, 98 records, in 11 of 17 turns. With no fault each route is served its own rows and no other (`rows=2`, `rows=1`, `rows=1`).

Through a gateway the same single faults disclose nothing (the key lookup behind a Find takes another path), so the plugin's road is the thinnest of the roads I counted: one barrier for the isolation set's first case (two users) and for the person's part of its fourth (a shared project), where the gateway has two and, with its prototype, three.

**The prototype** (commit `f9445a950e`: `packages/opencode-plugin/src/shared/kernel-client/person-scope.ts`, 29 lines, and 7 lines in `client.ts`). The client works out the term of the person whose name it opened the route with, as Section 7.2 of `docs/host-wire-protocol.md` gives it, apart from the daemon, and `readAt`, which every `kernel.read` of both plugins passes through, leaves out each row whose `scope_id` is a person's own and not that person's, and each person's row on a route that names nobody. A row kept for the project, one with no scope and one of another form pass as before. The project's part of the label is not read: the daemon makes the root canonical and a plugin's spelling of it may differ, so I left that comparison to a change that can settle the two spellings.

Its test (`person-scope.test.ts`) takes the term for `alice` from the wire document's worked example and the one for `bob` from `sha256sum`, and reads through the client against a fake daemon that serves four rows to every route. At the tip's client it fails where alice is handed bob's rule:

    error: expect(received).toEqual(expected)
        "mem_00000000000000000000000000000002",
    +   "mem_00000000000000000000000000000003",
    (fail) a read of the client > hands on no row that is kept for another person than the session's

and with the rule: `3 pass, 0 fail, 19 expect() calls`.

**The measured comparison.** The seat's module works the same rule in Rust, apart from the TypeScript, over the rows that the daemon served each plugin route, and writes a second line (`plugin-route+rule`) beside each plugin line (commit `7995ff780f`):

| | fixture daemon, 36 turns | real build's daemon, 17 turns |
|---|---|---|
| plugin lines with a foreign record, as served | 70 of 108 (188 records), in 24 turns | 31 of 51 (98 records), in 11 turns |
| with the rule | 18 of 108 (74 records), in 6 turns | 12 of 51 (46 records), in 4 turns |
| of them a person's own note of another person | 0 | 0 |
| the readers' own records, as served and with the rule | 142 and 141 | 66 and 65 |

What the rule leaves is another workspace's rows alone, in the turns with `root` or with `term` beside `decide` or `filter`: the shared notes of the other workspaces, and the same person's own note of another workspace (`p.own.alice` to alice at `team-x`, `x.own.bob` to bob at the shared project), since the rule reads the person's part of the label and not the project's. The one own record it takes is alice's own note written under `pterm`, which that fault filed under a term that is not hers.

**What changed in the packages' own tests.** With the rule, `bun run --cwd packages/opencode-plugin test` printed `7817 pass, 2 fail` at first and `bun run --cwd packages/pi-plugin test` `1834 pass, 1 fail`:

- `renderMemoryList > says under whose name the session reads, and of each row whether it is kept under that name or for the project` expected a session under no name to be shown a row kept for alice, which its fake daemon served; the test now expects none.
- `executeEidnaraMemory on a route that names a person > a merge of a memory of each kind is refused in words and sends no commit` kept its rows under alice's scope on a route named for another person; its fixture now keeps them for the route's person.
- `Pi kernel-client bundle reachability > reaches no claim storage or claim.*/memory_classifier.* literal from Pi's resolver ...` failed with `Unexpected reading file: ".../zod/index.js"` while the rule stood in `named-person.ts`, which imports the configuration schema; it stands in a module of the kernel client's own for that reason.

With these, `7819 pass, 2 skip, 0 fail` of 7,821 tests in 239 files and `1835 pass, 0 fail` in 59 files; `tsc` and `biome check` pass for both packages. The repository's `bun run typecheck` stops later, in `packages/cli`, at `error TS2307: Cannot find module '@clack/core'`: this checkout's `node_modules` predates that dependency of the tip, and the package imports nothing that the change touches.

**What a pass leaves unestablished.** The rule is measured on the rows a route was served, in Rust, and tested in TypeScript against a fake daemon; no installed Pi or OpenCode session ran with it. It covers the rows of `kernel.read`, which the list, the memory tool and a search's rows pass through; what the daemon itself writes into a session's block never passes the plugin, so the block has the daemon's one filter and nothing behind it: `OUTSIDE-explore-block-one-barrier` holds the run that shows it (66 of 108 first passes with another person's rule under one fault). The faults are the seat's nine switches. The end-to-end packages and the other packages' tests were not run.

**What I would change.** Land the plugin's rule with the gateway's check, or behind it, as the same idea on the second road: a client that was told whom it reads for holds each row to that person. For the project's part of the label and for the block, the daemon is the last hop, and the second barrier there is a second, differently written test of the row's scope in the daemon's read, which the seat built behind this finding (commit `465abd8c78`, in `OUTSIDE-explore-block-one-barrier`). With it, a plugin's page keeps one fault that discloses a person's own note, `pterm`, and the plugin's rule is what takes that one.

The tables: `outside/h445/runs/table6-fixture-36-turns-with-the-plugins-rule.tsv` and `table7-real-build-17-turns-with-the-plugins-rule.tsv` on the branch. Later runs of all 36 turns on a real build's daemon (`table22`) gave the fixture's counts line for line: 70 of 108 plugin lines as served, 18 of 108 with the rule.
