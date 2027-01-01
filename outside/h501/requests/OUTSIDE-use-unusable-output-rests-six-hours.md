OUTSIDE use: three outputs that the build cannot use rest a host's part for hours behind "taken" and "idle", and the contract names neither the rest nor the place that shows the cause

Seat outside-h501 (use, usability), for O1.6. Build: default branch at afc17cd30a, built by the README's Install block on x86_64 Linux (locked inputs from the release eidnara-2026.12.29, 8 of 8 sums equal). Client: my own step driver (Perl) at the gateway's pipes. No model ran: each `output` is a text I wrote by the format that the piece's own `system` ends with.

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

The case. A developer's first host hands the piece to a chat model, and the model answers as chat models do, with a line ahead of the JSON. The output I handed back (286 bytes):

    Here is the JSON you asked for:
    ```json
    {"version":1,"decisions":[{"message_id":"source_1","memories":[{"category":"CONFIG_VALUES","content":"The staging database listens on port 5544.","quote":"The staging database listens on port 5544.","lifetime":"lasting","speaker":"user"}]}]}
    ```

Run `poll`: one Bind (version 2, `find`, `read`, `capture`, `infer`; workspace `poll-ws`, principal `ada`, host session `chat-1`), one offer of one part of `user`, then a `work` every 5 s for 15 minutes, and that output handed back under each lease. What the gateway answered, by the log's clock in seconds:

       0.012  offer   accepted
       0.015  work    work   (lease_ms 180000)      0.022  result  taken
       5.026  work    work                          5.033  result  taken
      10.038  work    work                         10.045  result  taken
      15.046  work    idle   ... and idle at each of the 177 asks up to 885.411
     900.417  find "5544": {"results":[],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}

Counts: 3 `work`, 3 `taken`, 177 `idle`, 0 results. Then, on a new gateway of the same three names (run `pause2`): the same part handed in again answered `accepted` and the next `work` `idle`; a new part (`p-2`) was leased alone at once, so the rest holds one part and not the binding. After `eidnara-host restart` the resting part was leased again at the first `work` (run `fail3-a`).

What told me the cause: nothing that the contract names. The answer to each `result` is `{"request_id":"x-1","outcome":"taken"}`, the gateway's log line is `{"event":"answered","request_id":"x-1","outcome":"taken",...}`, and the `idle` behind it is the `idle` of a part that was stored. The one trace is in the daemon's log, `<data root>/.eidnara-coordination/eidnara.log`, a file that the contract does not mention for a `capture`:

    2027-01-01T03:38:43Z daemon: native memory capture output rejected: capture output does not match the JSON schema

What the documents say. `docs/portable-contract.md`, "What the default branch's build serves": "It gives a part up at the ninth counted extraction failure; an unusable extraction output counts, and a lease that lapses without a `result` does not." and, of `taken`, "the answer says nothing of what was stored or of whether the provider could use the output". Nothing there or in "Capture" says that a part rests between failures, for how long, or what ends the rest; the action row for `idle` reads "No work now; ask again after the next `offer`, or later." The rest is written for the user of Pi and OpenCode alone, README line 886: "A turn whose reading failed three times rests for up to six hours before the next try." In the source it is `CAPTURE_FAILURE_PAUSE_MS` (6 h) of `crates/memory-store/src/memory_capture.rs`, with the comment "Reopening the store clears the pause early and keeps the count". A developer who reads the contract's sentence expects to be handed the piece at each `work` until the ninth failure; I was handed it three times in ten seconds and then not again in the fifteen minutes I asked.

Why this is a stop on the road and not only a silence. The three failures come at the moment a developer is most likely to make them: the first runs of a new host. Behind them the developer repairs the host (strips the lead-in), runs again, and sees `accepted` and `idle` for the very message that was being tested: handing the part in again "takes no further effect" (the contract, and run `pause2`), so the repaired host looks as broken as the first one. Ways out that I found, none of them in the contract: a part under another `id` or another host session, or a restart of the daemon.

Which outputs the build could use (12 forms, one workspace each, the same part, one `work` and one `result` each, then a Find for a word of the part). Each `result` answered `taken` and each second `work` `idle`:

    form of the output                                   Find   the daemon's log
    the document alone                                    1     -
    the document in one fence (```json ... ```)           1     -
    a line ahead of the document                          0     output rejected: capture output does not match the JSON schema
    a line behind the document                            0     output rejected: capture output does not match the JSON schema
    a refusal in words                                    0     output rejected: capture output does not match the JSON schema
    message_id is the host's part id (p-1), not source_1  0     output rejected: capture output names an unknown or duplicate source
    the quote differs from the part by one character      0     source rejected: capture memory must quote its source exactly in at most 2048 bytes
    category FACT                                         0     source rejected: capture category must be PROJECT_RULES, ARCHITECTURE, CONSTRAINTS, CONFIG_VALUES, or NAMING
    an empty memories list                                0     - (nothing to store)
    no lifetime                                           1     - (stored as "User stated: ...")
    no speaker / speaker other                            1     - (stored as "Relayed text: ...", label inferred)

So seven of the twelve leave no result and look the same to the host (`taken`, `idle`, nothing found), though one of them is a correct "nothing to keep" and six are faults of the host's model or of its handling; and a fence alone is forgiven while a fence with a line ahead of it is not.

Where it stands. The parse: `capture_json_text` and `parse_capture_batch` in `crates/daemon/src/memory_capture.rs` (about lines 905 to 960). The rest and the count: `CAPTURE_FAILURE_PAUSE_MS`, `MAX_CAPTURE_ATTEMPTS` in `crates/memory-store/src/memory_capture.rs`. The answer: `crates/portable-gateway/src/capture.rs`.

What I would change, smallest first:
1. In the contract's item "A `capture` of `memory`", say what the README says to a user: that a part whose extraction failed three times is left out of work for up to six hours, that a restart of the daemon ends the rest, and that the part handed in again meanwhile changes nothing.
2. In the same item, say which output the build can use: the document that the piece's `system` asks for, alone or inside one Markdown fence, with nothing ahead of it or behind it.
3. Name the daemon's log and its two lines (`native memory capture output rejected`, `native memory capture source rejected`) as the place where a host's developer reads that an output was not used; or, if the lead rules that the gateway's own log may carry it, one word on the `result`'s log line. Neither gives the host's program anything that `taken` withholds.

Limits. One build, one host, hand-made outputs in the place of a model, one part in each run. I did not wait a rest of six hours out; the ninth failure is in the paragraph added below. Record: `~/research/outside/runs/poll.log` (the 15 minutes), `pause2.log`, `fail3-a.log` to `fail3-c.log`, `v-*.log` (the 12 forms) with `~/research/outside/out/` (the outputs) and `steps/`.

Added 04:33 UTC: the ninth failure, reached. I restarted the daemon three times more, each restart ending the rest, and handed the same unusable output back under every lease (runs `ninth-1` to `ninth-3`, a `work` every 10 s for 6 minutes each). The part's seventh, eighth and ninth leases came at 0 s, 70 s and 200 s behind the second of these restarts; the daemon's log then held `2027-01-01T04:23:19Z daemon: memory capture source abandoned: extraction_failed`. Behind the third restart: 36 `work`, 36 `idle`. Then (run `after9`) the part handed in again under its id answered `accepted` and the `work` behind it `idle`; the same sentence under a new id (`p-1-again`) answered `accepted` and was leased at the next `work`. So the whole life of a message under a host whose model's output the build cannot use is: three leases, a rest of up to six hours, three leases, a rest, three leases, given up, with `taken` and `idle` as the host's only words throughout; handing it in again changes nothing, for the 30 days that the contract gives, and the two log lines above and this one are the only trace. Without a restart that takes over twelve hours; I did not wait a rest out.

Added 04:53 UTC: the rest is a recorded choice for the product's own capture (`docs/DECISIONS.md`, D70: "behind the third they rest six hours"), which I read only at the end. The finding is that the contract, the document of a host's author, carries neither it nor the place that shows it.
