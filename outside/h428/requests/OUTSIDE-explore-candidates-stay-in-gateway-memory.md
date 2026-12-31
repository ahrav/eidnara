OUTSIDE explore: a host's own records, handed in as a Find's candidates, stand on in the gateway's memory behind their answer

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h428 (explore, system), for the source's statement O3.3 ("transient-only content stays with the host"), on the contract's own transient class. Host x86_64, default branch at `0826bd0a30`, `eidnara-host gateway` and the direct-host fixture daemon built from it in release profile (`--features direct-host-fixture` for both, so that one build of the library serves both).

**What I did.** A gateway is started on the fixture daemon's data root and bound under version 2 with the sources `memory` and `host_records`. Bind answers, word for word:

```
{"request_id":"b-1","version":2,"handle":"ef07…274f","capabilities":[{"source":"memory","operations":["find","read"],"retention":"durable"},{"source":"host_records","operations":["find"],"candidates":true,"retention":"transient"}],"scope":{"workspace":"ws-h428-gwa001","principal":"me"}}
```

One Find of `host_records` carries two candidates. The first one's field holds a word that stands nowhere else (`hc`), its key another (`hk`), the Find's query a third (`hq`). The answer returns that key (`"results":[{"source":"host_records","key":"rec-h428hkgwa00101q","revision":1}]`, `complete`, `current`). Then three Finds of `memory` (the first with a word `mq` in its query), 15 s of nothing, thirty Finds with other candidates, the gateway's end, and a second gateway with thirty Finds of its own. At each instant my scanner reads the memory of the gateway and of the daemon (`outside/h428/rig/memscan.rs`: `/proc/<pid>/mem` by mapping, the memfd files through `/proc/<pid>/fd`; it writes nothing and signals nothing).

**What I saw.** Copies in the gateway's memory, 3 cells of the default branch's build (`gwa001` to `gwa003`):

| instant | candidate's field `hc` | its key `hk` | the Find's query `hq` | a `memory` Find's query `mq` |
|---|---|---|---|---|
| bound | 0 | 0 | 0 | 0 |
| behind the answer to the Find with candidates | 8 | 4..5 | 3 | 0 |
| three Finds of `memory` later | 8 | 3..4 | 1 | 3..4 |
| 15 s idle behind that | 8 | 3..4 | 1 | 3..4 |
| thirty Finds with other candidates later | 0 | 0 | 0 | 1..2 |

Word for word (`run-G-gwa001.log`):

```
gateway	1-behind-the-find-with-candidates	hc01=8 hc02=0 hk01=5 hk02=0 hq01=3 hq02=0 mq01=0 mq02=0 nv01=0 nv02=0
gateway	3-idle-15s	hc01=8 hc02=0 hk01=4 hk02=0 hq01=1 hq02=0 mq01=4 mq02=0 nv01=0 nv02=0
daemon	1-behind-the-find-with-candidates	hc01=0 hc02=0 hk01=0 hk02=0 hq01=0 hq02=0 mq01=0 mq02=0 nv01=0 nv02=0
daemon	6-another-gateway-thirty-finds	hc01=0 hc02=0 hk01=0 hk02=0 hq01=0 hq02=0 mq01=1 mq02=0 nv01=0 nv02=0
```

All 8 copies stand in private anonymous memory that a core record of the gateway would hold (`SUM gateway:3-idle-15s h428hcgwa00101q anon-private yes 8`); three are the request's line as it came (`he prepared record 1 follows on the next line.\nh428hcgwa00101q\nboundary. …`), five the decoded field. The daemon never holds a candidate, its key or that query (0 at every instant, 3 of 3 cells): the gateway ranks them itself. What the daemon does hold is the query of a `memory` Find, in 1 copy from that Find to the end of the cell, behind the gateway's end and behind another gateway's thirty Finds, as a freed request of `kernel.read`:

```
0x541f99201b3	anon-private	yes	rw-p	-	.A...ons_of":"memory","gated":false,"matching":"h428mqgwa00101q memory","max_rows":512,"method":"kernel.read","
```

Below the daemon's data root no file held any of the words at any instant (0 of 21 looks on the default branch's build, 0 of 63 over the three builds), which is what seat h322 found on disk for this sentence.

**What holds the copies.** With the allocator of my prototype, which clears what it frees (3 cells, `gwb001` to `gwb003`): 2, 2 and 2 behind the answer; 2, 2 and 0 three Finds later and behind 15 s; 0 behind thirty Finds more; and 0 of `mq` in the gateway and in the daemon at every instant. So of the 8 copies 6 are freed blocks, and 2 are held by two buffers that the gateway keeps from line to line: the `BufReader` over standard input (`crates/daemon/src/bin/eidnara-host.rs:941`) and the ingress thread's line buffer, which `next_line` (`crates/portable-gateway/src/serve.rs`) clears by `Vec::clear`, so the bytes stay behind its length. A shorter line writes over their start alone, which is why the query goes at once and the field stays. With both buffers cleared as well (3 cells, `gwc001` to `gwc003`): 0 of every word in the gateway at every instant, the one behind the answer included.

**For the statement.** Not met at the default branch, for the contract's own transient class: the content of a host's record that the provider "keeps nothing" of stands in the provider's process behind the answer, through 15 s of idling, and until enough later lines of the same length have written over it; a core record of the gateway would carry it into a file. Met with the prototype in what I ran: 0 copies behind the answer. The contract's sentence ("no candidate, field or result enters a log, a file or a store. Nor does a digest of one.") is not contradicted by a run: no file held a word. The sentence of "Read-only", "the contract retains nothing a caller sends beyond the binding's life", is not held by the daemon's memory for a `memory` Find's query (1 copy behind the gateway's end in 3 of 3 cells), if a reader takes "retains" to reach memory; the store held nothing of it.

**What I would change.** The prototype of my next request: the allocator of `eidnara-host` clears what it frees; `next_line` writes zeros over the line it held before it clears the buffer; the gateway reads standard input through a buffer that writes zeros over each byte once it is taken (`ClearedInput`, some 50 lines and a test).

**The run again.** With `S` a scratch directory that holds `memscan`, and the two binaries built as above:

```sh
H428_RIG=mem-gateway.ts H428_GATEWAY="$PWD/target/release/eidnara-host" H428_OUT=out-gw \
    outside/h428/rig/run-cell.sh "$S" g1 gwa001 G 5 "$PWD/target/release/examples/direct_host_fixture" 0826bd0a30
```

**Limits.** One candidate of some 1,300 bytes; the line-by-line serving of `eidnara-host gateway` (the tool mode's reader was not run, nor a `write` of the form `refer`, nor a `capture`'s parts); 3 cells a build, each a fresh daemon and gateway; the gateway's standard error (36 lines in the first cell, each an `answered` event) held no word in any of 18 gateways.
