OUTSIDE explore: on one store the tool mode's Find gives 16 of the repository's 24 questions their memory in both states of the search, and the plugins' search 16 on a standard installation and 22 where ranked search is set up

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h390 (explore, system; for the source's statement O5.2, its second clause "a harness with tool access alone still gets retrieval and explicit memory"). Host x86_64 (`uname -m`), 96 cores. Build: the default branch at `74b2e19ffc`, debug profile, the development payload of `bun run payload:dev`; OpenCode 1.19.6, Pi 1.10.0 (the copy under `packages/pi-plugin/node_modules`), Bun 1.3.14, Node 24.24.0 first on the path. Every model was the repository's mock provider, which calls the one tool a step names; no real model ran.

**What I did.** One daemon of the built payload (`eidnara-host start` under a data root of its own), one project, and three roads to its memory, each asked the 24 paraphrased questions of `packages/e2e-tests/tests/fixture-production-search.test.ts` over that file's 60 memories:

- `plugin`: `eidnara_search` (sources `["memory"]`, limit 10 and limit 32) in an OpenCode session and in a Pi session whose user file switches all four capabilities of O5.2 off (`memory.auto_capture: false`, `memory.auto_inject.enabled: false`, `compaction.enabled: false`, `compaction.edits: false`), so each plugin harness has tool access alone;
- `find`: the gateway's Find on a mapped Bind of the same project (version 1, as the README's launches), limit 32 and limit 8, with a Read of each result of the limit 8 answer;
- `tool`: `memory_find` at limit 32 through `eidnara-host gateway --tools '<bind>'`, the README's road for a harness with tool access alone.

The 60 memories were written by `eidnara_memory` (`action: create`, category `PROJECT_RULES`), 30 in the OpenCode session and 30 in the Pi session, both with the four off. The roads were asked in two states of that one data root: as a standard installation stands (no admission records, so `eidnara_search` reads the stored rows), and after `install-search-admission` with the records of the repository's own generator (`search_admission_records`), once the dense lane had ranked each of the 60 memories and `search.lifecycle.status` read `lag_commits: 0` (the fused route, which the README calls "where ranked search is available").

The rig is `outside/h390/rig/retrieval-roads.test.ts` on the branch `eid-outside/eid-1/outside-h390-system`, run from `packages/e2e-tests`:

```
EIDNARA_E2E_PAYLOAD_DIR=/data/tsw/checkout/packages/host-linux-x64-gnu \
EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=/data/tsw/checkout/target/debug/examples/direct_host_fixture \
EIDNARA_E2E_SEARCH_ADMISSION_RECORDS_BIN=/data/tsw/checkout/target/debug/examples/search_admission_records \
H390_OUT=$HOME/research/outside/h390/records/roads-tip-1.json \
bun test ../../outside/h390/rig/retrieval-roads.test.ts --timeout 1500000
```

It ran three times, each on a data root made anew: `roads-tip-1`, `roads-tip-2` (the default branch's build, 123.74 s and 126.31 s, "2 pass 0 fail") and `roads-proto-1` (the same source with the prototype of my second finding compiled in and switched off for these roads; 191.35 s). The repository's own test of the plugin's two search routes, unchanged, ran first as a control (`bun test tests/fixture-production-search.test.ts`, 65.46 s, "2 pass").

**What I saw.** How many of the 24 questions each road gave their memory within the first 1, 5, 8, 10 and 32 results (`jq -r -f counts.jq roads-tip-1.json`; the three runs agree in every count but the plugin's @1 with ranked search, which read 14, 14 and 13):

| Road | State | @1 | @5 | @8 | @10 | @32 |
|---|---|---|---|---|---|---|
| OpenCode `eidnara_search`, limit 10 | standard | 8 | 15 | 16 | 16 | (16) |
| Pi `eidnara_search`, limit 10 | standard | 8 | 15 | 16 | 16 | (16) |
| OpenCode `eidnara_search`, limit 32 | standard | 8 | 15 | 16 | 16 | 20 |
| gateway Find, limit 32 | standard | 9 | 15 | 16 | 16 | 16 |
| tool mode `memory_find`, limit 32 | standard | 9 | 15 | 16 | 16 | 16 |
| OpenCode `eidnara_search`, limit 10 | ranked search set up | 14 | 18 | 22 | 22 | (22) |
| Pi `eidnara_search`, limit 10 | ranked search set up | 14 | 18 | 22 | 22 | (22) |
| OpenCode `eidnara_search`, limit 32 | ranked search set up | 14 | 18 | 22 | 22 | 23 |
| gateway Find, limit 32 | ranked search set up | 9 | 15 | 16 | 16 | 16 |
| tool mode `memory_find`, limit 32 | ranked search set up | 9 | 15 | 16 | 16 | 16 |

Word for word from `roads-tip-1.json`, the ranks of the wanted memory, question 1 to 24 (`null`: not in the answer):

```
standard plugin_opencode_10 [1,null,1,2,null,null,null,1,8,2,null,2,1,4,1,null,3,null,null,2,2,1,1,1]
standard plugin_opencode_32 [1,null,1,2,31,16,null,1,8,2,null,2,1,4,1,null,3,27,15,2,2,1,1,1]
standard find / tool        [1,null,1,1,null,null,null,1,8,3,null,3,1,4,1,null,3,null,null,2,2,1,1,1]
ranked   plugin_opencode_10 [1,7,1,1,8,7,5,1,1,1,7,2,1,2,1,null,2,null,1,1,1,1,1,1]
ranked   plugin_opencode_32 [1,7,1,1,8,7,5,1,1,1,7,2,1,2,1,null,2,14,1,1,1,1,1,1]
ranked   find / tool        [1,null,1,1,null,null,null,1,8,3,null,3,1,4,1,null,3,null,null,2,2,1,1,1]
```

So:

1. **On a standard installation the three roads give the same 16 questions their memory at every depth to 10.** The tool mode's Find is one place better for question 4 and one place worse for questions 10 and 12 than the plugin's reading of the stored rows; Pi's ranks equal OpenCode's in all 24. All 24 plugin answers carried the line "ranked search is not set up on this installation" (`not_set_up: 24`), as the README says of a question of 16 words or fewer.
2. **Where ranked search is set up the plugins' search gives 22 of the 24 their memory within 10, and the tool mode's Find the same 16 as before.** Six questions (2, 5, 6, 7, 11 and 19) are answered for a plugin harness alone; question 18 at limit 32 is a seventh. The Find's ranks and its count of results for each question are the same in the two states.
3. **No limit closes it.** Find's limit ends at 32, and every Find at 32 answered fewer results than that (1 to 26 a question, 219 in all; every report `complete` and `current`), so each answer held every record that holds a term of its question: the eight missing memories share no term with their question once the 32 stop words of `scan_query` are taken out. A count by hand agrees (`bun outside/h390/rig/shared-terms.ts`, the rule of `query_terms` written out again over the two lists): "questions that share a kept term with their memory: 16 of 24", and its count of the memories that hold a kept term of each question equals the Find's count of results for all 24. The plugin's reading of the stored rows keeps such words ("questions that share any term with their memory: 21 of 24"), which is why it reaches four more at limit 32 (ranks 15 to 31) and none more at limit 10.
4. **Tool access alone inside a plugin harness keeps retrieval and explicit memory.** With the four off, OpenCode and Pi each published `eidnara_memory`, `eidnara_note` and `eidnara_search` on the provider's wire, and no other tool whose name begins with `eidnara` (`tools_published`); all 60 `create` calls returned an object id; and every one of the 151 Reads behind the Finds at limit 8 answered `content`, so what the agent wrote in either plugin is found and read through the tool mode.
5. **The tool mode is the Find.** `memory_find` answered the gateway's keys in the gateway's order for all 24 questions in both states (`equals_find` true 48 of 48), and the server listed `["memory_find","memory_read"]`.

**The same build against itself.** Two runs on fresh data roots (`roads-tip-1`, `roads-tip-2`): every rank of the standard state's roads and of Find in both states is equal; the fused route's ranks moved by one place in 3 of 24 questions (2: 7 and 8; 12: 2 and 1; 22: 1 and 2), with the same counts at 5, 8 and 10. The 24 Finds at limit 32 took 142.4 and 139.1 ms in sum in the standard state (2.4 percent apart), about 5.9 ms a Find; the 151 Reads took 249.9 and 244.1 ms.

**What a caller is handed** (sum over the 24 questions, standard state, `roads-tip-1`): the plugin's 24 answers at limit 10 are 69,612 bytes of tool result with the memories' texts in them; the 24 Finds at limit 8 are 17,253 bytes of pointers and the 151 Reads behind them 46,477 bytes (175 calls for what the plugin gives in 24); the 24 `tools/call` answers of `memory_find` at limit 32 are 64,151 bytes, each holding the contract's answer twice and the guidance block.

**Where it stands in the code and the documents** (the default branch at `74b2e19ffc`).

- The Find's terms and its rule of a result: `crates/portable-gateway/src/find.rs`, `STOP_WORDS` (line 59) and `scan_query` (line 69), and `Memory::of`, which keeps a row only where `matched > 0` (line 503); the reference ranking in `crates/portable-contract/src/rank.rs` (`query_terms`, `rank`), whose comment lists where it parts from the plugins' reading of the stored rows.
- The contract's own sentence behind that rule: `docs/portable-contract.md` line 790, "A record of `memory` that matches no term of the query is no result", beside line 775, "Scoring is the provider's and may change between builds", and the second ranking guarantee of line 782, "a record that matches no term of the query never precedes one that matches".
- The plugins' road: `packages/opencode-plugin/src/tools/eidnara-search/route-search.ts` asks the daemon's `retrieval.query` first (`searchThroughRoute`, line 90) and reads the stored rows where the route answers `disabled` or no manifest (`execute.ts`, lines 409 to 414); the route is `crates/daemon/src/query_route.rs` (`handle_retrieval_query`, line 2415), with its lexical, exact and dense lanes. The gateway's route to the daemon (`crates/portable-gateway/src/route.rs`, the trait `Daemon`) knows two calls, `kernel.read` and `kernel.chain`, and no `retrieval.query`.
- A standard installation has no ranked search: README line 169, "On a standard installation ranked search is not set up, so every search of the memories reads the stored rows", lines 692 to 695, and D60 (`docs/DECISIONS.md` line 1264), "a standard installation holds no admission records, so nobody there searches by meaning". The records of my second state came from the repository's test-only generator, as the fused-search tests install them.

**For O5.2.** For the statement: on every installation a person can have from the documents today, a harness with tool access alone is given the same 16 of 24 as a plugin harness within the first 10, and a plugin harness with the four capabilities off keeps retrieval and explicit memory and shares both with the tool mode (what it writes, the tool mode finds and reads). Against it, in a state the product builds and the documents name ("where ranked search is available"): six of 24 questions are answered for a plugin harness alone, and the tool mode's own words for its second half hold as the README gives them, "Explicit memory waits for the contract's writes" (line 1401; #2079 and #2080 are in work, and I ran neither).

**Sentences of the documents that a run contradicts.** None. The README's sentences on a standard installation's search (line 169), on what the tool mode gives (line 1401), and the tool's own description "A standing rule is found only where a search term stands in its text" (line 1369) each held in the runs. What the documents do not say is the size of the difference where ranked search is set up, and that the contract's sentence of line 790, not the Find's limit or its order, is what bounds a tool-only harness at the records that share a word with the question.

**What I would change.** The retrieval stands twice: the daemon's `retrieval.query`, which only the plugins ask, and the gateway's scan with the reference ranking, which is all the tool mode has. My second finding (`OUTSIDE-explore-find-by-route-order`) is a prototype in which the gateway asks the same route and a Find's results follow it, with the counts of three orders beside the tip's and the sentences of the contract that each order keeps or breaks. Until ranked search is set up on a standard installation there is nothing to change for a person: the two lexical roads agree here at every depth a default limit shows.

**Limits.** One question set (the repository's own, 24 questions over 60 short memories of one invented web service, written for the fused route's test), one project, memories written by the agent's tool alone (no captured statement, no named person, no correction, no stale mark), a version 1 binding, a debug build, scripted models. A pass says nothing about a store of thousands of rows, about what a real model asks a search for, or about version 2's order of equal rows. The two states are one data root before and after the admission records; I did not run a data root that had the records from its first start.

**Records.** `~/research/outside/h390/records/` on this host and `outside/h390/records/` on the branch: `roads-tip-1.json`, `roads-tip-2.json`, `roads-proto-1.json` with their logs, `baseline-fixture-production-search.log`, `shared-terms.txt`; the rig is `outside/h390/rig/` (`retrieval-roads.test.ts`, `paraphrase-set.ts`, `shared-terms.ts`, `counts.jq`, `table.jq`).
