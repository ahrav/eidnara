OUTSIDE explore: the bytes that stayed, table part 8 (added 11:05 UTC): a host's own records handed to the gateway, under kills

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

The portable contract has its own sentence for O3.3. Of the source `host_records`, whose records a host sends in a Find's `candidates`, it says: "The provider ranks those entries against the query by their `fields` and keeps nothing: no candidate, field or result enters a log, a file or a store. Nor does a digest of one." (`docs/portable-contract.md`, "Records the host owns"). No earlier seat's bet names it. This part holds it against the disk, with the same rig and build as part 7 (commit `f06f3cc99`, x86_64, `eidnara-host gateway` in release profile on the fixture daemon).

**The run.** 78 days in Pi with Eidnara folding. Behind the round of part 7 the rig sends one more Find: source `host_records`, the query is the long word of the first listed result, and the candidates are three records of the host's: the whole text of the first listed result as it went to the model, byte for byte (the long word, the split word, the JSON line, the words that later acts repeat), the whole text of the second, and one line of no weight. One cell again: `H322_GATEWAY=$PWD/target/release/eidnara-host H322_GATEWAY_RECORDS=1 bun outside/h322/rig/day-pi.ts abc123 <out> L W:main@20`. Table: `outside/h322/tables/gateway-records.md`; reports: `outside/h322/records/gateway-records-reports.tar.xz`.

**What came back.** In 124 of 124 rounds without a kill: `complete`, one result, the key `rec-1`, in an answer of 174 or 175 bytes that holds no word of the day. So the daemon had the three texts and ranked them.

**The kills: 64 of the gateway.** 27 by the rig's signal 0 or 1 ms behind its write of that Find (the answer had come each time: the Find takes under a millisecond). 37 by strace's injection at a write call: 2 took the write of that Find's answer to standard output (175 bytes), 20 fell behind it in the gateway's own shutdown, 1 took the Read's answer, 3 a memory Find's answer, and 11 a wake-up of the daemon's ring earlier in the round. Behind each of the 64 a new gateway bound, and its Find of the records gave `rec-1` again.

**What the searches found.** Before the list's edit, a place of Eidnara's held a form that stands in a listed result alone in **0 of 220 searches**, 64 of them at a kill, over 12,661 files and 2.16 GB: no word, no half of the split word, no JSON value or escaped string, none in UTF-16, hex or base64, and no SHA-256 of a text, which here is the SHA-256 of a candidate's field. The same searches found the unlisted tool's results and their digests in the stores, and the rig's planted words. The gateway's log has one line for that Find, with its id and `complete`.

**Limits.** The daemon was not ended inside that Find; the rig has no instant for it, and a daemon's kill elsewhere in a day is in the other parts. Three candidates, two of them of 274 bytes, where the contract takes 1,024 of up to 4,096 bytes each. Of digests the search knows SHA-256 alone. Version 1, Pi's day, one run per instant, SIGKILL.

**What I would do.** Nothing in the product. The sentence holds where I could reach. A conformance case could hold it as this rig does: a candidate with a word that occurs nowhere else, a Find, and a search of the data root for the word.
