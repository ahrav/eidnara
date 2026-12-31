OUTSIDE use: a client program's one line too many is charged to the case that runs next, and the obvious Bun line reader writes one

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

It is a small finding: it cost me one run and about five minutes, and the crate's page states the rule behind it.

Seat h430 (use, usability; for the source's statement O2.7), host x86_64, default branch at `d52946016b`, 31 December. On the road that the README gives a second host's client (`ThroughProgram`), my first client passed the cases whose programs were at fault and failed the ones that never ran.

**What I did.** The README's block names the program as `vec!["bun".into(), "run".into(), "/path/to/filter.ts".into()]` (line 1351). I wrote the client that way: 65 lines of TypeScript that start the gateway command, read a request line, hand it on, and write the answer line (`client/relay-first-form.ts`). It read its input with Bun's documented line reader, `for await (const line of console)`. I ran my five isolation case files through it on the scripted provider:
`run.sh own-all-scripted-v2-through-first-relay scripted-v2 cases/all /usr/bin/bun run client/relay-first-form.ts`.

**What I saw**, word for word (`runs/own-all-scripted-v2-through-first-relay.json` and `.err`):

- `passed=false bound_versions=[2] cases=5 pass=3 fail=2`
- case 1 of 5 (`a-grant-given-again`): `pass`
- case 2 of 5 (`a-revoked-membership`): `fail`, `the program failed: the program of the gateway "n", which its case left open: the client's program wrote a line no step asked for`
- case 3 of 5 (`a-shared-project`): `pass`
- case 4 of 5 (`two-overlapping-teams`): `fail`, `the program failed: the program of the gateway "ad", which its case left open: the client's program wrote a line no step asked for`
- case 5 of 5 (`two-users`): `pass`
- and behind the report, from `into_inner`: `the program failed: the program of the gateway "c", which its case left open: the client's program wrote a line no step asked for`

The gateway `ad` is no gateway of `two-overlapping-teams`: it is one of `a-shared-project`, the case ahead of it, which reads `pass`; `n` is a gateway of `a-grant-given-again` alone, and `c` one of `two-users`, the last case. Which gateway of a case a line names differs between two runs of the same command. Every program of all five cases wrote the line. The report charges it to the case that runs next, which then runs none of its steps and so leaves no program, so every second case reads `fail` and the others `pass`. One case alone (`run.sh own-c4-scripted-v2-through-first-relay scripted-v2 cases/c4 ...`) reads `"passed": true` with its one case `pass`; only `into_inner` says otherwise.

**The cause in my client.** In Bun 1.3.14 the line reader gives one more, empty line behind the last line feed of the input (`client/eof.ts`: `printf 'a\nb\n' | bun run eof.ts` prints `line 1: "a"`, `line 2: "b"`, `line 3: ""`, `lines: 3`; with empty input `lines: 0`). My client handed that empty line to its gateway, which refused it with one answer line, and the client wrote that answer. With the input cut at line feeds by hand (`client/relay.ts`, 75 lines) the same five files read 5 of 5 `pass`, and the published sets read the same counts through the client as at the interface (51 files of version 1: 39 pass on release 1's pinned build and 42 on the tip; 83 of version 2: 41 pass on the tip and 83 on the scripted provider with `write`).

**Where it stands.** `crates/portable-conformance/src/through_program.rs`: the page of `ThroughProgram` says "The interface has no call at a case's end, so the next `open` and `into_inner` end a program that its case left open by the same check and return its failure", and the README says of the last case "Panics where a program that the last case left open ends wrongly". Neither says that the report then names another case than the one at fault, or that a run of one case reads `passed` in its report.

**What I would change.** (1) In the report, charge a program that a case left open to that case: end each program of a case when its last step has run, ahead of the next `open`, so that the case's own result holds the failure. (2) Or one sentence beside the README's block: a failure that names a gateway "which its case left open" belongs to the case ahead of the one it stands under, and a client's line reader that gives an empty last line (Bun's `for await (const line of console)` does) makes it. I changed nothing.

**Limits.** One client, one host, Bun 1.3.14. The rule is the suite's stated one; the finding is what a reader of the report takes from it.
