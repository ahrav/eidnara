OUTSIDE explore: the README's copy of `eidnara` put back beside a newer search family leaves the search refused, and no `search` command brings it back

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h260 (explore, fields), build of the default branch at `6b2eedd55` (release `eidnara-host`, the payload of `bun run payload:release`), host x86_64. Branch `eid-outside/eid-1/outside-h260-fields`, directory `outside-h260/`. Driver: `outside-h260/drivers/roads2/restore-search.ts`; log: `outside-h260/evidence/logs/restore-search.log`.

**What I saw.** The README names `$XDG_DATA_HOME/eidnara` as what a person copies and puts back ("Close every harness and stop the daemon before you copy `$XDG_DATA_HOME/eidnara`, and before you put a copy back", README.md:232-233). The search projection does not stand in `eidnara`: its families stand beside it, in `$XDG_DATA_HOME/search-families/<family>/search/search.sqlite`, while the file that selects one, `search-profile.json`, stands inside, in `eidnara/lifecycle/`. A restart of the daemon replaces the family (docs/search-projection.md:176-185: "A restart ends the selected family's hold"; in this run the second start logged `search lifecycle rebuild required: CatchUpHoldLost`). So a copy of `eidnara` that is older than the last start selects, once it is back, a family whose projection file is gone. The daemon notices and refuses the search; it does not rebuild, and `search rebuild`, `search disable` and `search recover` all end refused. `eidnara-host status` reads healthy throughout. The newer family stays on disk, selected by nothing, with the text of memories that the restored kernel no longer holds.

**The run.** A data root of its own, search admitted with the fixture admission records (`install-search-admission`, as `PayloadHost.installSearchAdmission` of the e2e package does).

1. Start; 120 memories through the `eidnara_memory` tool's executor; search caught up (`checkpoint 124, tip 124`); stop. `cp -a d/eidnara backup/eidnara`.
2. Start; 120 more memories, 20 of the first batch retired, 10 corrected; caught up (`checkpoint 291, tip 291`); stop. The checker reads this root clean (no break).
3. `eidnara` moved away and the backup put in its place, with the daemon stopped, as the README says. The checker on the root, before any start:

```
BAD  S01 search: the selected family stands and holds a projection file: checked 1, breaks 1
       e.g. selected family c526665fb013... holds no search.sqlite
LEFT S11 search: no family directory stands beside the selected one: checked 2, breaks 1 (1 other families, 1 of them with a projection file)
```

4. Start. The wire's `search.lifecycle.status`, 5 s, 30 s and (behind 60 new memories) 55 s behind the start, each time:

```
"admission":{"reason":"no_family","state":"refused"}
"progress":{"blocked":"did not advance: replacement contract mismatch: completed selection missing","checkpoint":null,"lag_commits":null,"rebuilds":{"completed":0,"recorded":0,"renewed":0},"tip":187}
"record":{"attempt_id":"rebuild-search-projection-1","cause":"CatchUpHoldLost",...,"state":"current","transition":"Rebuilding"}
```

   `eidnara-host status` at the same moment: `"ok":true,"state":"running","reason":"healthy"`.
5. Stop, start again, and the operator's commands, each followed by `eidnara-host search status`:

```
$ eidnara-host search rebuild
{"attempt_id":"rebuild-search-projection-2","kind":"recorded","replayed":false}
   20 s and 50 s later: "admission":{"reason":"no_family","state":"refused"}, "blocked":"did not advance: every episode of the allowance is consumed"
$ eidnara-host search disable
{"kind":"terminal","reason":"replacement contract mismatch: selection is unfinished","terminal":"refused"}
   then: "admission":{"reason":"recovery_required","state":"refused"}, "record":{"consumer_id":"search-projection-2","deregistered":false,"state":"disabled","through":null}
$ eidnara-host search recover --authorization h260-test
{"kind":"terminal","reason":"replacement contract mismatch: recovery names another selection","terminal":"refused"}
   then: the same disabled record, "recovery_required"
```

   The daemon's log: `search lifecycle did not advance: replacement contract mismatch: completed selection missing` at each start, then `did not advance: every episode of the allowance is consumed`.
6. The checker behind the start, the 60 new memories and a clean stop: S01 still broken, S11 still 1. Read from the files of that root (`/data/tsw/tmp/h260.FVfAD5/x/rss-after`):

```
family with a file: 73f5cda4a3c1...; selected: c526665fb013...
search rows 500 | rows whose kernel object the restored kernel does not hold 260 | payloads used by such rows alone 130 (7675 bytes)
checkpoint 291 | kernel tip 188 | kernel memories 180
```

**What a person is then told or given that is untrue.** `status` says healthy while the search of this root is refused for good. The README says of the copy that comes back that "what the later build stored is then gone" (README.md:827, for the pinned build): here 130 payloads of the later memories' text, 7,675 bytes, stay in `search-families/73f5.../search/search.sqlite`, which no command of the product reads, rebuilds or removes.

**Where it stands.** `search-profile.json` under `eidnara/lifecycle` (`crates/host-runtime/src/generation.rs:45`), families under `search-families/<digest>` (`crates/daemon/src/search_replacement/selection.rs:41`). The README's sentence that names both sides is about a backup that runs by itself: "Keep `eidnara` in the data home, ... and `search-families` and `search-lifecycle` beside it where they stand, out of a backup that runs by itself" (README.md:235-237); it does not say that a copy of `eidnara` alone cannot be put back beside them.

**What I would change, smallest first.** (1) The README: the unit of a copy is `eidnara` together with `search-families` and `search-lifecycle`; or: when a copy of `eidnara` alone is put back, remove `search-families` first. (2) The daemon: a selected family with no projection file is a root with no family, which the first build already handles; today it is a contract mismatch with no way on. (3) `eidnara doctor`: the checker's S01, S03 and S04 are three reads of two small files and one row each (finding `doctor-rules`).

**Limits.** One run, one root, 240 memories. The search is admitted only where an operator installed admission records (`install-search-admission`); a default install reads `refused (no_manifest)` and has no family, so today's reach is the roots with an admitted search. Run later and filed as `OUTSIDE-explore-restore-context-variant`: the README's other unit, a copy of `eidnara/context`, where the selected family keeps its file and stands ahead of the restored kernel (the checker's S04 to S07); it ends the same way. Not run: whether the record's deadline, four hours out, changes the outcome.
