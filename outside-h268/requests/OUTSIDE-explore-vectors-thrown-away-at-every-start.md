OUTSIDE explore: every start throws all search vectors away; the dense lane stays empty until a session's first activity and is then embedded anew (245 vectors gone, 48 CPU-seconds to have 268 again, twice measured), and in 2 of 5 equal starts a search missed the one rule that holds its word

## What I need

Nothing. This is an outside seat's finding for the lead: a measurement that I found no ticket and no earlier seat taking (h156 grew a store on a standard configuration, which has no search projection; h203's week ran with the projection refused; h260 counted checkpoints), and the idea it suggests.

## What I have

Seat h268 (explore, system), host x86_64 (`uname -m`, 96 cores), 29 December 2026, build and rig as in `OUTSIDE-explore-one-missing-search-file.md` (tip `bdfe76a8f`, release, the tree's fixture host with the production search route over the built payload, embedding model `gte-modernbert-base-f32` of the payload). The root is the scripted week's stopped state: 326 search rows, of which 245 had a vector, 40 had failed with `input_over_limit` (long messages) and 12 waited.

**The run (labs `emb2` and `emb3`, one after the other on an otherwise idle host; `~/research/outside/h268/tools/poll-vectors.sh`, which reads the selected family's database read-only once a second; the two timelines are `evidence/poll-emb2.txt` and `poll-emb3.txt`).** A copy of the root was started, stopped by its own shutdown, started again where it lay, left alone for 10 s, and then the readers' sessions began. `emb3`, word for word (rows | vectors | embedding jobs by state, then the daemon's own CPU time from `/proc/<pid>/stat`):

```
   0.0 s  16:11:13  f8745cbc 326|245|embedded=245 failed=40 pending=12  [daemon pid 248069 cpu 2.6s]
   4.1 s  16:11:17  150c213d 326|0|pending=297  [daemon pid 248069 cpu 5.8s]
  10.2 s  16:11:23  82f14945 326|0|pending=297  [daemon pid 248297 cpu 5.2s]
  20.3 s  16:11:33  82f14945 357|7|admitted=1 embedded=7 pending=310  [daemon pid 248297 cpu 8.6s]
  21.3 s  16:11:34  82f14945 357|29|admitted=1 embedded=29 failed=3 pending=285  [daemon pid 248297 cpu 12.6s]
  ...
  31.5 s  16:11:44  82f14945 357|260|admitted=1 embedded=260 failed=40 pending=17  [daemon pid 248297 cpu 52.8s]
  32.5 s  16:11:45  82f14945 357|268|embedded=268 failed=42 pending=8  [daemon pid 248297 cpu 56.7s]
```

The first column of each row is the family's digest: each start selects a new family (`150c213d`, then `82f14945`), and each new family begins with 0 vectors and every job `pending`. `emb2` read the same: 245, then 0, then 0, then 4 at 20.2 s and 268 at 33.3 s.

- **Gone at every start:** 245 of 245 vectors, though no text changed between the stop and the start.
- **Not begun by the start:** from the second start to the first session's activity (10 s) the family held 0 vectors. In lab `emb1`, where no session ran at all, it held 0 for the 40 s I watched (`lab-emb1/out/20.ts.json`: `6.0 s: fcdb5e31 326|0|pending=297`, and no change until the watch ended at 46 s).
- **Then embedded anew:** 268 vectors and 42 refusals in 12.2 s (`emb3`) and 13.1 s (`emb2`), about 25 jobs a second, at four busy cores: the daemon's CPU time went from 8.6 s to 56.7 s, 48 CPU-seconds for 310 jobs, 0.16 CPU-seconds a job.

**What a reader is given meanwhile.** In each of five controls (a copy started once, nothing removed: `c0` to `c4`) the readers' 21 searches ran in the first 70 s behind the start. 20 or 21 of the 21 answers of each control began `Memory: the fused ranking is degraded: ... dense incomplete (coverage_shortfall)`. Two controls on the same bytes gave different answers to the same 21 searches: 10 to 12 of 21 differ between `c1` and each of `c0`, `c2`, `c3`, `c4` (`bun tools/cmp.ts c1 c2`: `search 11/21 differ (-59 +81)`), while the block, the list, and every Find and Read through the gateway were equal line for line in all five. And in 2 of the 5 (`c0`, `c3`) the Pi session's search for `norvastel relay` returned 7 and 8 other rules and not the one live rule that holds the word (`mem_96452d0a3313832dd2fe69778d79efb8`, "User stated: Always send the tindarro report through the norvastel relay."); its first line read `Memory: the fused ranking is degraded: lexical unavailable (snapshot_changed), dense incomplete (coverage_shortfall).` The other three controls returned it first or second. So with the vectors gone, an answer that loses its lexical lane to a concurrent commit has nothing that knows the word.

**What it costs as memory grows.** A figure for 50,000 rows stood here with no run behind it; it is withdrawn. `OUTSIDE-explore-vectors-thrown-away-at-every-start-addendum.md` has a second size in its place (2,326 rows: the same 27 jobs a second, a rebuild of 1.1 s, and two sessions of 67 s with a start between them, each of which ended with a fifth of the project still waiting) and what it corrects: a start's cost follows the projects that sessions work in, not the whole store, by a roster that the addendum names in the code.

**The idea.** The vectors are the one derived thing of the search family that costs a model run to make, and they are the one part that a rebuild does not need to make again: a vector is a function of the payload's bytes and of the embedding model's identity, and both stand in the family (`payloads`, `vector_generations`). A rebuild could carry the vectors of the family it replaces for every payload whose digest and vector generation are unchanged (here 245 of 245), or the vectors could live in a store of their own beside the Kernel that a rebuild of the family does not touch, with the retirement rule that an erased source's vector goes with its payload. What stands in the way, as far as I read: the seed is built with no vectors on purpose (the seed of this root holds 0 rows in `occurrence_vectors`, the family 245), and a carried vector needs the same retirement proof as a payload (`retirement_dispositions`). I did not build it; the measurement above is what the idea rests on. A smaller step that needs no new store: begin the embedding when the family is selected and not at the first session's activity, so that a daemon started at login has its vectors by the first search.

**Limits.** Two timed runs and one idle run, one root of one size, one host; the fixture host, not `eidnara-host start` (the lifecycle owner and the embedding lane are the product's). I did not find in the code what starts the embedding supervisor's first episode, only that 10 s and 40 s without a session did not. The 2-of-5 miss is five runs under load from other labs (load average 3 to 6); I did not repeat it on an idle host.
