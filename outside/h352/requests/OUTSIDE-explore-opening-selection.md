OUTSIDE explore: a prototype gives the tool mode context selection on its own: 23 or 24 standing rules stand in Claude Code's first request, where the tip gives none

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h352 (explore, system), for the source's statement O5.2. Host x86_64, default branch at `e5bbd3833`, a release build made by the README's Install block. The prototype is the commit `ee9dbb005` on `eid-outside/eid-1/outside-h352-system` (four files of `crates/portable-gateway/src`; 320 lines added and 6 removed, 56 of the added in three tests, and about 200 lines of code outside tests and comments, twice what my bet named). It opens no pull request. The rig and every record named below stand on that branch under `outside/h352/`. The finding `OUTSIDE-explore-handshake-slot` holds what Claude Code does with the member; `OUTSIDE-explore-opening-selection-must-nots` holds the runs of what the idea must not do.

**The idea, as the built system suggests it.** Three things are already there and are not joined.

1. The kernel serves the rows of a session's opening block on a surface of its own, `auto_inject` (`crates/kernel/src/admission.rs`, `surface_visibility`), and `kernel.read` takes the surface's name. The gateway asks for `explicit_search` alone (`crates/portable-gateway/src/route.rs`, `SURFACE`).
2. The contract names `select` as one of four operations "that a host turns on for a binding, each by a word of its own in Bind's `operations`", says that `select` needs no model work, and "defines the request of `capture` and no request of the three others" (`docs/portable-contract.md`, lines 11 to 13 and 387).
3. The tool mode's protocol has a place for text at a session's opening, the `instructions` of `initialize`, which the build leaves out and which Claude Code 2.1.358 hands its model whole up to 4,096 characters.

So for a harness with tool access alone `select` needs no request at all: the server can answer the binding's opening selection in its handshake.

**What the prototype does.** With `EIDNARA_TOOLS_OPENING_CHARS` set above 0 in the server's environment (a launch option would say it in a change that lands), `initialize` answers `instructions`: one sentence of guidance (305 characters), a note, and then lines `key@revision: summary`, newest first. The lines are the rows of the first page of `kernel.read` on `auto_inject`, read through the binding's own route, that the contract serves and whose category the block holds, the newest 64 of them. Each is confirmed as a result of a Find is: one `kernel.chain` lookup gives its key and tells that it is its chain's live head with no caution, and one read of the heads on `explicit_search` tells that the daemon serves it there. The server fits whole lines into the bound itself and says in a last line where more rules stand. It makes three calls of the daemon and no model call. Unset, the answer is the tip's, byte for byte.

**The store.** One project under a data root of the seat's own. Its rules were typed into Pi 1.12.0 sessions and stored by the product's own capture (the extraction model a script: each typed sentence on a made-up topic is a rule of the user's): 43 rules at first, 1,002 for this binding at the end. Four more records were written by the seeding mode as the memory tool writes them; a Find serves each with the label `inferred`.

**The comparison.** One headless run a cell, typed line "Commit the change to the kelp ledger.", first model request read at the scripted model (`rig/first-request.sh`, `rig/oc-first-request.sh`; cells `tip43-act`, `proto43-*`, `cc1002-*`, `oc1002-*` in `peer-logs.tar.gz`).

| client | build | rules served to the binding | characters of Eidnara's text in the first request | rules in the first request | request bytes |
|---|---|---|---|---|---|
| Claude Code 2.1.358 | tip | 43 | 0 (the two tools' names alone) | 0 | 50,347 |
| Claude Code 2.1.358 | prototype, bound 4,096 | 43 | 4,089 | 24, each whole | 54,605 |
| Claude Code 2.1.358 | prototype, bound 100,000 | 43 | 4,109 with the client's mark | 24 whole, and one cut inside a word | 54,625 |
| Claude Code 2.1.358 | tip | 1,002 | 0 | 0 | 50,347 |
| Claude Code 2.1.358 | prototype, bound 4,096 | 1,002 | 4,032 | 23, each whole | 54,547 |
| Claude Code 2.1.358 | prototype, bound 100,000 | 1,002 | 4,109 with the client's mark | 23 whole, and one cut | 54,624 |
| OpenCode 1.19.6, no plugin | tip | 1,002 | 0 (the two tools' descriptions, 3,385, stand in its tool list) | 0 | 35,256 |
| OpenCode 1.19.6, no plugin | prototype, bound 4,096 | 1,002 | 4,136 with its indent | 23 | 39,502 |
| OpenCode 1.19.6, no plugin | prototype, bound 100,000 | 1,002 | 10,168 | 64 | 45,575 |
| Pi 1.12.0 with the plugin (its own block) | tip | 43 | 6,155 | 43 | not compared |
| Pi 1.12.0 with the plugin (its own block) | tip | 1,002 | 12,091 | 82 | not compared |

The cut that the client makes where the server does not fit the text itself, word for word (`proto43-100000-act`):

```
mem_e91ecef96cc1613c0768243bcb4dfed8@1: User stated: Rule h352r17 says that every dashboard panel names the team that answers for it.
mem_11827a6261fc8b7caa932ce018b42ee7@1: User stated: Rule h352r1… [truncated]
```

The rule was `h352r15`; what reached the model names no rule of the store. So a server for this client fits whole lines itself.

Tool calls before a rule's text stands in context, for the question "Which branch do we ship the tidepool service from?" under a script that searches when it is asked: 3 in Claude Code at the tip (`ToolSearch`, `memory_find`, `memory_read`; the text in the fourth request), 2 in OpenCode (the third request). For a typed act the script makes none, and at the tip no rule stands in any request of the run. With the prototype each rule that the handshake shows stands in the first request and in every later one of the run (four of four requests of `cc1002-proto-4096-ask` hold the 23).

**The cost.** `rig/handshake-time.ts`: 40 servers an arm, the arms in turn, time from the `initialize` line to its answer, a `ping` answered first so that the launch's Bind is done; milliseconds, median with the 10th and 90th of 100. Each build stands twice.

| rules served to the binding | tip | tip again | prototype, bound 4,096 | the same again | prototype, bound 100,000 |
|---|---|---|---|---|---|
| 42 | 0.12 (0.09 to 0.24) | 0.12 (0.10 to 0.15) | 13.31 (12.95 to 13.71) | 12.99 (12.47 to 13.26) | 12.84 |
| 242 | 0.12 (0.09 to 0.22) | 0.11 (0.09 to 0.16) | 40.41 (40.05 to 40.82) | 40.12 (39.55 to 40.76) | 39.96 |
| 1,002 | 0.11 (0.09 to 0.17) | 0.11 (0.09 to 0.15) | 129.69 (121.84 to 133.79) | 130.05 (123.43 to 133.29) | 128.56 |

The build of the commit itself, held against the binary that the cells above ran (its tree less the three tests and four comment lines), at 1,002 rules: 131.99 and 131.55 for the commit's build twice, 131.55 for the measured binary, 0.12 with the variable unset (`out/time-1002-commit.jsonl`). The launch, from the start of the process to its first answer, took 5.8 to 7.2 at the median in every arm. So the same build against itself stands within 2.4 percent at 42 rules and within 1 percent above, and the selection adds 13 ms to the handshake at 42 rules, 40 ms at 242 and 130 ms at 1,002. It grows with the rows that the surface serves, about 0.12 ms a row, though the text takes the newest 64 alone: the prototype reads the surface's whole first page with its texts. In bytes the handshake's text adds 4,200 to 4,258 to each request of a Claude Code run and 4,246 to OpenCode's at the bound 4,096. The daemon made no model call for it: the 280 handshakes of the last timing run, and the client cells behind it, sent the daemon's scripted model no request (the newest record under `peer-a/logs` is of 18:07:52 UTC, a Pi session's own, ahead of that run).

**What a pass leaves unestablished.** The model is a script: the cells show what each client sends, and nothing of whether a real model keeps a rule better for it. One run a cell for the clients, deterministic but for ids and times. One release of each client, headless. The rules are short made-up sentences of one category; the block of Pi also orders by marks, groups by category, holds work in progress and named files, and has a sorting model, none of which the prototype has. The timing is of one host with 96 cores and an idle store.

**What I would change.** Four things, the first of which stands alone.

1. The smallest step: the tool mode answers `instructions` with the guidance sentence and nothing of the store (0 calls of the daemon). In Claude Code the first request then says that a memory exists and when to search it, where today it holds the names `mcp__eidnara__memory_find` and `mcp__eidnara__memory_read` and no other character of Eidnara's.
2. `select` for the tool mode, as the contract already words it: where the launch's Bind lists `select` among its `operations`, and the capability of `memory` lists it, the server answers the opening selection in `instructions`, in whole lines inside a bound that the launch states (an option beside `--deadline-ms`; 4,096 is the bound of the one client measured that cuts). No request of `select` is needed for this host. Where the word is not listed the handshake is as today, so the capability is offered on its own and is off by the host's own statement.
3. One owner for the selection. The daemon already works out what the block of a new session holds outside a session's pass (`canonical_memory::delivered_rows` for the reviewer, and `canonical_memory::without_room` behind `kernel.read`'s `block_room`, which names the memories that find no room) and serves the selection itself on no route. The prototype therefore rebuilds a part of the rule in the gateway: its `OPENING_CATEGORIES` repeats the daemon's `POSITIVE_MEMORY_CATEGORIES`, and it reads a whole page to use 64 rows. A route that answers the block's lines for the route's identity within a bound gives Pi's, OpenCode's and the gateway's selection one rule. (Corrected at 18:50 UTC: I wrote here that it also keeps the handshake's time flat as the store grows. The second prototype measured the daemon's composition, reused whole, at 180 ms where the gateway's own read takes 123: `OUTSIDE-explore-opening-selection-from-the-block`.)
4. The documents: the README's "A harness with tool access alone is given no rule unasked" and its matrix would then say which hosts take the handshake's text and how much of it (the finding `OUTSIDE-explore-handshake-hosts`).

For O5.2: the prototype shows that context selection can be offered on its own, with no capture, no summary and no history edit in the same host, where the host supports tools and the handshake's text. It also shows the case in which the statement is not met at the tip: such a host is offered none. And one dependency stays: the selection of a workspace whose only records are explicit writes is empty (0 of the 4 seeded records stood in any handshake, each with the label `inferred` in a Find), so a harness with tool access alone and no Pi or OpenCode on its project has nothing to be selected until capture or an approval reaches its records.
