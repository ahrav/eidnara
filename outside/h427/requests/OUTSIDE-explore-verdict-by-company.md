OUTSIDE explore: fifteen of version 2's case files are `not_served` in the directory's run on the pinned build and `fail` alone

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h427 (explore, fields), for the source's statement O4.4. Host x86_64 (`uname -m`), default branch at `0826bd0a30d993465cb880482994c2e49a7394cc`, my branch `eid-outside/eid-1/outside-h427-fields` at `f7dbbe4b9b` (the measurement's three files and nothing of the product). The question is the one a build system asks of a test before it shards or caches it: is a case's verdict a function of the case file and the build alone?

**What I saw.** Two reports that name the same three (`contract_version` 1, `build` `560a3d1ae62ec984050837f0bcc4422e988bb2a185566ef3dd3b7c5b40e15b13`, `host_revision` `outside-h427`) give one case file two verdicts. `fixtures-version-2/end-denied.json` on the pinned build of release 1, in the directory's run (83 files, directory order):

    {"name":"an end is denied before Bind, on a binding of version 1 and where Bind listed no end, ...","result":"not_served","capability":{"version":2}}

and the same file as the run's only case, the whole report word for word:

    {"contract_version":1,"bound_versions":[],"build":"560a3d1ae62ec984050837f0bcc4422e988bb2a185566ef3dd3b7c5b40e15b13","host_revision":"outside-h427","cases":[{"name":"an end is denied before Bind, on a binding of version 1 and where Bind listed no end, one of memory or of host_records is malformed, a member named end is, and none of these ends anything","result":"fail","step":4,"reason":"expected the `end` to answer Answered { outcome: Denied }, it answers Refused { refusal: MalformedRequest }"}],"not_served":[],"listed_but_not_served":[],"passed":false,"passed_over":[]}

**The counts** (each run on a fresh provider; a verdict "differs" where it is not the one the whole directory's run in directory order gave that file):

| provider | directory | whole run: pass / fail / not served | again | reverse | 5 random orders | 5 random halves | shared cases' files alone as a set | every file alone |
|---|---|---|---|---|---|---|---|---|
| pinned build of release 1 | `fixtures` (51) | 39 / 0 / 12 | 0 of 51 | 0 of 51 | 0 of 255 | 0 of 125 | 0 of 6 | 0 of 51 |
| pinned build of release 1 | `fixtures-version-2` (83) | 0 / 2 / 81 | 0 of 83 | 0 of 83 | 0 of 415 | 0 of 205 | 0 of 5 | **15 of 83** |
| real build of the tip (debug, this crate's `eidnara-host`) | `fixtures` (51) | 42 / 0 / 9 | 0 of 51 | 0 of 51 | 0 of 255 | 0 of 125 | 0 of 6 | 0 of 51 |
| real build of the tip | `fixtures-version-2` (83) | 41 / 0 / 42 | 0 of 83 | 0 of 83 | 0 of 415 | 0 of 205 | 0 of 5 | 0 of 83 |

The scripted provider, seven modes by three sets (`fixtures`, `fixtures-version-2`, both in one run), with 20 random orders, 20 random halves and every ordered pair of two files (2,550 and 6,806 runs a mode): 0 verdicts differ in the five modes that serve version 2. In `ScriptedProvider::new()` and `::memory_only()` ("as a real build of release 1 does", its page says) 6 of 83 differ alone, and 96 of 13,612 (`new`) and 108 of 13,612 (`memory_only`) in the pairs; no order and no half moved one.

**The fifteen files on the pinned build**, each `not_served` with `{"version":2}` in the directory's run and `fail` alone:

- Six send a request of version 2 on no binding or on a binding of version 1 and expect `denied`; the build answers `malformed_request`, which tells nothing of its versions: `capture-on-version-1.json` (step 4), `end-denied.json` (4), `reach-denied.json` (4), `version-1-binding.json` (5), `write-before-bind.json` (4), `write-on-version-1.json` (6). These are the six of the scripted provider too.
- Nine fail at a seed ahead of their first Bind, "the provider failed: the seeding mode failed: eidnara-host: --seed: the statement does not decode: the statement holds a member its form does not list": `author-of-a-note.json` (step 1), `own-note.json` (2), `principals-that-read-alike.json` (1), `write-correct.json` (1), `write-of-a-key-out-of-reach.json` (3), and four of the five shared acceptance cases' files of version 2: `shared-case-2-in-a-repository.json` (2), `shared-case-2-in-a-repository-under-a-scan-bound.json` (2), `shared-case-2-second-harness-write.json` (1), `shared-case-3-fresh-run-behind-an-end.json` (2).

So a joint run of one shared case of version 2 against the pinned build reads `fail`, and the five files together read `not_served` five times: the fifth, `shared-case-3-transient-input.json`, offers version 2 alone in a Bind and the refusal lists the versions served. On the scripted provider each of the six still fails beside `words-on-version-1.json`, `erased-behind-a-restart.json`, `deleted-beside-a-workspace.json` (and `candidates-under-both-versions.json` under `memory_only`) or beside another of the six, in either order, and is `not_served` beside any of the other files.

**Where it stands.** `crates/portable-conformance/src/suite.rs`: `report` rewrites a case that failed at a step to `NotServed` behind the last case where `Run::unserved_version` finds a needed version unserved; that function reads `versions_listed`, `passed_by` and `shown`, which `Run::hear` fills from every Bind answer of the run, whatever case sent it. The crate's page says so (`src/lib.rs`: "The run's own answers tell it: a failed case whose versions no answer told of stays failed"), so this is the suite as designed and no defect of a line. What the documents do not say is that the verdict of a case file is then a property of the run: the README's paragraph "A run's report is the result to keep" names three members that "name what ran", and two reports equal in all three part on a verdict. The README also says version 2's cases "are part of no run against the pinned build of release 1"; the run above is outside that sentence and contradicts none.

**What a run could not show.** No verdict moved on a provider that serves what the directory asks: on the tip's real build and on the scripted provider's five modes of both versions every arrangement gave every file the whole run's verdict, also every file alone. So today a joint result on a part of `fixtures` (the six shared files, say) says what the whole directory's run says about that part, on the pinned build and on the tip. The limits: 5 random orders and 5 halves on the two builds, one host, debug build of the tip, 12 runs at a time (no run reported a deadline).

**What I would change.** One of two, each small:

1. The run asks the build which versions it serves where a failed case needs to know and no answer has told: one Bind on a gateway of its own that offers a version no build serves, whose `unsupported_version` refusal lists them. It costs nothing in a run that needs no such answer, and a case's verdict no longer depends on its company. I am prototyping this on the branch and will file the comparison as a request of its own.
2. Or each of the fifteen files carries its own evidence: a Bind that offers version 2 alone (as `shared-case-3-transient-input.json` has), so that the file alone makes the build list its versions; in the nine it has to stand ahead of the seed that fails. This needs no change of the suite.

**The commands** (from the checkout's root; each writes its tables and the reports under the directory named):

    H427_OUT=<dir> cargo test --locked -p portable-conformance --test outside_h427 -- --exact a_case_keeps_its_verdict_in_every_arrangement_on_the_scripted_provider      # 660 s, debug
    H427_OUT=<dir> H427_PHASE=pinned H427_WORKERS=12 H427_SEEDS=5 cargo test --locked -p portable-conformance --test outside_h427 -- --exact a_case_keeps_its_verdict_in_every_arrangement_on_the_pinned_build      # 36 s
    H427_OUT=<dir> H427_PHASE=arrange H427_WORKERS=12 H427_SEEDS=5 EIDNARA_TEST_SEEDER_BIN=$PWD/target/debug/examples/test_seeder cargo test --locked -p daemon --test outside_h427_real -- --exact a_case_keeps_its_verdict_in_every_arrangement_on_a_real_build      # 58 s

The records: `~/research/outside/pinned/pinned-table.tsv`, `pinned-diffs.tsv` (the fifteen lines, both verdicts each), `pinned-build.fixtures-version-2.whole.json` and the fifteen `pinned-build.fixtures-version-2.alone.<file>.json`; `~/research/outside/scripted/scripted-table.tsv` and `scripted-diffs.tsv`; `~/research/outside/real/real-table.tsv`. They go onto the branch under `outside/h427/` with the next push.
