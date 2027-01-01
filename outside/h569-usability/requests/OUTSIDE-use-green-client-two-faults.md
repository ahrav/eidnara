OUTSIDE use: my client, green on every run of the suite, held two faults against the client rules; five schedules of seat h461's tester showed both in 36 s

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h569 (use, usability; for the source's statement O1.6), host x86_64, default branch at `6925c2742b7881f851db3ac8619f60f878279849`, 1 January 2027, 16:56 to 17:06 UTC.

**Why I ran it.** My client (`filter-2.ts`: TypeScript on Bun, written from `docs/portable-contract.md`, with a reader of my own for the JSON form of an answer) had a whole pass on every run that the published materials give a client's program: the README's block, the varied run and the gateway's place for version 1's files on the pinned build (39/0 each), and the block and the varied run for version 2's files on a build of the tip (90/0 each; 86/4 in a gateway's place, the four files of the page's fourth limit). As a developer I would have called it done there. Seat h461's branch holds a prototype that plays a gateway's timing and failures to a client's program (`eid-outside/eid-1/outside-h461-fields`, `outside/h461-timed-client-rules/tester`, 1,486 schedules, and a set of five that failed each of its eleven planted faults). I built its source unchanged, with a manifest of its own (the branch's workspace wants the repository's crates beside it), and held my client to it. It is a fourth client from the documents behind the three that h461 ran (h133, h325, h414, none of which failed a schedule there), and the first of the four that the tester fails.

**What I saw.**

```
timed-tester run out h569-five --five -- bun run filter-2.ts
h569-five: 5 schedules, 3 passed, 2 failed, 0 passed only on the second run, … 36.0 s
  find:E.-,G.NOLF: first: owed the answer `r1g` at 340 to 550 ms, got `unavailable` at 401 ms
  bind:unoffered-version: Bind: owed no line and the program's end, got nothing@8000 | end: the program did not end within 10 s of the end of its input
```

Both are faults of my client against sentences of the contract's "Client rules":

1. "A last line with no line feed is read as any other line is": my reader took lines at a line feed alone, dropped the last one at the end of its gateway's output and answered `unavailable` itself.
2. "It takes a bound answer only where `version` is one of the versions its Bind offered. Otherwise the Bind returns the client's own outcome that the build chose a version it did not offer, and the client ends that gateway": my client discarded that answer as undecodable and kept the Bind pending for its own wait of 60 s.

The whole set: `h569-filter-2: 1486 schedules, 1471 passed, 15 failed … 101.9 s` (7 of Find and 7 of Read with a last line that has no line feed, and `bind:unoffered-version`); with `--version-2 --only write:` 732 of 739 passed and 7 failed, the same fault at a `write`. I added 14 lines and took one out (`filter-4.ts`): `5 schedules, 5 passed … 1.4 s`, `1486 schedules, 1486 passed … 67.5 s`, `739 schedules, 739 passed … 34.0 s`; the suite's runs read as before with it (39/0 and 90/0 by the block and varied, 39/0 and 86/4 in a gateway's place).

The same five schedules against the plants of my table that no run of the suite fails (request `OUTSIDE-use-readme-block-passes-half`, rows 1, 5, 6, 7, 8 and 10), each as `env H569_MISTAKE=<name> bun run filter-4.ts`:

| # | plant | the suite's three forms | h461's five schedules | which |
| --- | --- | --- | --- | --- |
| 1 | takes a bound answer of a version it did not offer | pass | 1 of 5 fails | `bind:unoffered-version` |
| 5 | sends every request under one request id | pass | 4 of 5 fail | all but `bind:unoffered-version` |
| 6 | waits without a deadline | pass | 3 of 5 fail | `find:E.-,G.H,L.AEOF`, `find:line-one-over-the-bound`, `find:read-late-900` |
| 7 | leaves the grace out | pass | 4 of 5 fail | all but `bind:unoffered-version` |
| 8 | gives up after 100 ms | 0 to 3 cases of version 2's, by the timing of the run | 4 of 5 fail | all but `bind:unoffered-version` |
| 10 | answers late once its gateway's output has ended | 1 case, in a gateway's place alone | 0 of 5; 1 of 1,486 (`bind:end-of-output`) | |
| 4 | takes any line for its answer | varied alone | 1 of 5 fails | `find:E.-,G.H,L.AEOF` |
| 3, 18 | holds no answer to its request; reads with the language's JSON library | varied alone | 0 of 5 | the tester varies time and not an answer's content |

So the two checks do not stand in for each other: the varied run of the suite shows what a client takes from a line's content (rows 2, 3, 4 and 18 of my table), the five schedules show what it does in time and at a gateway's failure (1, 5, 6, 7, 8, and the two faults my client really had), and the README's block shows neither. Both together took this client two rounds: one red varied run (a member held twice), one red run of five schedules, 14 lines of change for the second and a reader of 147 lines for the first.

**Where it stands.** The tester is h461's prototype on its branch and in no tree that lands; h461 filed it on 31 December. No case file and no `Variation` of the tip plays a late answer, a last line with no line feed, or a Bind bound at a version that was not offered (`crates/portable-conformance/src/through_client.rs:343`, the ten kinds). The README's paragraph on a client's program names no check of time.

**What I would change.** Nothing of my own: this is a second witness for h461's finding, from the seat of a client's author. For the lead's list: the five schedules are the smallest thing I met today that would have told me my client was not done, and they ran in 1.4 s for a client that keeps the rules. If they are taken into the published check, the README's paragraph gets its third run; until then one sentence there that no run of the suite reaches a rule of time (it is among the 14 lines on my branch).

**Limits.** One client and one host; the whole set ran once for each of the two clients, the five twice for `filter-2.ts` by the tester's own rule (a schedule fails only where it fails twice). I built the tester's `src/main.rs` as the branch holds it at `2b34f440cf` and read its README and results; I did not read its 1,226 lines of source, so its model is taken on h461's word and on its control (the repository's `client_filter` passes all 1,486 there, and my corrected client does here). Plant 10 is weaker than its name in my table: the client answers behind the end by its deadline's timer and is not silent for good.
