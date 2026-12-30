OUTSIDE explore: behind a daemon of another build the memory tools tell the model "internal error" and "the daemon is not running", in 108 of 108 refused sessions; a prototype of 40 lines makes them name the cause

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h302 (explore, system), host x86_64, 30 December 2026. The same grid as in `OUTSIDE-explore-refusal-knows-no-direction.md`: the Pi and the OpenCode plugin of build A in a scripted session against a running daemon of build B that `host.connection_file` names, 81 ordered pairs of nine builds (eight tags and the default branch at `a611e993f0d3`), two runs each, which agree in every cell.

**What I saw.** In the 54 pairs that the wire word refuses, the person is told the cause once, by the notice ("... is of another build (incompatible_daemon) ..."). The model is told something else. Each session scripted one `eidnara_memory` create and two `eidnara_search` calls, and in all 54 pairs and both harnesses, 108 sessions, the tool results that reached the provider read, word for word:

```
eidnara_memory (create):  Error: Memory hit an internal error; see the plugin log.
eidnara_search:           Error: Memory is unavailable because the daemon is not running.
eidnara_search (second session):  Error: Memory is unavailable because the daemon is not running.
```

while the three tools stay registered in every request (`eidnara_memory`, `eidnara_note`, `eidnara_search`) and the daemon's own build answers `status` with `"state":"running","reason":"healthy"` before and behind each session. The plugin's log holds the true cause beside it:

```
memory kernel.commit failed as invalid:internal: no route was asked for: daemon is of another build: its wire word is not this build's
rust session ... pass declined: discovery_declined (Error: no route was asked for: daemon is of another build: its wire word is not this build's)
```

The command, for one pair (plugin of `eidnara-2026.12.28.4`, daemon of `eidnara-2026.12.27.2`): `p-pair.sh r7 r3` on my branch; the record is `out/P/r7-r3-pi.json` and `out/P/r7-r3-oc.json`, and the count over all pairs is `sort | uniq -c` over the three fields of the 162 records: 54 and 54 with the three lines above, 27 and 27 with `"outcome":"applied"` and a found rule.

**Why it matters.** The model reads the tool's answer, not the notice. "The daemon is not running" is false here, and a model that passes it on sends the person to start a daemon that runs; "internal error; see the plugin log" names a fault of the product where the cause is an install of two ages. The second sentence is also what a later turn of the same session keeps: the notice is shown once.

**Where it stands (the tip).** `packages/opencode-plugin/src/hooks/context/module-transport.ts:2217` throws `no route was asked for: <detail>` for a daemon whose word `evaluateWire` refuses. `packages/opencode-plugin/src/shared/kernel-client/client.ts` (the tail of `invoke`, about line 570) then maps what it caught: `unconfirmedDaemonOf(error)` to `unavailable:daemon_unconfirmed`, `isDaemonAbsent(error)` to `unavailable:daemon_absent`, everything else to `invalid:internal`. A daemon that `host.connection_file` names has no `state`, so `unconfirmedDaemon` returns nothing for it (its own comment says so), and the refusal falls to `daemon_absent` on a read and to `invalid:internal` on a write. The two sentences are `packages/opencode-plugin/src/shared/kernel-client/state.ts:151` and `:226`. The table already holds a state whose sentence is read at each use for the managed case (`unavailable:daemon_unconfirmed`, `buildRefusalAdvice()`), and the notice's own sentence stands in `start-notice.ts:181`.

**What I would change, and the prototype.** One more branch in that mapping: an error that carries the word's refusal (the code `incompatible_daemon` with no `state`, also behind the transport's own refusal of later calls) becomes a state of its own whose tool sentence names the cause and neither side, since the notice is what says which side is behind (`OUTSIDE-explore-refusal-knows-no-direction.md`). No new wire name is needed; the state is minted by the client as `daemon_absent` is. The prototype is on my branch (commit `de519ea95`, its sentence reworded in `a77583f3d`), 40 lines added and 4 removed in four files of `packages/opencode-plugin/src/shared` (`host-lifecycle/unconfirmed-daemon.ts`, `kernel-client/state.ts`, `kernel-client/client.ts`, `memory-mark-command.ts`, which counts the new state among those a repeat cannot tell) and one test beside the tree's own for a refused start (`a named daemon of another build is daemon_of_another_build for a write and a read, also behind the transport's own refusal`); the vocabulary test's list of client-only states gains the name. `tsc`, `biome check`, the 7,029 tests of `packages/opencode-plugin` (2 skipped, 0 failed) and the 1,596 tests of `packages/pi-plugin` pass; the old mapping fails the new test.

Measured with the patched plugin of the tip against all nine daemons, both harnesses, two runs a pair (one with each wording): at the seven daemons of another word all 42 tool results (a create and two searches in 14 sessions) read

```
Error: Memory is off in this process: the daemon that host.connection_file names is of another build than this install. Bring both to one release and call again.
```

where the unpatched plugin said "internal error" once and "the daemon is not running" twice a session; at `.29` and at the tip the create is applied and the search finds the rule, as before. The notice is unchanged.

**Limits.** The daemon was always named by `host.connection_file` (the managed start was not run, where `daemon_unconfirmed` is said to answer); `eidnara_note` was not called in a refused pair; debug daemons with a development payload.

Records: `~/research/outside/h302/out/P/` and `out/P-summary.txt`; the same on the branch `eid-outside/eid-1/outside-h302-system` under `outside/h302/`.
