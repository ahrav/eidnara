# Outside seat h292 (use, ergonomics): one question, six shelves

This directory stands on the seat's own branch alone, for no pull request. It holds the programs and the small records
behind the requests `OUTSIDE-use-*` of 29 December 2026. The prototype is the commit before it on this branch,
`crates/portable-conformance/examples/shelves_client.rs`.

The runs: a release build of `main` at `64398ec5b` with its production payload (`bun run payload:release`), on x86_64
Linux, daemons under data roots of the seat's own, made-up text, no model. The plugin runs use the repository's e2e
harness and its scripted provider.

| File | What it is |
| --- | --- |
| `world.ts` | the thirty statements in six shelves, the three people with what each may read, the ten questions with the statements that answer each |
| `gw.ts` | a host written from `docs/portable-contract.md`: one gateway driven line by line, every line both ways into a transcript with the handle taken out |
| `seed-world.ts`, `seed-world2.ts`, `seed-world3.ts`, `seed-A.log`, `keys-A.json` | the seeding in round-robin order (and, for the control root `D`, in the reversed order), with the keys it printed |
| `ask.ts` | one person asks the ten questions, one Find each, and reads each result; `runs/<run>.json` and `runs/<run>.transcript` |
| `table.ts`, `table2.ts`, `table3.ts`, `table-1.md` | the table of question by person and the counts |
| `table-roads.ts`, `table-roads.md` | the same ten questions by road |
| `pairs.ts`, `runs/pairs.out` | pairs in which a person's own statement stands ahead of a wider one, in both orders of writing |
| `probe-abc.ts` | A: the newest statement stands first across sources; B: a person's own record behind an alias; C: the organization's rule served under the alias `team` |
| `probe-d.ts` | the task is over: `end`, a colleague's gateway, a new gateway, a version 1 binding, an expiring REJECTED_APPROACH, retirement |
| `probe-g.ts` | the label by `source_kind`; `applies_to` in a seeding statement; the organization's rules as `host_records`; 17 sources; the shared shelf copied into a second root |
| `probe-h.ts` | eight mistakes of wiring with each answer and log line; a correction by another person |
| `probe-i.ts` | the shared shelf kept in two roots, after a correction in one |
| `probe-j.ts` | which shelf a short deadline cuts, by the order of `sources` |
| `probe-w.ts` | the contract's `write` on this build |
| `tools.ts`, `tools-list.sh` | the tool mode: a launch that lists aliases; one server a shelf; two servers' listings compared |
| `plugin/plugin-road.test.ts`, `plugin/plugin-road-2.test.ts` | the ten questions through Pi (two people) and OpenCode, run with `bun test` from `packages/e2e-tests` |
| `env.sh` | the launcher's environment for each data root |
| `runs/` | the output of each program, the JSON of the table's runs, and six transcripts |

The programs name the seat's scratch directory and the checkout by their whole paths (`gw.ts`, `env.sh`); set them at
their head to run elsewhere. Each data root needs a daemon of the build under test and the seeding marker.
