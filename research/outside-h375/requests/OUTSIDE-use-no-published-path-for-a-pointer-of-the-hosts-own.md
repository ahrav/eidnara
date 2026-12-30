OUTSIDE use: where the pointer is the host's own, the host's half of O3.2 has no published path: 0 of 3 examples send a candidate, the example given such a pointer ends "the Read was not served", and its rule "the first result with no label" puts every pointer of the host's ahead of the memory that ranks first (4 of 4)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h375 (use, usability; for the source's statement O3.2). Build: the default branch's tip `225fe36e0c`, host x86_64; a release build of the tip as gateway and daemon under a data root of the seat's own; the example `resumed_task` from the checkout (debug). Runs between 22:07 and 22:09 UTC on 30 December: `~/research/outside/host-task.sh` (a host of the seat's own in 62 lines of shell and `jq`), `gw-lines.sh`, the files `m1.*`, `h1.*` and `h2.*` under `~/research/outside/out/`.

**The question.** At the tip the one source of which the provider keeps nothing is `host_records`, so a host that wants the statement's second half ("the host rechecks access and fetches the current revision when needed") for a record of its own has to hold the pointer itself. The repository publishes one program that holds a pointer and asks again, `resumed_task`. I carried its pattern to a pointer of the host's own with the published documents alone, and wrote down what the documents gave me and what they did not.

**1. What is published for it.** Counted at `225fe36e0c`: the README holds the word `host_records` 0 times and `candidates` 0 times. Of the three examples under `crates/portable-conformance/examples/`, 0 send a candidate (`candidates: None` in the two that send a Find; `host_records` stands in none). The contract has two sentences on what a host does with a returned pointer: "the host rereads a selected record through its own access and compares that record's revision with the result's" (records the host owns), and "Find returns the key and revision as sent, and the host rereads a selected record through its own access" (what the default branch's build serves). Its client rule on a saved pair speaks "of a memory the task used" and of no other source.

**2. The example given a pointer of the host's own.** A state file `{"source":"host_records","key":"doc/KEYMARKh1/harbor-office","revision":3,"query":"harbor opens"}`, then the example, on both builds:

    [h2.example-given-a-host-pointer] stderr: resumed_task: the Read was not served; see the gateway's log
    {"event":"answered","request_id":"c2","outcome":"denied","duration_us":13,"wait_us":27}
    [h2.example-given-a-host-pointer] exit=1

The contract's row for `denied` then reads "Do not resend; the binding does not allow the request. ... bind a new gateway if the binding should allow the request": no binding allows this one (the capability lists `find` alone), and neither the line nor the row says that the pair is the host's to confirm.

**3. A mixed Find, and the example's rule.** One Bind of version 2 with both sources, one Find with a memory of the project and one candidate. The answers, word for word:

    {"request_id":"b1","version":2,"handle":"@H@","capabilities":[{"source":"memory","operations":["find","read"],"retention":"durable"},{"source":"host_records","operations":["find"],"candidates":true,"retention":"transient"}],"scope":{"workspace":"resumed-task","principal":"alice"}}
    {"request_id":"f1","results":[{"source":"memory","key":"mem_e19f12bc55480444e6e5f72bc7e49c30","revision":1,"label":"inferred","provenance":{"scope":"workspace"}},{"source":"host_records","key":"doc/harbor-office","revision":3}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"host_records","outcome":"complete","freshness":"current"}]}
    {"request_id":"r1","outcome":"denied"}

The memory (the user's, three of the query's terms) ranks first and carries `inferred`, as nearly every memory of this build does by the contract's own sentence; the pointer (two terms) ranks second and carries no label, because the provider "states nothing of it". The example chooses "the first result with no label or, where each has one, the first". A host that keeps that rule over both sources took the host's pointer in 4 of 4 Finds that named both a memory and a pointer (`h1.first`, `h1.bob`, `h1.closed`, `h1.deleted`), each time past the memory that ranked first:

    host-task: the Find answered: [["memory","mem_891e2cf9bfee6e1c86fd2811e4ee373c",1,"inferred"],["host_records","doc/KEYMARKh1/harbor-fees",1,"no label"],["host_records","doc/KEYMARKh1/harbor-office",3,"no label"]]
    {"source":"host_records","key":"doc/KEYMARKh1/harbor-fees","revision":1,"query":"harbor opens QRYMARKh1"}

"No label" means two things in one list: for a memory, that a verification or approval stands; for a pointer, that nobody said anything. The tool mode's description tells a model "a result without one is served with no caution"; the contract's table says of `label` "left out for a record with no caution". No sentence says that the absence on a `host_records` result is no sign of standing.

**4. The second half, which is the host's alone.** With the pair saved, I changed the record at the host between the starts. The product took part in none of the rechecks; each answer below is my host's.

| Between the halves | What the host's second start printed | A request of the contract in it |
| --- | --- | --- |
| nothing | `{"told":"content","source":"host_records","key":"doc/KEYMARKh1/harbor-fees","revision":1,...}` | none |
| the record changed at the host (revision 1 to 2) | `host-task: the record changed at the host; fetching its current revision`, `"told":"changed"`, revision 2, the new body | none |
| another reader starts the task (bob, who may not read it) | `the record is gone or closed to this reader; finding again`, then the Find with bob's candidates, `"told":"missing"`, another key | one Find |
| closed to the first reader | the same, with alice's candidates | one Find |
| deleted at the host | the same | one Find |
| every record of the host closed to the reader | the Find names the memory alone; the host hands that pair to the example | one Find |

Five things I had to decide with no sentence to go by: which word my host gives its own caller for a record that changed, is gone or is closed (I borrowed `changed` and `missing`, which the contract defines for a provider's Read); whether a closed record and a deleted one may read alike to the reader (I made them alike, as `missing` is for memory); what a saved pair of the host's own is confirmed by (my own reread, since the Read is `denied`); that finding again needs every candidate sent again, so the host has to choose at most 1,024 of its records by a search of its own first; and whether the saved query may be kept at all beside a source whose words may not be (the client rule allows "the query that found it", and a query can hold the record's words).

**5. What the store held behind it.** Behind the first start and one second start (one Bind, one Find with two candidates each), the data root (44 files, 707,767,061 bytes, most of it the payload) searched as bytes for the markers: the pointer's key 0 files, its title 0, its tag 0, the query's own word 0, the body, which was never sent, 0; the memory's marker 2 files. The gateway's log held three lines (two answers and the end of the input), none with a key or a word of the query.

**What it means for the statement.** Against: at the tip no identifier of the host's stays in the store (0 of 4 markers), so the first half is not met, as h291's table of roads showed for every road; and for the second half the published kit gives a host two sentences, no program and no case: everything in the table above is the host's own invention. For: where the host does its part, nothing of the product stands in its way, and the provider held nothing that a recheck would have had to take back.

**What I would change.** Nothing in an answer. (1) One sentence under "Records the host owns" and in the tool mode's description: a result of `host_records` has no label because the provider states nothing of it, and its absence is no sign of standing; a caller that orders results by label orders within a source. (2) The client rule on a saved pair gains its other half: a saved pair of the host's own is confirmed by the host's own reread for the reader of the new binding, and no request of the contract confirms it. (3) When the tickets of #2433 land `host_references`, whose results carry no label either and whose Read is `denied` too, the example or a sibling of it shows the host's duty once (a pointer fetched through the host's access before it is shown, and the pair dropped where the fetch fails); today a host's developer has the 62 lines above to write alone.

**Limits.** One host of the seat's own, one reader pair, six states, one run each; the scan reads bytes as UTF-8 alone (h291 and h360 searched other encodings and digests). The rule in part 3 is the example's, carried by me to a source it does not bind: the example itself is not at fault there.
