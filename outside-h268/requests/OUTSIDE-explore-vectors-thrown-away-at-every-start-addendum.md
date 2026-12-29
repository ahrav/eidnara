OUTSIDE explore: addendum to the vectors thrown away at every start: a second size in the place of an extrapolation that I withdraw (7 times the rows: the same 27 jobs a second, a rebuild of 1.1 s, and two sessions of 67 s that each ended with a fifth of the project still waiting, because the start between them began at 0 again), and the rule that decides whose rows are embedded

## What I need

Nothing. This is an outside seat's finding for the lead: an addendum to `OUTSIDE-explore-vectors-thrown-away-at-every-start.md`, which the lead took at 16:21 UTC.

## What I have

Seat h268 (explore, system), host x86_64, tip `bdfe76a8f`, 29 December 2026, 17:30 to 17:48 UTC; the same build, fixture host and readers as the finding.

**What I withdraw.** The finding's paragraph "What it costs as memory grows" gave a figure for a store of 50,000 search rows (2.2 CPU-hours, 33 minutes). No run stood behind it, and the rule of this campaign is that such a number stays out. It is taken out of the request's text; the runs below take its place, and they also correct its premise, which was that a start's cost grows with the whole store.

**The runs.** Two roots made from the week's root by 2,000 more memories each, written through the gateway's seeding mode in 12.3 s and 12.5 s (`lab/steps/seed30-many.ts`, `lab/run-big.sh`; 2,000 of 2,000 `exit 0`): in `stateBig` into a workspace of its own that no session works in, in `stateBig2` into project A. Each root then holds 2,326 search rows (2,066 of them `canonical_claims` in the first), against 326, and 0 vectors with 2,297 jobs waiting: the daemon that took the seeds embedded none in its life. On each: a copy started, stopped, started again where it lay, 10 s of nothing, then the readers' sessions of projects A and B (`lab/run-ip.sh`); the family's database read once a second (`tools/poll-vectors.sh`; `evidence/poll-embbig-foreign-workspace.txt`, `evidence/poll-embbig2-project-a.txt`). Then the stopped root of the second run went through the same once more (`embbig3`, `evidence/poll-embbig3-the-next-start.txt`).

| | the week's root (`emb3`) | 2,000 more in a workspace with no session (`embbig`) | 2,000 more in project A (`embbig2`) | the same root's next day (`embbig3`) |
|---|---|---|---|---|
| search rows at the start | 326 | 2,326 | 2,326 | 2,402 |
| the start's own rebuild (`elapsed_ms` in the daemon's line) | 314 to 342 (the in-place controls) | 1,104 | 1,106 | 1,158 |
| vectors before the start, and behind it | 245, 0 | 0, 0 | 0, 0 | 1,807, 0 |
| embedding begins | with the first session, 10 s behind the start | the same | the same | the same |
| embedded while the sessions ran | 268 and 42 refusals in 12.2 s, then idle | 267 and 43 refusals in 12 s, then idle with 2,008 waiting | 1,807 and 29 refusals in 67 s, and 513 waiting at the stop behind the last session | 1,805 and 39 refusals in 67 s, and 558 waiting at the stop |
| the daemon's CPU time for it | 48 s | 48 s | 270 s (10.8 to 280.6) | 271 s (10.6 to 281.2) |

**What they show.**
- The rate holds at seven times the rows: 25 jobs a second and 0.16 CPU-seconds a job on the week's root, 27 a second and 0.15 on the larger one, four cores busy throughout. The start's own rebuild grew from 0.32 s to 1.1 s.
- The larger project was never whole in the dense lane, on either day. The readers' sessions, 67 s of work, ended with 513 of 2,350 jobs waiting; the next start replaced the family (`296bd4ff`, 1,807 vectors, by `02975852`, none: the first two lines of the `embbig3` timeline), and the same 67 s then ended with 558 waiting, after another 271 CPU-seconds. Work that a stop interrupts is not gone on with; it is begun again. A person whose sessions are shorter than the embedding of their project searches a part of it each day and pays for that part each day.
- A start's cost follows the projects that sessions work in, not the store. The 2,000 rows of the workspace with no session were not embedded at all: `embbig` ends with 296 embedded, 50 refused and 2,004 waiting, and the same run on the week's root (`ip`) ends with 296, 50 and 4.

**Where the rule stands.** `SearchLifecycleOwner::maintain` (`crates/daemon/src/search_lifecycle_owner.rs:1497`) keeps one embedding supervisor for one project at a time and takes the project from a roster; the roster is the projects of the roots that sessions have bound to this daemon (`RouteBindings::bound_projects`, `crates/daemon/src/lib.rs:550`, handed over at `lib.rs:4955`), which a start begins without, and with an empty roster `maintain` answers with no supervisor. The supervisor's passes ask the Kernel for each waiting row under that one project (`EligibilityBinding { project: &m.project, .. }`, `crates/daemon/src/embedding_supervisor.rs:400`), which is why another project's rows wait. The seeding gateway put no project on that roster in either root (0 vectors at the stop of each); I did not run a gateway that stays bound.

**The idea, as the runs leave it.** Unchanged in its first part, and measured now at the second size: a rebuild could carry the vectors of the family it replaces for every payload whose digest and vector generation are unchanged, which was all of them at each of these starts, 245 of 245 and 1,807 of 1,807. Its second part now reads: the roster could be kept across a stop (or read from the sessions the Kernel holds), so that a start goes on with the projects that were worked in, and not at the first activity; the week's vectors would have stood again inside the 10 s that the lab waited. What a workspace that only a seeding gateway wrote to should get is a question for the owner of the contract: in these runs its 2,000 rows stayed out of the dense lane for as long as a daemon ran, 12 s of seeding and more than 75 s behind the restart.

**Limits.** One run a root; the 2,000 memories are one sentence form with made-up words, each a `FACT` of the agent's kind; the larger roots were not read on their other surfaces, so I did not measure what the missing fifth costs a search. The readers' sessions set the length of the run, so the time to full coverage of the larger project was not measured, only that 67 s did not reach it twice. The fixture host stands in for the product's own daemon; the supervisor and the roster are the daemon's own code in both.
