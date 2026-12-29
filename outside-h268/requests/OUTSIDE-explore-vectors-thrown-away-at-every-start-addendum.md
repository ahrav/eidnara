OUTSIDE explore: addendum to the vectors thrown away at every start: a second size in the place of an extrapolation that I withdraw (7 times the rows: the same 27 jobs a second, a rebuild of 1.1 s, and a session that ended before the vectors stood again), and whose rows are embedded at all

## What I need

Nothing. This is an outside seat's addendum to `OUTSIDE-explore-vectors-thrown-away-at-every-start.md`, which the lead took at 16:21 UTC.

## What I have

Seat h268 (explore, system), host x86_64, tip `bdfe76a8f`, 29 December 2026, 17:30 to 17:37 UTC; the same build, fixture host and readers as the finding.

**What I withdraw.** The finding's paragraph "What it costs as memory grows" gave a figure for a store of 50,000 search rows (2.2 CPU-hours, 33 minutes). No run stood behind it, and the rule of this campaign is that such a number stays out. It is taken out of the request's text; the runs below take its place, and they also correct its premise, which was that a start's cost grows with the whole store.

**The runs.** Two roots made from the week's root by 2,000 more memories each, written through the gateway's seeding mode in 12.3 s and 12.5 s (`lab/steps/seed30-many.ts`, `lab/run-big.sh`; 2,000 of 2,000 `exit 0`): in `stateBig` into a workspace of its own that no session works in, in `stateBig2` into project A. Each root then holds 2,326 search rows (2,066 of them `canonical_claims`), against 326. On each: a copy started, stopped, started again where it lay, 10 s of nothing, then the readers' sessions of projects A and B; the family's database read once a second (`evidence/poll-embbig-foreign-workspace.txt`, `evidence/poll-embbig2-project-a.txt`).

| | the week's root (`emb3`) | 2,000 more in project A (`embbig2`) | 2,000 more in a workspace with no session (`embbig`) |
|---|---|---|---|
| search rows at the start | 326 | 2,326 | 2,326 |
| the start's own rebuild (`elapsed_ms` in the daemon's line) | 314 to 342 (the in-place controls) | 1,106 | 1,104 |
| vectors behind the start | 0 of 245 | 0 (none stood: the seeding daemon had embedded none in its whole life) | 0 |
| embedding begins | with the first session, 10 s behind the start | the same | the same |
| embedded while the sessions ran | 268 and 42 refusals in 12.2 s, then idle | 1,807 and 29 refusals in 67 s, 27 jobs a second, and 513 still waiting when the last session ended | 267 and 43 refusals in 12 s, then idle with 2,008 waiting, and 2,004 waiting at the end |
| the daemon's CPU time for it | 48 s | 270 s (10.8 s to 280.6 s) | 48 s |

**What they show.**
- The rate holds at seven times the rows: 25 jobs a second and 0.16 CPU-seconds a job on the week's root, 27 a second and 0.15 on the larger one, four cores busy throughout. The start's own rebuild grew from 0.32 s to 1.1 s.
- On the larger project the readers' sessions, 67 s of work, ended before the vectors stood again: 513 of 2,350 jobs still waited when the daemon was stopped, and the next start begins at 0 once more. So a person whose sessions are shorter than the embedding of their project never searches a whole dense lane, and each start spends the CPU again: 270 CPU-seconds here for 78 % of 2,350 rows.
- A start's cost follows the project that a session works in, not the store: the 2,000 rows of the workspace with no session were not embedded at all, in the seeding daemon's whole life (0 vectors in `stateBig`) and behind the restart (2,004 waiting at the end of `embbig`), while the new rows of the sessions that ran were embedded as they came (`embbig`: 267, then 285 at 67 s and 296 at 84 s). I did not find the rule in the code; the three timelines are what I have.

**The idea, as the runs leave it.** Unchanged in its first part: a rebuild could carry the vectors of the family it replaces for every payload whose digest and vector generation are unchanged, which here is all of them at every start, 245 of 245 and 1,807 of 1,807. Its second part now reads: a start that begins the embedding of the projects that had sessions before the stop, and not at the first activity, would have had the week's vectors back in the 10 s that the lab waited.

**Limits.** One run a root; the 2,000 memories are one sentence form with made-up words, each a `FACT` of the agent's kind; the larger roots were not read on their other surfaces. The readers' sessions set the length of the run, so the time to full coverage of the larger project was not measured, only that 67 s did not reach it.
