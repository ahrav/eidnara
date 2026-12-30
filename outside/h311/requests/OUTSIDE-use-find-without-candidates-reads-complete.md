OUTSIDE use: a Find of the transient source that carries no candidates answers `complete` and `current` with no result; the caller's table reads that as "no match", and the tool mode, which can never carry candidates, says so to a model

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h311 (use, usability), host x86_64, build origin/main `2879a1446`, `target/release/eidnara-host gateway` over the direct-host fixture; three runs of one walk, two by a helper agent of mine and the third by me, 245 of 245 recorded entries equal in their answer lines and text blocks (`~/research/outside/h311/gateway/transcript.md`, `transcript-rerun-by-seat.jsonl`). The rows are 32, 33, 39, 41 and 42 of `OUTSIDE-use-table-2-gateway.md`.

**The moment.** A host sent three records of its own as `candidates` of a Find and got three results. A minute later it, or an agent through the tool mode, asks again for the same word and sends no candidates: it takes the source for a place that can be searched, as `memory` is. `host_records` is transient, so the provider holds nothing of the earlier Find. That is as promised. The answer at that moment is the finding.

**What the product answers.**

```text
SENT:   {"find":{"request_id":"f-5a","handle":"<H>","query":"zq311alpha","sources":["host_records"],"limit":8,"deadline_ms":5000}}
ANSWER: {"request_id":"f-5a","results":[],"sources":[{"source":"host_records","outcome":"complete","freshness":"current"}]}
```

The same line comes for `"candidates":[]` (5b), from a new gateway process behind a restart (12c), and beside `memory` (6b, 12d: `complete` and `current` for both sources). The log on standard error says `"outcome":"complete"`.

In the tool mode, launched with `"sources":["memory","host_records"]` under version 1 and under version 2:

```text
SENT:   {"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"memory_find","arguments":{"query":"zq311alpha","sources":["host_records"],"limit":5}}}
TEXT BLOCK 1: {"request_id":"call-1","results":[],"sources":[{"source":"host_records","outcome":"complete","freshness":"current"}]}
TEXT BLOCK 2: Do not resend; the binding does not allow the request.
```

and with `"sources":["memory","host_records"]` (14e) block 1 reports both sources `complete` and `current`, and block 2 reads "Nothing matched in the memory that this binding may read: no searched word of the query matched the `summary` or `rationale` of an unexpired record that this server can read, or the query holds no word that is searched. This server reads the one workspace that its launch named."

**What a person or a model would believe, and what is true.** The contract's table of the caller's action says of `complete`: "where every requested source reports `complete`, … zero results in the whole answer means no match there", and the tool's own description gives the model the same rule: "Zero results means no match in the searched state only if every report is `complete`." Every report is `complete`. So the reader concludes that the host's records were searched whole, are current, and hold no match. True: nothing was searched. In the tool mode nothing can be: `memory_find` takes `query`, `sources` and `limit` alone (a call with `candidates` is refused: "The call holds an argument that `memory_find` does not take; …"), so a server that was launched with `host_records` among its sources answers every question about that source with a whole, current, empty search. Block 2 of the first call contradicts block 1: it is the sentence of a denied source beside a report that reads `complete`; neither names the source, that it keeps nothing, or what to do.

**The letter is kept.** The contract says under "Records the host owns": "`complete` for such a source speaks of the candidates of this request alone", and "an absent `candidates` member is no candidates". The README says of the tool mode: "A well-formed Find that names no `memory` is told what a denied one is", and the listing says "This build serves one: pass `["memory"]`". A reader who has those three sentences in mind is not misled. The answer itself carries none of them, the caller's table has no row for it, and the launch takes the source without a word: its log line lists `{"candidates":true,"operations":["find"],"source":"host_records"}` for a server whose tools cannot send a candidate. A launch that lists `host_records` alone (14k) is bound too, and serves no call at all: its `memory_find` of `["memory"]` answers `denied`, its `memory_find` of `["host_records"]` the empty `complete`.

**What I would change, smallest first.**

1. The tool mode's second block for a Find that names `host_records`: say what is so, as "This server cannot search `host_records`: its two tools carry no candidates, and nothing of a host's records is kept. Search `["memory"]`." in the place of "Do not resend; the binding does not allow the request.", and add that sentence to the block of 14e.
2. The launch: a line on standard error, or status 3, where `<bind>` lists `host_records`, since no call of the server can use it.
3. One row in the contract's table of the caller's action, which changes no answer: "`complete` for a source that takes candidates, in a Find that carried none: nothing was searched, and nothing of an earlier Find is kept; send the records with each Find." The README's tool-mode paragraph gets the same sentence.

A change of the answer itself (another outcome or a gap word for a candidates' source with no candidate) is a change of the contract and the lead's to weigh; I do not ask for it.

**What I did not see.** A real harness or a real model over the tool mode: what a model does with the two blocks is my reading of them. Whether a ticket in work touches the tool mode's advice blocks (the open branch `eid/eid-1/1818-gateway-tool-mode` by its name may; I did not read it).
