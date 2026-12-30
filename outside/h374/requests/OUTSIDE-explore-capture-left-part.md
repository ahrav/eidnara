OUTSIDE explore: a part that was handed in waits for a `work` of its own host session, so a host that binds one host session a harness session loses the last message of a session that ended, or of the second of two sessions that end together

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h374 (explore, system; O5.2), host x86_64. Build: the head of `eid/eid-1/2167-gateway-serves-capture`
(`cd8a1ac191`); Claude Code 2.1.358; a scripted model. Branch `eid-outside/eid-1/outside-h374-system`, `outside/h374/`.
The host is the hook program of the finding `OUTSIDE-explore-hook-capture`: it hands a typed text in at the harness's
`UserPromptSubmit` and asks for the leased work at `Stop`.

**What I saw.** The contract (the branch's section Capture) says: "A provider makes work from the parts that were
handed in under the binding's workspace, principal and host session", and the build "holds one lease at a time for the
bindings of one workspace and principal". The natural host session for a hook is the harness's own `session_id`. Under
it, three ordinary endings leave a typed rule handed in (`accepted`) and never read, with no word to anyone; under one
host session name for every session of the project, none of the three does.

| Cell | What happened | Host session | Find for the rule afterwards |
| --- | --- | --- | --- |
| `cap-11a-left` | session A hands "The scheduler of this project is called h374quebec." in and ends before any `work` (as a killed process or a closed terminal would); session B then runs and asks `work` | the harness's `session_id` | `"results":[]`, `complete`: B's piece held B's own part alone |
| `cap-11c-resumed` | session A is resumed by its id (`claude -p --resume 46691894-…`) and asks `work` | the same | found: one piece of two messages (the left one and the new one), `User stated: The scheduler of this project is called h374quebec.` |
| `cap-11b-left-fixed` | as `cap-11a-left`, with "… h374romeo." | one name, `claude-code` | found: B's `work` took A's part |
| `cap-16-two` | two sessions of one project at once; A's model takes 4 s over its piece (`H374_INFER_DELAY_MS=4000`); B hands its rule in 1.5 s after A and asks `work` 76 ms later | the harness's `session_id` | A's rule found; B's ("… h374whiskey.") `"results":[]`: B's `work` answered `idle` while A's lease stood, and B ended |
| `cap-16b-two-fixed` | the same two sessions | one name, `claude-code` | both found: B's `work` answered `idle`, and A's loop, which asks until `idle`, took B's part as a second piece (`"pieces":["taken","taken","idle"]`) |

The hook's lines of `cap-16-two` (`records/hooklog/cap-16-two.jsonl`), times in UTC:

```text
{"at":"22:16:53.248","event":"UserPromptSubmit","session":"6facbe3e","ms":18,"offer":"accepted"}
{"at":"22:16:54.747","event":"UserPromptSubmit","session":"1cf797a1","ms":17,"offer":"accepted"}
{"at":"22:16:54.823","event":"Stop","session":"1cf797a1","ms":12,"pieces":["idle"]}
{"at":"22:16:53.327","event":"Stop","session":"6facbe3e","ms":4180,"pieces":["taken","idle"]}
```

and afterwards `{"word":"h374victor","n":1}`, `{"word":"h374whiskey","n":0}`.

`idle` tells the host nothing here, and it is not meant to: "`idle` […] says that the provider hands this binding no
work now and nothing of whether every part was read". A host that asks once, as a hook at `Stop` does, cannot tell "no
part of mine waits" from "my part waits behind another binding's lease". The branch's document adds what then becomes
of the part: "A part that has waited more than seven days for extraction can expire unread."

**A third ending, the host's own: no Bind to be had.** With sixteen bindings held on the daemon (`bun rig/hold.ts 16
25`, each a plain gateway's), the hook's Bind answered `daemon_busy` after about one second (cell `cap-15-busy`:
`"UserPromptSubmit","ms":2018,"bind":{"refusal":"daemon_busy"}`), the run printed its answer and exited 0 after 5.3 s,
and the rule was neither handed in nor stored. The same with the daemon stopped: `daemon_unreachable` in 9 ms. Each
running tool-mode server holds one of the sixteen, so a person with many sessions open reaches this by ordinary use,
and a person who uses Claude Code alone has no harness that starts the daemon after a reboot (the README: "The gateway
starts no daemon"). With a spool of about 25 lines in the hook (`H374_SPOOL=1`: a part that found no Bind is written to a
file of mode 0600 and handed in ahead of the next part), both heal at the next submit (cells `cap-17-busy-spool`,
`cap-18-down-spool`: `"spooled":"cc:…"`, then `"from_spool":{"parts":1,"accepted":true}`, and a Read answers `User
stated: The tracer of this project is called h374uniform.` and `… the indexer … h374zulu.`).

**Where it stands.** In the product, nowhere as a fault: the session's own parts alone is KTD9 (c) of the M7
specification, chosen so that two contract sessions of one workspace do not read each other's queued parts, and the
one lease is its sentence too. The cost falls on a host whose harness sessions are short and many, which is every
headless run and every second terminal.

**What I would change.**

- In the contract's section Capture or in the reference host of T5 (#2196), one sentence for hosts: a host whose
  harness sessions can end between an `offer` and its `work` binds every session of the project under one host session
  name, asks `work` until `idle` at each turn's end, and keeps what it could not hand in until a Bind succeeds. The run
  shows each of the three is needed and that together they suffice for these five endings.
- A question for the lead: whether `idle` should stay silent about the binding's own waiting parts. A word that says
  "parts of this host session wait" would let a one-shot host ask again; the contract's "`idle` and `unavailable` name
  no cause and hold no count" rules it out today, for the reason that the specification gives (a host may tell that
  the provider is busy, and nothing of what the others hold). A count of the binding's own parts tells nothing of
  another binding.

**Limits.** A scripted model with a wait of 4 s in the place of a real one; headless runs; each cell once; the seven
days were read in the branch's document and not waited for. The hook's fixed host session was run with two sessions at
once, not with more.
