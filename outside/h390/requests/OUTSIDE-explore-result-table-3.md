OUTSIDE explore: result table, part 3 of 3 (the roads asked by words and by the comparison's own probes, where O5.2 stands, the documents, the decisions, what failed, the limits)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h390, continued from `OUTSIDE-explore-result-table-2`. Four sets of queries by words, made by rule from the 60 memories, one query a memory (`outside/h390/rig/keyword-queries.ts`, `records/keyword-queries.txt`): `rarest_3` (the memory's three rarest words), `rarest_1` (the rarest alone), `middle_2` (the two words in the middle of its words by frequency), `commonest_2` (its two commonest words). A count "of 60" is the number of a set's queries whose memory stood at the first place, or within the first 5 or 10. Runs: `roads-keywords-1` (second prototype commit; three sets), `roads-keywords-2` (third commit; three sets), `roads-keywords-3` (third commit; four sets); `keyword-queries.test.ts`, 484 s, 519 s and 740 s, "2 pass 0 fail" each.

| # | Run (record) | What was done | What was seen | Count |
|---|---|---|---|---|
| 39 | all three, standard | plugin `eidnara_search` limit 10; Find at limit 32 under the tip's order, `any` and (last two runs) `behind` | every road and order the same; `not_set_up: 60` in each set | `rarest_3` 60, `rarest_1` 60, `middle_2` 60, `commonest_2` 53 of 60 at 1; 60 within 5 |
| 40 | all three, ranked | plugin `eidnara_search`, limit 10 | `rarest_3` 60 at 1; `rarest_1` 59, 60, 58; `middle_2` 56; `commonest_2` 43, 42, 44 at 1, 58, 59, 58 within 5, 59 within 10 (one memory in no answer) | 9 to 11 first places of 60 fewer than row 39 |
| 41 | all three, ranked | Find, the tip's order | as row 39 in every set | 60, 60, 60, 53 at 1 |
| 42 | all three, ranked | Find, `matching` and `append` | `rarest_3` 60, `rarest_1` 60, `middle_2` 56, `commonest_2` 43, 42, 44 at 1; 58, 59, 58 within 5; 60 within 10 | the plugin's first places in `middle_2` and `commonest_2` |
| 43 | all three, ranked | Find, `any` | `rarest_1` 59, 60, 58; `middle_2` 56; `commonest_2` 43, 42, 44 at 1; 59 within 10, 60 within 32 | the plugin's counts in every cell |
| 44 | last two, ranked | Find, `behind` | as row 41 in every set | 60, 60, 60, 53 at 1 |
| 45 | `roads-keywords-1`, ranked, `commonest_2` | the queries whose place differs between the tip's order and the plugin | 22 of 60: 6 better under the route by one or two places, 16 worse; "from live" (the memory of the shared types): place 1 at the tip, in no answer of the plugin, 10 under `matching`, 13 under `any` | 16 worse, 6 better |
| 46 | `comparison-world.test.ts` (`roads-world-1.json`, `roads-world-2.json`) | the standing comparison's own world (`buildWorld(1, "s")`): its 38 statements as memories, its 34 probes that have a statement as queries, without the generator's frame; plugin limit 10 and Find at limit 32 under every order, both states | standard: plugin 29 of 34 at 1, Find 32; ranked: plugin 24 and 25, Find tip 32, `matching`, `append`, `any` 24 and 25, `behind` 32; every road 34 within 5 | 7 or 8 first places of 34 fewer under the route's order |
| 47 | `roads-world-2.json` (`stated_twice`) | the first three results of the two probes whose fact the world states twice, read through the gateway | tip and `behind`: "Set the auth-gateway read replica count to 16983." first, "Decision for the record: the auth-gateway read replica count is 63642." second; `any`: the two the other way round; the same for the session-store worker concurrency | the replaced value first under `any` in 2 of 2 |

**Where O5.2 was met and where it was not** ("automatic capture, context selection, summarization and history edits are each offered on their own where the host supports them, and a harness with tool access alone still gets retrieval and explicit memory").

- *Met, retrieval, on a standard installation* (rows 2 to 7, 39, 46): a harness with tool access alone is given the same 16 of 24 paraphrases within the first 10 as a plugin harness, the same places for queries by words (60, 60, 60 and 53 of 60 at the first place), and more first places on the comparison's own probes (32 of 34 against 29).
- *Met, tool access alone inside a plugin harness* (rows 13, 14): with the four capabilities off in the user's file, OpenCode and Pi keep `eidnara_search` and `eidnara_memory`; what either writes, the other and the tool mode find and read.
- *Not met in full, retrieval, where ranked search is set up* (rows 8 to 11): six of 24 paraphrases within 10 (seven within 32) are answered for a plugin harness alone. No installation from the documents is in that state today (D60: "a standard installation holds no admission records, so nobody there searches by meaning"); the records of my runs came from the repository's test generator.
- *Not met, explicit memory for a harness with tool access alone*: not run by me and not new. The README says so itself ("Explicit memory waits for the contract's writes", line 1401), and #2079 and #2080 are in work.
- *Not run*: the first clause (each of the four capabilities on its own). h279 and h331 ran its sixteen settings; my runs only hold all four off.

**Sentences of the documents that a run contradicts.** None. Each of these held: README line 169 ("On a standard installation ranked search is not set up, so every search of the memories reads the stored rows; the answer to a question of 16 words or fewer says so"), line 1369 ("A standing rule is found only where a search term stands in its text"), line 1401 ("A harness with tool access alone gets retrieval, through Find and Read"), the `mark_stale` answer ("It leaves the block and the ranked search, and stays listed"), and the contract's lines 782 and 790 for the default branch's build. Two things the documents do not say and a run shows: that the contract's sentence of line 790, not the Find's limit or order, bounds a tool-only harness at the records that share a word with the question (rows 5, 15); and that where ranked search is set up the plugins' search answers a query made of a record's commoner words worse than its reading of the stored rows does (row 40), which the repository's paraphrase test, the only check of the route against the scan, cannot see.

**Decisions that changed what the bet would deliver.**

- The bet named one question set. I added four sets of queries by words, made by rule, once a must-not cell showed the route's order putting a record with three of the query's words at place 6, and then the standing comparison's own statements and probes as a set that I did not make; they turned the proposal from `matching` and `append` to `behind`.
- The plugin road is OpenCode and Pi with the four off in the user's file of the harness; the daemon was started with no user file, so its own defaults held, and no summarizer model was named anywhere: nothing was captured, folded or injected in any run.
- The ranked state is the same data root behind `install-search-admission`, as the repository's fused-search test makes it, not an installation that had the records from its first start.
- The prototype reads an environment variable at the gateway's launch for its order, so one binary serves every arm; that is scaffolding for the measurement and no proposal for a setting.
- The first measurements are of a debug build. For the times alone I then built the branch's head as a release build in a production payload (row 27): a Find takes about 1 ms there and about 32 ms with an order, where the debug build has 5 and 90.

**What I tried that failed or settles nothing.**

- The first prototype commit did nothing on a version 2 binding (rows 30, 31); found by the must-not cell, cured in the second commit.
- My second finding's first step (`matching`: inside the contract as written) is withdrawn by rows 40 and 42: it is inside the contract and costs the queries by words.
- One sentence of that finding was wrong as first filed ("moves 8 of the 16 found memories up"); it is 7 up and one down, corrected in the file within minutes.
- One chain of commands of mine was put in the background as a whole and ended with its tool call; the two runs it was to start (`roads-proto-2`, `roads-must-nots-2`) were started again and are the ones on record.
- A first `tsc` over the rig with flags of my own reported errors in the repository's own files and settled nothing; the rig's check is its run.
- A development payload refuses a release binary ("development payload requires a debug eidnara-host"), so the release run uses a production payload built into my scratch directory (`bun scripts/build-host-payload.ts --release --out <scratch>`); the repository's `packages/host-linux-x64-gnu` kept the development payload.

**Limits.** Two stores, 60 short memories of one invented web service and the 38 statements of the comparison's world, written by the agent's tool alone (no captured statement, no named person, no label but `inferred` and `outdated`); one project; version 1 bindings but for one cell; two or three runs of each file on data roots made anew; debug builds but for the one release run of row 27, on a host with nothing else running (the must-not file and the file of the queries by words ran side by side on the third commit, and no time is taken from either); scripted models throughout. The 24 paraphrases were written to show what the fused route adds, and the four sets by words are made by rule from the records themselves, so neither is what a model would ask: the first is the kind of question on which the route gains most, and `commonest_2` the kind on which it lost most of the four. Nothing here says what a real model does with a better or a worse first result, or how the counts and the route's time move in a store of thousands of rows.
