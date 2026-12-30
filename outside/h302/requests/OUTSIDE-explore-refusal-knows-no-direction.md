OUTSIDE explore: a plugin and a daemon of two builds refuse each other with one sentence that knows no direction, and in 20 of the 54 refused pairs it sends the person to put the older daemon in the newer one's place

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h302 (explore, system), host x86_64, 30 December 2026. Nine builds: the eight tags and the default branch at `a611e993f0d3`. For each ordered pair (plugin of A, daemon of B) one scripted session in Pi 1.10.0 and in OpenCode 1.19.6 over the repository's mock provider (`packages/e2e-tests`, A's own `PiTestHarness` and `RustTestHarness.createWithHost`, A's built `dist`, A's `shm_native.node`), against B's debug `eidnara-host` started by `start --payload-dir` on a data root of its own and named to the plugin by `host.connection_file`. The session: a first turn, a create by `eidnara_memory`, an `eidnara_search`, a seeded statement by B's seeding mode, then a second process and session with a search for both. 81 pairs, two harnesses, two runs each that agree in every cell (`p-pair.sh`, `h302-p-pi.ts`, `h302-p-oc.ts` on my branch).

**The grid at this joint.**

| | pairs | what the session saw |
| --- | --- | --- |
| works | 27 | the 9 equal pairs; all 16 pairs whose plugin is `contract-release-1` or `eidnara-2026.12.27`, which hold no wire word and ask for none; `.29` with the tip both ways, whose words are equal |
| refused | 54 | every other pair: the plugin is of `.27.2` or later and the daemon's word is another or none |

In all 54 refused pairs, in Pi as a notice and in OpenCode in the plugin's log, word for word:

```
Eidnara is off in this process: the daemon that your host.connection_file names is of another build (incompatible_daemon). Stop it where it was started, start this install's there, and send your next message.
```

The session goes on without memory (no `<session-history>` lead, 0 passes served from the transform), and the daemon stays `running`, `healthy` by its own build's `status`.

**No direction.** The sentence names one side to change, the daemon, in all 54. In 34 of them the plugin is the newer part and the advice updates the daemon. In 20 the plugin is the older part (`.27.2` against six later daemons, `.28` against five, `.28.2` four, `.28.3` three, `.28.4` two), and the same advice puts the plugin's older daemon over a data root that a newer daemon has served. The lifecycle commands say the same without a direction. `eidnara-host status` and `start` of A at a running daemon of B (`l-pair.sh`, 81 pairs) answer in the same 54 pairs:

```
{"command":"status","ok":false,"state":"running","reason":"incompatible_daemon","remediation":"align_versions", ...}
```

and `restart` of A replaces B's daemon in 81 of 81 pairs (`"ok":true,"state":"running","reason":"started"`), also where A is the older build, with no word that this is a way back; `stop` of one build ends the other's daemon in 81 of 81.

Nothing a build publishes has an order. Across all nine builds `release/host-release.json` holds the same `versions.daemon` (`eidnara-host/0.1.0`), the same module versions and ranges (`0.1.0`, `[0.1.0, 0.2.0)`), the same `epochs` and the same `release.version`; `eidnara-host --version` prints `eidnara-host 0.1.0 (eidnara-host/0.1.0)` for each; the three store baselines (`crates/memory-store/baseline.sql`, `crates/storage/baseline.sql`, `crates/kernel/src/schema.rs`) are byte-equal. So the four older fences (daemon range, module ranges, epochs, store baseline) read "compatible" for all 81 pairs, and the wire word, which `docs/host-wire-protocol.md` section 1 defines as "no version, has no order", is the one thing that tells two builds apart. The managed start's own advice has the same gap: "The daemon that runs is not confirmed as this install's. It can be from before an upgrade." (`packages/opencode-plugin/src/shared/host-lifecycle/unconfirmed-daemon.ts`).

**What the word cuts, measured.** The word is the SHA-256 of a document of 638 KB. It differs at each of the six tags that hold it (the tip shares that of `.29`), and 532 of the 3,619 commits between `contract-release-1` and the tip touch the document, so two builds of the default branch a day apart rarely share a word. With the check switched off in the plugin (one line in `evaluateWire`, `packages/opencode-plugin/src/shared/host-lifecycle/compatibility.ts:99`, an instrument kept beside the harness), the plugins of the tip and of `.27.2` each complete the same session in both harnesses on all nine daemons, 18 of 18 pairs, 15 of which are refused as shipped; the two plugins that predate the word complete it on all nine as shipped, and a longer walk of the memory and note tools (create, get, revise, search, archive, search, note write, note read; `h302-p2-pi.ts`) gives the same eight answers in all 27 unrefused pairs, and a typed sentence stands in the capture queue of the fixture daemon of every build behind the first turn of each of those 27 pairs (joint C, `h302-c-pi.ts`). A session of 16 turns at a window of 20,000 tokens, folded by the fixture's deterministic summarizer, leaves the same trace of messages and marks for every plugin at one fixture as for that fixture's own build, in 45 of 45 runs, the two plugins with the check off among them (joint F, `h302-f-pi.ts`). So for these sessions the wire of all nine builds is one wire, and the refusal is the one-build rule doing what section 1 says it must, not a difference that the session meets.

**Where it stands.** `packages/opencode-plugin/src/shared/host-lifecycle/compatibility.ts:99` (`evaluateWire`), `start-notice.ts:181` (`NAMED_DAEMON_OF_ANOTHER_BUILD_NOTICE`), `unconfirmed-daemon.ts` (`UNCONFIRMED_DAEMON`, `OTHER_INSTALL_REMEDY`), `hooks/context/module-transport.ts:2217` (the route is not asked for), and the daemon's `status` with `remediation: align_versions`.

**What I would change.** The smallest thing that gives the sentence a direction without giving the wire a version: let a build publish, beside its word in `connection.json` and `host.status`, when its source was fixed (the commit's time, or the release's name where the build is a tag's), compared for nothing but the wording of this one notice and of `status`. Then the 34 pairs read "the daemon is older than this install: stop it where it was started and start this install's", and the 20 read "the daemon is newer than this install: update this install, and leave the daemon", and `restart` of an older build over a newer daemon can say that it is a way back. I did not build this: section 1 rules out "a version field, numbered revision, negotiation, or skew path", and whether a time that orders two builds for a sentence alone falls under that rule is yours to say. The measurement stands by itself: 20 of 54.

**Limits.** Two runs a pair at joints P and L, one for the longer tool walk and for the check switched off; debug daemons with a development payload and no harness runtime, so the daemon's own model calls (capture, summaries, review) ran in no session, and a pair that "works" here was not shown to capture or fold. The daemon was always named by `host.connection_file`; the managed start, in which a plugin starts or replaces the daemon of its own install, was not run (no installed payload on this host). OpenCode ran as `opencode serve`, so I read its notice in the plugin's log and not in a terminal.

Records: `~/research/outside/h302/out/P/` (162 session records and 81 walks), `out/L/` (81 lines), `out/P2/` (27), `out/P-summary.txt`; scripts under `harness/`; the same on the branch `eid-outside/eid-1/outside-h302-system` under `outside/h302/`.
