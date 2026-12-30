OUTSIDE explore: with the daemon stopped behind the launch's Bind, the prototypes' handshake answers after 5,002 ms and the tip's after 1 ms

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h352 (explore, system), for the source's statement O5.2; the run that `OUTSIDE-explore-handshake-wait` named as missing ("No daemon was slowed: the five seconds are read from the code and the default, and shown by no run"). Host x86_64, the second prototype's build (`c040af67d` on `eid-outside/eid-1/outside-h352-system`) and its daemon, which the seat started by hand on its own data root; store of about 1,000 rules. One run a row.

**What I did.** `rig/stalled.ts`: one server of the tool mode; a `ping` answered, so the launch's Bind is done; the seat's own daemon stopped with SIGSTOP; `initialize` sent and the time to its answer taken; the daemon let go on with SIGCONT. Afterwards `eidnara-host status` read `running`, `healthy`, and a selection read 23 of 23 lines back.

**What I saw** (`out/stalled.jsonl`, word for word):

```
{"opening":"0","from":"own","deadline_ms":"5000 (the default)","initialize_answered":true,"initialize_ms":1.1,"instructions_chars":0,"log_opening":null}
{"opening":"4096","from":"own","deadline_ms":"5000 (the default)","initialize_answered":true,"initialize_ms":5001.7,"instructions_chars":305,"log_opening":{"chars":305,"selected":null,"shown":0}}
{"opening":"4096","from":"block","deadline_ms":"5000 (the default)","initialize_answered":true,"initialize_ms":5001.9,"instructions_chars":305,"log_opening":{"chars":305,"selected":null,"shown":0}}
{"opening":"4096","from":"own","deadline_ms":"500","initialize_answered":true,"initialize_ms":501,"instructions_chars":305,"log_opening":null}
```

| the handshake | `initialize` answered behind | what it held |
|---|---|---|
| as at the tip (the variable unset) | 1.1 ms | no `instructions` |
| the gateway's own selection, the calls' default deadline | 5,001.7 ms | the guidance alone |
| the daemon's block, the same deadline | 5,001.9 ms | the guidance alone |
| the gateway's own selection, `--deadline-ms 500` | 501 ms | the guidance alone |

**What it says.** A daemon that does not answer costs the tip's handshake nothing: the server lists its two tools at once, and each later call meets its own deadline. It costs either prototype the whole deadline of a call, five seconds where the launch names none, and Claude Code 2.1.358 starts a headless run's first turn about two seconds in with neither the text nor the tools of a server that has not answered (`OUTSIDE-explore-handshake-wait`: present at 1,900 ms, absent at 2,100 ms). So a selection read inside the handshake under the calls' deadline can take from such a host what it has today, its retrieval for that turn, in the one moment in which the store is slow. This is a twelfth thing that the selection must not do, and both prototypes do it as they stand.

**What I would change, if the selection lands.** A bound of the selection's own, apart from `--deadline-ms` and well under the smallest wait of a host, behind which the server answers the guidance alone; or the selection read outside the handshake's answer, ahead of the first `initialize`, with the same bound.

**Limits.** The daemon was stopped whole; a store that is slow under a daemon that answers other routes was not made. I did not run Claude Code against the stopped daemon: with a real client the stop cannot be laid between the launch's Bind and its `initialize`, so the two halves are joined from two runs.

**Behind this run the prototype got that bound.** A third commit on the branch gives the selection 500 ms of its own, whatever the calls' deadline is (`OPENING_MS` in `crates/portable-gateway/src/tools.rs`). The same run on its build (`out/stalled-bounded.jsonl`): the variable unset 1.1 ms; the gateway's own selection 502.7 ms, the guidance alone, `"selected":null`; the daemon's block 501 ms, the guidance alone. With the daemon going on, both selections read 23 of 23 lines back as before. So the twelfth point is met by the branch's head inside Claude Code's wait of about two seconds, at the price that a store whose selection takes longer than the bound gets the guidance alone: at the slopes measured, the daemon's block passes 500 ms near 2,800 rules and the gateway's own near 4,000, which is the slope carried on and no run.
