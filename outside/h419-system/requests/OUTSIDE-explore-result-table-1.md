OUTSIDE explore: result table, part 1: the runs

## What I need

Nothing. This is the first part of an outside seat's result table for the lead.

## What I have

Seat h419 (explore, system), for the source's statement O6.5. Host x86_64 (`uname -m`), 96 cores; default branch at `4a6ff1b9eb946bf51392f3100186e348393935e7` with the seat's prototype on `eid-outside/eid-1/outside-h419-system`; debug `direct_host_fixture` (sha256 `e54f1b74da23fa442e266f87308062d7288378fd1b647fc9b28e4a58d27c3fc2`) and debug `eval_runner`; OpenCode 1.19.6, Pi 1.10.0, Bun 1.3.14, Node 24.24.0; 08:42 to 09:23 UTC on 31 December. Every model call was answered by the repository's scripted model on the loopback; none left the host. A run is `outside/h419-system/one.sh <scratch> <name> <arguments of run.ts>`: the comparison's own `compare` on one day, both ages, then `eval_runner compare-score`; its name is 10 bytes long, since a request holds its arm's path. `bun outside/h419-system/runs.ts <scratch>/r` prints a row a run; here the runs of one configuration stand in one row. 101 runs, of which 7 left no record, as the rows say. "right" is the count of the day's tasks answered right in the fresh and in the aged project.

**The days.** S32, S40, S48, S64: the seat's day of six tasks (`day.ts`) with that many reads of 3,200 bytes in the aged project's long session; window 96,000 tokens in OpenCode and 80,000 in Pi; 32 reads pass 65 percent of it once, 48 and 64 outgrow it. G7, G11: a pair of the repository's own generator (`buildPair(seed, "xs", 16, { sessions: 1, turns: 5, replaced: 1, others: 1 })`, split by the tree's `splitPair`; `world-day.ts`), 16 tasks, the agent writes no memory. **The models.** "tip": the scripted model as the default branch has it. "searching": the same with the prototype's `searchesMemory`. **Off.** A member of the configuration is laid over the arm's file and its daemon's with the value false (`H419_OVERLAY`); a tool is left out by the project's `opencode.jsonc`; "no write" leaves the agent's `eidnara_memory` call out of the history.

| day | harness | model | means | off | runs | seconds | end | right (fresh, aged) |
|---|---|---|---|---|---|---|---|---|
| S32 | OpenCode | searching | eidnara | nothing | `a-ctrl-a_o`, `a-ctrl-b_o`, `c-ctrl-a_o` | 105 to 106 | records | 6/6, 6/6 |
| S32 | OpenCode | searching | eidnara | `memory.auto_capture` | `a-capt-off`, `b-capt-off` | 73, 74 | records | 4/6, 4/6 |
| S32 | OpenCode | searching | eidnara | `memory.auto_inject.enabled` | `a-blk-off_`, `b-blk-off_` | 103, 105 | records | 6/6, 6/6 |
| S32 | OpenCode | searching | eidnara | `memory.auto_search.enabled` | `a-hint-off`, `b-hint-off` | 105, 107 | records | 6/6, 6/6 |
| S32 | OpenCode | searching | eidnara | `compaction.enabled`, and no `eidnara_reduce` | `a-fold-off`, `b-fold-off` | 93, 92 | records | 6/6, 6/6 |
| S32 | OpenCode | searching | eidnara | `eidnara_search` not offered | `a-srch-off`, `b-srch-off` | 105, 106 | records | 5/6, 5/6 |
| S32 | OpenCode | searching | eidnara | `eidnara_memory` not offered | `a-mtl-off_` | 106 | records | 5/6, 5/6 |
| S32 | OpenCode | searching | eidnara | no write | `a-wrt-off_`, `b-wrt-off_` | 105, 106 | records | 5/6, 5/6 |
| S32 | OpenCode | searching | four | nothing | `s-earn4m_o` | 242 | records | eidnara 6/6, 6/6; eidnara_off 3/6, 3/6; keyed 6/6, 6/6; none 3/6, 3/6 |
| S32 | OpenCode | tip | four | nothing | `s-tip-4m_o` | 241 | records | eidnara 5/6, 5/6; eidnara_off 3/6, 3/6; keyed 6/6, 6/6; none 3/6, 3/6 |
| S32 | OpenCode | tip | eidnara | nothing | `t-ctrl-a_o` | 104 | records | 5/6, 5/6 |
| S32 | OpenCode | tip | eidnara | `memory.auto_capture` | `t-capt-off` | 72 | records | 3/6, 3/6 |
| S32 | OpenCode | tip | eidnara | `memory.auto_inject.enabled` | `t-blk-off_` | 102 | records | 3/6, 3/6 |
| S32 | OpenCode | tip | eidnara | `memory.auto_search.enabled` | `t-hint-off` | 106 | records | 5/6, 5/6 |
| S32 | OpenCode | tip | eidnara | `compaction.enabled` | `t-fold-off` | 91 | records | 5/6, 5/6 |
| S32 | OpenCode | tip | eidnara | no write | `t-wrt-off_` | 103 | records | 5/6, 5/6 |
| S32 | Pi | searching | four | nothing | `p-earn4m_p` | 105 | records | eidnara 6/6, 6/6; eidnara_off 3/6, 3/6; keyed 6/6, 6/6; none 3/6, 3/6 |
| S32 | Pi | searching | eidnara | nothing | `q-ctrl-a_p`, `q-ctrl-b_p`, `c-ctrl-a_p` | 59 to 65 | records | 6/6, 6/6 |
| S32 | Pi | searching | eidnara | `memory.auto_capture` | `q-capt-off` | 35 | records | 4/6, 4/6 |
| S32 | Pi | searching | eidnara | `memory.auto_inject.enabled` | `q-blk-off_` | 60 | records | 6/6, 6/6 |
| S32 | Pi | searching | eidnara | `memory.auto_search.enabled` | `q-hint-off` | 60 | records | 6/6, 6/6 |
| S32 | Pi | searching | eidnara | `compaction.enabled` | `q-fold-off` | 56 | records | 6/6, 6/6 |
| S32 | Pi | searching | eidnara | no write | `q-wrt-off_` | 58 | records | 5/6, 5/6 |
| S64 | OpenCode | searching | eidnara | nothing | `x-eidn-64_`, `x-eidn-64b`, `c-eidn-64o` | 146 to 149 | records | 6/6, 6/6 |
| S64 | OpenCode | tip | eidnara | nothing | `z-eidn-64_` | 145 | records | 5/6, 5/6 |
| S64 | OpenCode | searching, tip | eidnara | `memory.auto_search.enabled` | `x-hoff-64_`, `z-hoff-64_` | 150, 147 | records | 6/6, 6/6; 5/6, 5/6 |
| S64 | OpenCode | searching | eidnara_off | nothing | `x-eoff-64_` | 101 | records | 3/6, 3/6 |
| S64 | OpenCode | - | keyed | nothing | `x-keyed-64` | 38 | records | 6/6, 6/6 |
| S64, S48 | OpenCode | - | none | nothing | `x-none-64_`, `x-none-64b`; `x-none-48_`, `d-none-48_` | 30 to 31 | "the arm opencode-aged-none: Error: history turn 2:48 left its script" | no record |
| S40 | OpenCode | - | none | nothing | `x-none-40_` | 34 | records | 3/6, 3/6 |
| S64, S48 | OpenCode | searching | eidnara | `compaction.enabled` | `x-foff-64_`, `x-foff-64b`; `x-foff-48_` | 94 to 95 | "history turn 2:46 ended in ... ContextOverflowError ... prompt is too long: 96859 tokens > 96000 maximum" | no record |
| S40 | OpenCode | searching | eidnara | `compaction.enabled` | `x-foff-40_` | 101 | records | 6/6, 6/6 |
| S64 | OpenCode | - | none | nothing; `H419_LIVE_THROUGH_COMPACTION` | `v-none-64_`, `v-none-64b` | 37 | records | 3/6, 1/6 |
| S48 | OpenCode | - | none | nothing; `H419_LIVE_THROUGH_COMPACTION` | `v-none-48_` | 35 | records | 3/6, 1/6 |
| S64 | OpenCode | searching | eidnara | `compaction.enabled`; both hooks | `v-foff-64_`, `v-foff-64b` | 123 | records | 6/6, 5/6 |
| S64 | OpenCode | searching | eidnara | `compaction.enabled`; `H419_HARNESS_COMPACTS` alone | `v-foff-64n` | 123 | records | 6/6, 5/6 |
| S64 | OpenCode | tip | eidnara | `compaction.enabled`; both hooks | `v-foff-64t` | 123 | records | 5/6, 3/6 |
| S48 | OpenCode | searching | eidnara | `compaction.enabled`; both hooks | `v-foff-48_` | 107 | records | 6/6, 5/6 |
| S64 | OpenCode | searching | eidnara | nothing; `H419_LIVE_THROUGH_COMPACTION` | `v-eidn-64_` | 146 | records | 6/6, 6/6 |
| S64 | OpenCode | - | keyed | nothing; `H419_LIVE_THROUGH_COMPACTION` | `v-keyd-64_` | 38 | records | 6/6, 6/6 |
| S64 | Pi | searching | eidnara | nothing | `y-eidn-64p`, `y-eidn-64q`, `c-eidn-64p` | 92 to 97 | records | 6/6, 6/6 |
| S64 | Pi | tip | eidnara | nothing | `z-eidn-64p` | 96 | records | 5/6, 5/6 |
| S64 | Pi | searching | eidnara | `compaction.enabled` | `y-foff-64p`, `y-foff-64q` | 81, 90 | records | 6/6, 5/6 |
| S64 | Pi | tip | eidnara | `compaction.enabled` | `z-foff-64p` | 88 | records | 5/6, 3/6 |
| S64 | Pi | searching | eidnara | `memory.auto_search.enabled` | `y-hoff-64p`, `y-hoff-64q` | 96 | records | 6/6, 6/6 |
| S64 | Pi | tip | eidnara | `memory.auto_search.enabled` | `z-hoff-64p` | 95 | records | 5/6, 4/6 |
| S64 | Pi | searching | eidnara_off | nothing | `y-eoff-64p` | 54 | records | 3/6, 3/6 |
| S64 | Pi | - | keyed | nothing | `y-keyd-64p` | 6 | records | 6/6, 6/6 |
| S64 | Pi | - | none | nothing | `y-none-64p`, `y-none-64q` | 6, 5 | records | 3/6, 1/6 |
| G7 | OpenCode | searching | eidnara | nothing; capture; block; hint; fold | `w07oe-ctrl`, `-capt`, `-blk_`, `-hint`, `-fold` | 199; 125; 198; 198; 180 | records | 10/16 both ages; 5/16; 9/16; 10/16; 10/16 |
| G7 | OpenCode | tip | eidnara | nothing; capture; block; hint; fold | `w07ot-ctrl`, `-capt`, `-blk_`, `-hint`, `-fold` | 195; 124; 196; 197; 179 | records | 10/16 both ages; 5/16; 5/16; 10/16; 10/16 |
| G7 | Pi | searching | eidnara | nothing; capture; block; hint; fold | `w07pe-ctrl`, `-capt`, `-blk_`, `-hint`, `-fold` | 119; 62; 120; 118; 118 | records | 10/16 both ages; 5/16; 9/16; 10/16; 10/16 |
| G11 | OpenCode | searching | eidnara | nothing; capture; block; hint; fold | `w11oe-ctrl`, `-capt`, `-blk_`, `-hint`, `-fold` | 183; 110; 182; 182; 165 | records | 13/16 both ages; 9/16; 12/16; 13/16; 13/16 |
| G11 | Pi | searching | eidnara | nothing; capture; block; hint; fold | `w11pe-ctrl`, `-capt`, `-blk_`, `-hint`, `-fold` | 110; 56; 112; 111; 110 | records | 13/16 both ages; 9/16; 12/16; 13/16; 13/16 |
| G7 | OpenCode | searching | four | nothing | `w07o-4mns_` | 424 | records | eidnara 10/16, 10/16; eidnara_off 5/16, 5/16; keyed 8/16, 8/16; none 5/16, 5/16 |
| S2 (2 reads) | OpenCode | searching | four | nothing | `smoke1` | 165 | records | eidnara 6/6, 6/6; eidnara_off 3/6, 3/6; keyed 6/6, 6/6; none 3/6, 3/6 |

**The spread of this host, the same build against itself.** Three runs of one arm with nothing off gave the same answers, the same carriers, the same count of the harness's calls and the same sums of input tokens (OpenCode S32: 183,488 over the fresh tasks, 227,604 over the aged, 3,315,448 over the aged history turns, in `a-ctrl-a_o`, `a-ctrl-b_o` and `c-ctrl-a_o`; Pi S32: 73,616, 142,380 and 2,234,971 in `q-ctrl-a_p`, `q-ctrl-b_p` and `c-ctrl-a_p`; OpenCode S64 and Pi S64 three runs each, the same). Each row run twice with a switch off gave the same figures in both runs. So the spread of every figure that the tables cite is 0 on this host; the tokens are the driver's estimate from the requests' bytes and hold no clock. Seconds are of a run started beside up to 25 others on the 96 cores and are cited for no comparison.

**What the list leaves unestablished.** The four means on G7 use queries of the seat's reading of each prompt (`queryOf` in `world-day.ts`), so the keyed arm's 8 of 16 says nothing of that means; the arm `eidnara` there misses the three values that only a tool's output showed and the three that only a file of the repository holds, which no scripted model reads. No sandbox stands on this worker, the daemon is the fixture and its search the fixture's scan, so every run is a trial and none a run of record. One first run of mine ended at the first arm with Eidnara for a missing native addon (`shared-memory native startup failed: missing_manifest`), which `bun run --cwd packages/shm-native build:native` cured; it is in no row.
