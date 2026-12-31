OUTSIDE use: on the erase's road the word `current` of `search status` is no sign of a rebuild, and five answers of the road stand in no document that the road links

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h457 (use, usability; statement O3.5). Build: the default branch at `a0b06f5f818c57633a6afdde93d02b7b5226b084`, installed by the README's Install block on x86_64. Transcripts: `~/research/outside/h457/rec/s.transcript`, `r.transcript`, `b.transcript`, `d.transcript`, `e.transcript`, and the branch `eid-outside/eid-1/outside-h457-usability` under `outside/h457/rec/`.

**The wait that the README gives.** "Run `eidnara-host search rebuild`, run `eidnara-host search status` until its `record` has the state `current`, and run the same command again."

**Where the record read `current` and no rebuild had been made.**

| Step | State of the installation | `record.state` | `admission` | `progress.blocked` |
| --- | --- | --- | --- | --- |
| r17 | ranked search serving, right behind the erase's `pending`, before any `search rebuild` | `current` | `admitted` | `null` |
| b10.1, b25.1, e18.1 | 2 to 4 s behind a daemon start, before the start's own rebuild | `current` | `refused`, `lane_not_ready` | `admission closed: the local embeddings lane is not ready: starting` |
| r72, r73 | `search-families` gone | `current` | `refused`, `no_family` | `did not advance: No such file or directory (os error 2)` |
| b36 (ten reads) | a copy of `eidnara` put back beside later search files | `current` | `refused`, `no_family` | `did not advance: replacement contract mismatch: completed selection missing` |

On the plain road the word is right only because the read comes behind the rebuild's own record: r20, the first read, in the same second as `search rebuild`, says `intent`, the second, 1 s later, `current`, with `"attempt_id":"rebuild-search-projection-1"` and `rebuilds.completed` gone from 1 to 2. A wait that holds in all four rows above reads three members: the `attempt_id` that `search rebuild` printed, `record.state` as `current`, and `admission.state` as `admitted`.

**Answers of the road that the linked documents do not hold.** The README links one place for the road, `docs/search-projection.md#disable-and-recovery`.

1. `{"kind":"terminal","terminal":"not_current"}` from `search rebuild` (s26 on a standard installation; r41, r58 with search disabled; d07 on a store that came from a root with ranked search). The README sends this word to "Disable and recovery"; `grep -n 'not_current' docs/search-projection.md` finds nothing. It stands in `docs/host-wire-protocol.md:1135` alone, as "the record is neither Current nor that rebuild".
2. `{"kind":"terminal","terminal":"nothing_to_abandon"}` (s30, r44, r85, b47, c12) and `{"kind":"terminal","terminal":"not_disabled"}` (s29): in the wire document alone.
3. `{"kind":"terminal","reason":"replacement contract mismatch: search unavailable; no slice has run","terminal":"refused"}` from `search disable` on a standard installation (s27). No document holds `replacement contract mismatch`; on an installation with no ranked search the plain word would be that there is none.
4. `"admission":{"reason":"recovery_required","state":"refused"}` (r37 and every status of a disabled record) and `"reason":"no_family"` as an admission's reason: `docs/search-projection.md` lists `no_manifest`, `manifest_identity`, `evidence_identity`, `evidence_failed`, `coverage_stale` "for example", and names `no_family` as a reason of `retrieval.query` alone; `grep -c recovery_required` over the same four documents gives 0 for each.
5. `Check readiness.kernel: warn (kernel_lagging) remediation=inspect_kernel_projector` from `eidnara daemon status` (r99, r114, d10), in the states in which no erase reaches `done`. `grep -c 'inspect_kernel_projector\|kernel_lagging' README.md docs/search-projection.md docs/portable-contract.md docs/host-wire-protocol.md` gives 0 for each of the four. It is the one line of the product's own status that shows these states, and it leads nowhere.

**One hint that points at a command which cannot answer.** On a data root with no admission records (`record: absent`, `no_manifest`), the erase's line on standard error still says "rebuild search as the README says, then run the same command again" (d05, d06, d08, c19), and `search rebuild` there answers `not_current` (d07).

**For the statement O3.5.** These are places where the documented road misleads; none of them by itself leaves an ended text readable. Together with the request `OUTSIDE-use-copy-of-eidnara-alone-no-erase-done.md` they are why a person cannot tell a rebuild that is still to come from one that will never come.

**Where it stands.** README lines 1720 to 1726; `docs/search-projection.md` lines 418 to 437 and 480 to 498; `docs/host-wire-protocol.md:1131-1140`; `crates/daemon/src/search_lifecycle_owner.rs:1957, 1984` (`search unavailable; no slice has run`); `crates/daemon/src/bin/eidnara-host.rs:1163`.

**What I would change.** The README's wait names the three members above. "Disable and recovery" gains one table of the answers of the five commands with the next act for each (`not_current`: read the status; `record` absent with `no_manifest`: no ranked search here, nothing to rebuild; `disabled`: recover; `nothing_to_abandon`; `not_disabled`; `refused` with its reason). `eidnara daemon status` names a document's place beside `inspect_kernel_projector`, or the word is one the README explains.

**Limits.** One read or a few a row, on one host; the times are those of an idle 96-core machine with five memories in the store.
