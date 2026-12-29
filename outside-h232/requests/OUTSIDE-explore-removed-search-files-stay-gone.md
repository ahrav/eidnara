OUTSIDE explore: a data home whose search files were removed, or that was put back from a copy of `eidnara` alone, never builds them again, no `eidnara-host search` command brings them, and every erase then stays `pending`

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h232 (explore, system), host x86_64 (`uname -m`), 29 December 2026. Build and setup as in `OUTSIDE-explore-table-1.md`: the default branch's tip `ba46d9455779fb2c7b0469fa9c33a35ba46bbba5`, release build of the daemon's fixture host with the production query route over the built payload, real Pi 1.10.0 and OpenCode 1.19.6, scripted peers. The state is the stopped copy of my simulated day (`state0`): a current search projection of 130 occurrences, its family under `search-families/<id>/`, its lifecycle record under `search-lifecycle/`, and, inside `eidnara`, the seed of that build (`eidnara/lifecycle/generations/<id>/`) and the selection (`eidnara/lifecycle/search-profile.json`: `{"schema":1,"current":"2d9ee8e4..."}`).

**What the documents say.** `docs/search-projection.md`, l.6: "The kernel stays the canonical authority; the projection is a rebuildable derived family", and of its record: "Absent: No projection exists. Installed admission records let the slice loop record the first build". The README names the two directories as "the search files built from that memory" ("Removing what Eidnara stored") and gives the backup's road for one directory alone: "Close every harness and stop the daemon before you copy `$XDG_DATA_HOME/eidnara`, and before you put a copy back", with "`search-families` and `search-lifecycle` beside it where they stand" to be kept "out of a backup that runs by itself". So a person who removes the search files to have them built anew, and a person who puts a copy of `eidnara` back on a data home that has no search directories (a new machine, or behind "Removing what Eidnara stored"), both expect a rebuild from the Kernel.

**The runs.** Each on an equal copy of `state0` under a data root of its own, the places named removed while no daemon ran, then one start of the same build:

| lab | removed before the start | the daemon's log behind the start | `eidnara-host search status` behind 60 to 240 s |
|---|---|---|---|
| f1 | `search-families`, `search-lifecycle` | `search lifecycle did not advance: replacement contract mismatch: old selection differs from intent; reconcile: No such file or directory (os error 2)`, and 61 s later `search lifecycle did not advance: every episode of the allowance is consumed` | `"admission":{"reason":"no_family","state":"refused"}`, `"rebuilds":{"completed":0,"recorded":1,"renewed":0}`, record `intent`, cause `Registration`, episodes 3 of 3 consumed |
| f12 | all but `eidnara` and OpenCode's own directory (a copy of `eidnara` alone put back) | the same two lines | the same |
| f9 | `search-families` alone | `search lifecycle did not advance: No such file or directory (os error 2)` | `no_family`, `"rebuilds":{"completed":0,"recorded":0,"renewed":0}`, the old record `current` |
| f10 | the two directories, the seeds (`eidnara/lifecycle/generations`) and `eidnara/lifecycle/search-profile.json` | `search lifecycle rebuild completed: attempt=registration-58cae7d7... consumer=search-projection cause=Registration target=171 elapsed_ms=180` | `admitted`, record `current`, `lag_commits` 0, within 15 s |

So the Kernel can rebuild the whole projection in 180 ms (f10), and does not where the selection file inside `eidnara` still names the family that is gone (f1, f12) or the record does (f9).

**No command brings it back.** In the state of f1 (lab f8, the daemon up), in this order:

```
$ eidnara-host search rebuild
{"kind":"terminal","terminal":"not_current"}                                   exit=1
$ eidnara-host search disable
{"kind":"terminal","reason":"replacement contract mismatch: selection is unfinished","terminal":"refused"}   exit=1
$ eidnara-host search status
{"admission":{"reason":"recovery_required","state":"refused"},...,"record":{"consumer_id":"search-projection","deregistered":false,"state":"disabled","through":null}}
$ eidnara-host search recover --authorization h232-seat
{"kind":"terminal","reason":"replacement contract mismatch: recovery names another selection","terminal":"refused"}   exit=1
$ eidnara-host search abandon --operator h232-seat --reason test
{"kind":"terminal","terminal":"nothing_to_abandon"}                            exit=1
$ eidnara-host search rebuild
{"kind":"terminal","terminal":"not_current"}                                   exit=1
```

The `disable` that answered `refused` had set the record to `disabled`; behind it the status read `recovery_required` to the end of the run. These five are every command the README and `docs/search-projection.md` ("Disable and recovery") give an operator.

**What a person meets meanwhile.** The agent's search still answers, by the plugin's own scan, and says so: "Memory: the fused search route is unavailable (no_family); results come from the legacy snapshot scan." `/eidnara-status` in OpenCode has the line "Search admission: refused (no_family)". The block of a new session and the gateway's Find and Read answered as at the day's end (Find: `"outcome":"complete","freshness":"current"`). Neither line says what to do, and no document names this state.

**An erase can no longer end.** In the state of f1 (lab f11) `eidnara-host workspace erase-record` of the rule answered, 6 times of 6 for each of the two rules, over the README's own remedy (`search rebuild`, `search status`, the same command again):

```
{"cause":"search_projection","joined":[],"state":"pending"}          exit=1
```

The text is replaced in the Kernel each time (table A of part 1: 0 rows hold it), and no family file stands under the data root at all; what stands is the seed of the first build inside `eidnara`, which holds no occurrence. The README sends a `pending` with this cause to `search rebuild` and, behind `not_current`, to "Disable and recovery", which is the dead end above. So on such a home the command that "exits 0 for `done` alone" never does.

**Where it stands in the code.** `crates/daemon/src/search_replacement/selection.rs:486`: where the selection file (`read_search_current`, `SEARCH_PROFILE_NAME` of `crates/host-runtime/src/generation.rs:45`) names a generation that is neither the intent's `selected_generation` nor the staged seed, the build ends `BuildError::Invalid("old selection differs from intent")`. A record that was removed is a new `Registration` whose `selected_generation` is `unregistered`, and the seed it stages is of today's tip, so the old selection matches neither, three episodes long. Nothing asks whether the family that the selection names still stands.

**What I would change.** The owner reads a selection whose family directory does not stand, beside a record that is absent, as no selection: there is nothing left to reconcile, and the registration's build goes on, as it does in f10. For f9 (the record stands and its family is gone) the same reading gives a rebuild with the cause that a damaged family has today (`Corruption`, which a copied home gets and which rebuilt in 205 to 212 ms in my labs). `eidnara-host search rebuild` would record a rebuild on such a home in place of `not_current`. The README's backup sentence then holds as written, with or without the two directories in the copy.

**What this leaves unestablished.** One state, one start a lab; f1 was watched for 4 minutes, f12 for 3, f9 and f8 for 1 to 4. The fixture host stood in for the installed daemon: it installs the search admission records at its start by itself, where an installed product needs `install-search-admission`, so on a real home that was put back from `eidnara` alone the first stop may be the missing records, ahead of this one. I wrote a test for it in `crates/daemon/tests/workspace_lifecycle/projection.rs` and took it out again: in that test's in-process daemon a plain restart on a kept home did not reach a current family either, so the test did not isolate the fault (`~/research/outside/failed/projection-test-not-kept.md`). I did not find this state in the lines of the earlier seats' bets (h144, h155, h179, h212 and h221 copied or restored whole roots, or cut the index under a running gateway); the lead knows whether one of them met it.

Evidence on this host: `~/research/outside/evidence/lab-out/f1`, `f8`, `f9`, `f10`, `f11`, `f12` (each step's answer with every command line and its output), and the logs quoted above under `~/research/outside/evidence/logs/`.
