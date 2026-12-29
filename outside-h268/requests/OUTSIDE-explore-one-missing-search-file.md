OUTSIDE explore: every start rebuilds the whole search family from the Kernel in a third of a second, and one missing search file still leaves the search dead (11 of 18 removals; 2 with no command that brings it back)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h268 (explore, system), host x86_64 (`uname -m`), 29 December 2026. Build: the default branch's tip `bdfe76a8f02818edee0f6c39e2c1dd7e9b5bc744`, release profile (`cargo build --release --locked -p daemon --example direct_host_fixture --features direct-host-fixture` for the daemon of the labs, `-p daemon --bin eidnara-host` for the commands and the gateway), started by the e2e package's `HermeticHostStack` with the production search route over the payload of `bun run payload:release` (after seat h232's lab), real Pi 1.10.0 and OpenCode 1.19.6, a scripted model on loopback. The root is my scripted week's stopped state (`state0`: 30 rules, 10 corrections, 5 stale marks with a newer rule, 5 erased memories, one deleted session, one project's memory deleted; Kernel tip 455, 402 search rows). Rig, mutation scripts and every step's output: `~/research/outside/h268/` and the branch `eid-outside/eid-1/outside-h268-system` under `outside-h268/`.

**What a start does by itself (the control, lab `ip`: a copy started, stopped by its own shutdown, started again where it lies, nothing touched between).** The daemon's log of the second start:

```
2026-12-29T15:48:35Z daemon: search lifecycle admission closed: the local embeddings lane is not ready: starting
2026-12-29T15:48:40Z daemon: search lifecycle rebuild required: CatchUpHoldLost
2026-12-29T15:48:40Z daemon: search lifecycle rebuild completed: attempt=rebuild-search-projection-8 consumer=search-projection-8 cause=CatchUpHoldLost target=460 elapsed_ms=314
```

So the family's database, its certificate, its seed and the selection file are all written anew at every start, from the Kernel, in 314 ms here (a copy's first start says `Corruption` in place of `CatchUpHoldLost`: 330 ms, five controls). `docs/search-projection.md` says so ("A restart ends the selected family's hold"). The old files are of no use to the new family: with the old family's vectors emptied (`DELETE FROM occurrence_vectors`, lab `is06`) or its retirement dispositions emptied (`is18`) the start reads `CatchUpHoldLost` as the control does and ends at the same 278 embedded vectors.

**And yet the same start needs the old files to be there.** Each row is one lab: a copy of `state0` started once, stopped by its own shutdown, ONE thing removed or damaged where the root lies (`lab/muts/<name>.sh`), started again, the status read 10 s later and again behind the readers' pass about 3 minutes later (`lab-is<NN>/out/10.ts.json`, `surfaces/is<NN>.json`). The same eighteen were also run as a copy started once (`s01` to `s19`), with the same outcome in every row.

| lab | what was removed or damaged with the daemon stopped | the daemon's line at the next start | search 3 min later |
|---|---|---|---|
| is04 | the family's `search.sqlite` cut to 0 bytes | `rebuild required: Corruption`, completed in 333 ms | admitted, current |
| is05 | one 4,096-byte page of it overwritten with random bytes | `Corruption`, 325 ms | admitted, current |
| is06 | its `occurrence_vectors` emptied | `CatchUpHoldLost`, 328 ms (not noticed; replaced anyway) | admitted, current |
| is07 | its full-text table `lexical` emptied | `Corruption`, 314 ms | admitted, current |
| is08 | its `payloads` emptied | `Corruption`, 328 ms | admitted, current |
| is18 | its `retirement_dispositions` and `retirement_receipts` emptied | `CatchUpHoldLost`, 333 ms (not noticed) | admitted, current |
| is19 | its `projection_checkpoint` row removed | `Corruption`, 331 ms | admitted, current |
| is01 | the family's `search.sqlite` removed | `did not advance: replacement contract mismatch: selected database missing` | refused `no_family` |
| is02 | `search-families/` removed | `did not advance: No such file or directory (os error 2)` | refused `no_family` |
| is03 | the family's `bootstrap.json` removed | `did not advance: No such file or directory (os error 2)` | refused `no_family` |
| is09 | `search-lifecycle/` removed | `did not advance: source hold names a consumer that is not registered`, later `every episode of the allowance is consumed` | refused `no_family` |
| is10 | `search-lifecycle/intent.json` made unreadable (`{not json`) | `did not advance: malformed record` | refused `recovery_required` |
| is11 | `eidnara/lifecycle/search-profile.json` removed | `did not advance: replacement contract mismatch: completed selection missing` | refused `no_family` |
| is12 | `eidnara/lifecycle/generations/` (the seed) removed | `did not advance: native payload invalid: generation directory is missing or insecure` | refused `no_family` |
| is13 | the seed's `search.sqlite` cut to 0 bytes | `did not advance: native payload invalid: file size diverges from the manifest` | refused `no_family` |
| is14 | the seed's `manifest.json` removed | `did not advance: native payload invalid: generation manifest is missing` | refused `no_family` |
| is15 | `search-families/` and `search-lifecycle/` removed (seat h232's case) | `source hold names a consumer that is not registered`, later `every episode of the allowance is consumed` | refused `no_family` |
| is16 | all four removed: families, lifecycle record, seed, selection file | the same two lines as is15 | refused `no_family` |

7 of 18 come back by themselves, and all 7 are damage INSIDE the family's database. 11 of 18 stay dead: every case in which a file or directory of the projection is gone or cannot be parsed. `is16` differs from what seat h232 reported for the product's own daemon on its root `h4` ("the projection comes back"): here, on the fixture host, a root with all four removed registers anew and then stops at the Kernel's source hold of the old consumer. I did not run `is16` on the product's own daemon.

**What the surfaces give in the dead state (11 labs, word for word the same in each; `surfaces/s01.json` against the control `surfaces/c1.json`).** The block of a new Pi and a new OpenCode session, every page of `/eidnara-memory-mark list`, and each of 16 Finds and 23 Reads through `eidnara-host gateway` under versions 1 and 2 read as in the control, line for line. The agent's search tool answers all 21 searches from the stored rows and says so in its first two lines:

```
Memory: the fused search route is unavailable (no_family); results come from the legacy snapshot scan.
Memory: a search consumer is behind recent changes. These results are read from the canonical tip and include them.
```

No erased, corrected or stale-marked value came back in any of them (0 of 9 such queries a lab). `/eidnara-status` reads `- Search admission: refused (no_family)` in OpenCode and `- Memories: 34, 4+ by search alone (5 marked stale) (stale)` in Pi. So a person who asks is told; nobody is told why, or that one command would mend it. And one thing stops working: an erase cannot finish. On each dead root `eidnara-host workspace erase-record ... --key mem_481d00e2e3950c2bd4b39cbe5260dced` answered `{"cause":"search_projection","joined":[],"state":"pending"}`, exit 1, and it stays there for as long as the projection is dead.

**What an operator's commands do on each dead root (labs `ops01`, `ops03`, `ops10`, `ops11`, `ops12`, `ops16` and the control `opctl`; `lab-<name>/out/20.ts.json` holds every command line and its output).**

| root | `eidnara-host search rebuild` | then `search disable`, `search recover --authorization h268-seat` | the erase behind them |
|---|---|---|---|
| control | `recorded`, current 8 s later | `recorded`, current | `done` |
| family database removed | `recorded`, current 8 s later: `rebuild completed: attempt=rebuild-search-projection-8 ... cause=OperatorRequest target=460` | `recorded`, current | `done` |
| selection file removed | `recorded`, current | `recorded`, current | `done` |
| seed removed | `recorded`, current | `recorded`, current | `done` |
| `bootstrap.json` removed | `recorded`, and the status still reads `did not advance: No such file or directory (os error 2)`, now as `intent` | recover: `{"kind":"terminal","reason":"No such file or directory (os error 2)","terminal":"refused"}` | `pending` |
| lifecycle record unreadable | `{"kind":"terminal","terminal":"not_current"}`, exit 1 | disable: `the control record is unavailable: malformed record`; recover: `not_disabled` | `pending` |
| all four removed | `not_current`, exit 1 | recover: `recorded`, current (`recovery-search-projection-1`, checkpoint 463 = tip 463) | `pending`, now with `"cause":"claim_artifacts"` |

So for three of the removals the Kernel-side rebuild works at once when an operator asks for it: the daemon holds everything the rebuild needs and does not start it. For two (the certificate gone, the record unreadable) no documented command brought the search back in my run; seat h232 found the same for its case `is15`.

**Where it stands in the code.** `rebuild_cause` (`crates/daemon/src/search_lifecycle_owner.rs:2061`) gives a Current family's refusal a rebuild only where `damages_family` (`crates/daemon/src/search_replacement/selection.rs:1398`) calls the error integrity damage of the family's own store, connection or rows. A file that is gone arrives as another error and falls to `SliceOutcome::Blocked`: `BuildError::Io` (NotFound) from `open_directory` and `certificate_bytes` in `open_family` (`selection.rs:714-728`), `BuildError::Generation(NativePayloadInvalid)` from `GenerationStore::validate` (`selection.rs:758`), `BuildError::Invalid("selected database missing")` (`selection.rs:762`), `BuildError::Invalid("completed selection missing")` (`selection/recovery.rs:268`). The tree's own test `only_integrity_damage_to_the_family_counts_as_damage` (`selection.rs:1481`) holds the split as it is, so it is a decision, and the document's sentence for it is "Kernel errors and operator-repair refusals report the slice blocked".

**What I would change (the idea, with a prototype behind it in `OUTSIDE-explore-search-files-prototype.md`).** The projection is called "a rebuildable derived family", every start already throws the family away and builds it from the Kernel, and the operator's `search rebuild` shows that the build needs none of the old files. So a Current record whose family, certificate, seed or selection file is gone should earn the rebuild that a damaged database earns (`Cause::Corruption`, or a cause of its own), and an unreadable record or a missing certificate should have one documented command. That makes the rule one sentence: nothing under `search-families`, `search-lifecycle` and `eidnara/lifecycle/generations` has to be kept, backed up or restored in step with the rest.

**Limits.** One run a lab, on the tree's fixture host (the search lifecycle owner, the seed, the family and the embedding lane are the product's; the admission records are the fixture's, which installs them at each start, so removing `search-admission` showed nothing: lab `s17`). The dead state was watched for about 3 minutes; an Intent's deadline is 4 hours (`"deadline"` minus `"recorded_at"` = 14,400,000 ms in `search-lifecycle/intent.json`), and I did not wait for it or set it back. Each lab's readers ran while 17 other labs ran on the host (load average 3 to 6 on 96 cores). Not run: the product's own daemon; a root larger than this week's 402 search rows; a removal while the daemon runs.
