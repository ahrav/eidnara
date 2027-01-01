OUTSIDE use: a host whose user turned capture off is told "denied" and sent to bind again, and nothing it can read names the cause

Seat outside-h501 (use, usability), for O1.6. Build: default branch at afc17cd30a (payload-manifest digest 8b229a21..., `eidnara-host --version` sha256 d6cdc663...), built by the README's Install block on x86_64 Linux, the eight locked inputs taken from the release eidnara-2026.12.29 (8 of 8 sums equal), not by `inputs:fetch`. Client: my own step driver (Perl), at the gateway's pipes in a host's place.

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

What I did. The user's file of the daemon (`$XDG_CONFIG_HOME/eidnara/eidnara.jsonc`) held `{ "memory": { "auto_capture": false } }` before the daemon started. Then one gateway, three lines:

    >> {"bind":{"request_id":"b-1","versions":[2],"workspace":"off-ws","principal":"ada","host_session":"chat-1","sources":["memory"],"operations":["find","read","capture","infer"]}}
    << {"request_id":"b-1","version":2,"handle":"<handle>","capabilities":[{"source":"memory","operations":["find","read","capture","write"],"retention":"durable"},{"source":"host_records","operations":["find"],"candidates":true,"retention":"transient"}],"scope":{"workspace":"off-ws","principal":"ada"}}
    >> {"capture":{"request_id":"c-1","handle":"<handle>","deadline_ms":5000,"offer":{"parts":[{"id":"p-1","by":"user","text":"The harbor office closes at 1745 every weekday."}]}}}
    << {"request_id":"c-1","outcome":"denied"}
    >> {"capture":{"request_id":"c-2","handle":"<handle>","deadline_ms":5000,"work":{}}}
    << {"request_id":"c-2","outcome":"denied"}

What the host can read about it:

- Bind's answer is byte for byte the answer of a daemon with capture on, but for the handle: `capabilities` lists `capture`, and there is no `unsupported`. By the contract's own rule ("The binding serves what both the request and the capabilities list", and `unsupported` names what it does not serve "though the request and the capabilities both list it") this binding serves `capture`.
- The gateway's log line: `{"event":"answered","request_id":"c-1","outcome":"denied","duration_us":141,"wait_us":18}`. No cause.
- The daemon's log at its start: `daemon: the user's configuration file /.../cfg4/eidnara/eidnara.jsonc was read whole and leaves memory on`. It says nothing of capture, which that file turned off.
- The same one word answers four other causes, which I ran on the same build (one offer each, same part): Bind listed no `capture`; Bind offered version 1 alone; a handle the client made up; Bind listed `capture` and no `infer` (there Bind does say it: `"unsupported":[{"operation":"capture","reason":"needs_inference"}]`). Each answered `{"request_id":"c-1","outcome":"denied"}` with the same log line. Count: 5 causes run (a sixth is added below), 1 word, 1 of them named at Bind.

The sentence that sends the developer the wrong way. `docs/portable-contract.md`, "The caller's action for each word", row `denied` (Find, Read, `reach`, `end`, `write`, `capture`): "Do not resend; the binding does not allow the request. Bind this gateway first if no Bind has bound it, or bind a new gateway if the binding should allow the request." My Bind was the one the contract asks for (version 2, `capture`, `infer`, `memory`), so "the binding should allow the request", and I bound a new gateway: the same two answers each time (3 more gateways, `off2` to `off4`, with the file set to the same value while the daemon ran; the daemon's log got no line on either change of the capture switch). The true cause stands elsewhere: in one sentence 700 lines further down, in "What the default branch's build serves" ("A binding stays without capture if the configuration read at Bind turned it off") and one of "Capture" ("Where capture is turned off, a form that is refused on that account answers `denied`"); neither the action row nor any answer or log line leads there. A developer who tests on a machine where capture is off (a user's own choice, and the README's way to keep an evening out of memory) reads a fault of the Bind into it.

Where it stands. `crates/portable-gateway/src/capture.rs`, the match arm `(_, "disabled") => CaptureOutcome::Denied`; Bind's `unsupported` is made in `crates/portable-gateway/src/lib.rs` (about line 775) from Bind's `operations` alone, `(asks_capture && !lists(INFER))`, though the contract says the configuration is read at Bind.

What I would change, smallest first:
1. In the action table, give `capture` its own clause in the row `denied`, as `reach`, `end` and `write` have one: "For a `capture` on a binding of version 2 whose Bind listed `capture`, `infer` and `memory` and whose answer named no `capture` under `unsupported`: capture is turned off for this workspace or the workspace is archived; no new Bind changes the answer; hand in nothing that is said meanwhile, and bind again once the user has turned it on."
2. Or let Bind say it with the member it already has: an entry of `unsupported` for `capture` with a reason of its own where the configuration read at Bind turned capture off. A client reads an unknown reason as not served, so an older client loses nothing. This tells the host no more than the `denied` does.
3. Let the daemon's log line on the user's file say whether it leaves capture on, as it says for memory.

Limits. One build, one host, capture turned off in the user's file, once before the daemon's start and once while it ran; and once more in the own file of a mapped project (`map1`, `map2`: the same Bind answer, `denied` for the offer and the work); I did not run an archive. The record: `~/research/outside/runs/off1-first.log`, `off2.log` to `off4.log`, `den-b.log`, `den-c.log`, `den-d.log`, `den-e.log`, each with its gateway's log beside it, and the step files under `~/research/outside/steps/`.

Added 04:46 UTC: a sixth cause of the one word. With `{ "memory": { "enabled": false } }` in the user's file (memory as a whole turned off) the same Bind answered the same capabilities with no `unsupported`, and the offer and the work answered `denied` (run `memoff`). There the daemon's log does name it: `2027-01-01T04:45:59Z daemon: the user's configuration file /.../cfg4/eidnara/eidnara.jsonc was read whole and turns memory off`. For the capture switch the log has no such line, which is the third change above.
