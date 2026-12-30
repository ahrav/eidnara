OUTSIDE explore: a plugin and a daemon of two builds refuse each other with one sentence that knows no direction, and in 20 of the 54 refused pairs it sends the person to put the older daemon in the newer one's place; a list of the earlier releases' words gives it one with no change to the wire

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

**What the word cuts and what it protects, measured.** The word is the SHA-256 of a document of 638 KB. It differs at each of the six tags that hold it (the tip shares that of `.29`), and 532 of the 3,619 commits between `contract-release-1` and the tip touch the document, so two builds of the default branch a day apart rarely share a word. I switched the check off in the plugin (one line in `evaluateWire`, `packages/opencode-plugin/src/shared/host-lifecycle/compatibility.ts:99`, an instrument kept beside the harness) for the plugins of the tip and of `.27.2`, and ran each against all nine daemons, 18 pairs, 15 of them refused as shipped.

- At the seven daemons that hold a word (`.27.2` to the tip), 14 pairs, I found nothing that the refusal protects. The session above completes in both harnesses. A typed sentence stands in the capture queue of the daemon's test fixture behind the first turn, in Pi and in OpenCode (joint C). A Pi session of 16 turns at a window of 20,000 tokens, folded by the fixture's deterministic summarizer, leaves turn by turn the trace of that fixture's own build (joint F); in OpenCode the turn at which a fold lands varies between two runs of one pair, and the session ends in the same state in every pair (3 messages, the same history, the same five marks).
- At the two daemons that hold no word (`contract-release-1`, `.27`), 4 pairs, the refusal protects a typed sentence. The session, the tools and, in Pi, the fold work there as with the daemon's own plugin, but behind two typed turns the fixture's capture queue holds no row of the user: in Pi one row, the assistant's answer, where the daemon's own plugin leaves four; in OpenCode none where it leaves the user's. Two runs each, the same both times. Nothing in the session says so. The word came in with the release that changed how a typed line reaches the daemon, and for the plugins from that release on a daemon without a word is refused, which is what keeps this loss out of the field.
- The two plugins that predate the word complete the session on all nine daemons as shipped, with the typed sentence queued at every fixture, and a longer walk of the memory and note tools (create, get, revise, search, archive, search, note write, note read; `h302-p2-pi.ts`) gives the same eight answers in all 27 unrefused pairs.

So between any two of the seven builds that hold a word, the 40 refused cells, the refusal is the one-build rule doing what section 1 says it must, and in the 11 of them that I ran with the check off no session met a difference; in the 14 cells of a later plugin at a daemon without a word it keeps a real loss out, measured in 4.

**Where it stands.** `packages/opencode-plugin/src/shared/host-lifecycle/compatibility.ts:99` (`evaluateWire`), `start-notice.ts:181` (`NAMED_DAEMON_OF_ANOTHER_BUILD_NOTICE`), `unconfirmed-daemon.ts` (`UNCONFIRMED_DAEMON`, `OTHER_INSTALL_REMEDY`), `hooks/context/module-transport.ts:2217` (the route is not asked for), and the daemon's `status` with `remediation: align_versions`.

**What I would change, and the prototype.** The word orders nothing, and it need not: the words of the releases before a build are known when the build is made. A build that carries them can order a daemon against itself for this one sentence, with no version on the wire and no change to a name, literal or shape of it. A word on the list is an earlier release's; a daemon that names no word is from before the word; any other word is a later release's, or a build of no release. The prototype is on my branch (commit `a77583f3d`): `release/earlier-wire-words.json` holds the six words by tag, each the SHA-256 of that tag's `docs/host-wire-protocol.md`; `daemonAge` in `compatibility.ts` reads it; `start-notice.ts` gains a second notice; and `module-transport.ts` hands the age through both plugins' `onForeignDaemon`. 56 lines added and 12 removed in six source files and the data file, with two tests; `tsc`, `biome check`, the 7,031 tests of `packages/opencode-plugin` and the 1,596 of `packages/pi-plugin` pass.

Measured, Pi and OpenCode, one run a pair. The patched plugin of `.28.4`, carrying the four words before it, says the sentence above at the six earlier daemons, and at the daemons of `.29` and of the tip it says:

```
Eidnara is off in this process: the daemon that your host.connection_file names is of a build that this install does not know, as a newer release is (incompatible_daemon). Update this install to the daemon's release and open the harness again. Or, to go back, stop the daemon where it was started and start this install's there.
```

The patched plugin of the tip says the sentence above at all seven earlier daemons. So in the 15 refused cells I ran, the sentence names the side that is behind, and by the list's construction it does in all 54 for builds of a tag: 34 with the old words, 20 with the new. What the list cannot know is a build of no release: its word is on nobody's list, so it reads as "does not know, as a newer release is" also where it is the older one, which is why the sentence hedges and gives the way back beside the update. The release step gains one line, the tag's word into the file. I left the lifecycle side as it is (`align_versions` of `status` and `start`, the silent way back of `restart`, the managed start's "It can be from before an upgrade"); the same list would serve there.

**Limits.** Two runs a pair at joints P, P2, L, C and F with the shipped plugins, which agree in every cell, and for the four pairs without a typed row; one run for C and F in OpenCode, for the other pairs with the check off and for the patched plugins. In joints P and L the daemon was a debug build with a development payload and no harness runtime; in joints C and F it was the daemon's test fixture, whose queue filled and whose deterministic summarizer folded, and no queued sentence was read into a memory in any pair, so a pair that works here was shown to queue and to fold and not to capture. The daemon was always named by `host.connection_file`; the managed start, in which a plugin starts or replaces the daemon of its own install, was not run (no installed payload on this host). OpenCode ran as `opencode serve`, so I read its notice in the plugin's log and not in a terminal.

Records: `~/research/outside/h302/out/` in `records.tar.gz`: `P/` (162 session records and 81 walks of the first run, and the 36 of the two plugins with the check off), `L/` (81 lines), `P2/` (27), `C/` (99), `F/` (45), `CF/` (45), with one line a pair in `P-summary.txt`, `C-summary.txt`, `F-summary.txt` and `CF-summary.txt`; scripts under `harness/`; the same on the branch `eid-outside/eid-1/outside-h302-system` under `outside/h302/`.
