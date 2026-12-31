OUTSIDE use: no published document says how ranked search is set up, and no release file holds what the one command for it takes

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h457 (use, usability; statement O3.5). Build: the default branch at `a0b06f5f818c57633a6afdde93d02b7b5226b084`, installed by the README's Install block on x86_64. Transcripts: `~/research/outside/h457/rec/s.transcript` and `r.transcript`, and the branch `eid-outside/eid-1/outside-h457-usability` under `outside/h457/rec/`.

**What the documents say.** The README speaks of ranked search as a state a person can be in, in 5 places: line 182 "Where ranked search is available", line 183 "On a standard installation ranked search is not set up", line 340 "Where ranked search is set up, its files beside the store can still hold what you stated since", line 1638 "with ranked search at the first passes behind the next rebuild of the search index", line 1921 "Where ranked search is set up, a named statement that is kept for search alone". The whole road of the cause `search_projection` under "Erasing one memory" (lines 1720 to 1726), the `search abandon` sentence (lines 1730 to 1732) and the section "Disable and recovery" of `docs/search-projection.md` hold only there. `grep -n -i 'set up' README.md` finds these three lines (183, 340, 1921) and no sentence that says how it is set up, and `docs/search-projection.md` says "Installed admission records let the slice loop record the first build" without saying who installs them or from where.

**What a person finds.** `eidnara-host --help` lists `install-search-admission <runtime-manifest.json> <campaign-evidence.json>` (`crates/daemon/src/bin/eidnara-host.rs:1350`). `rg -n 'install-search-admission'` over `README.md` and `docs/*.md` finds one line, `docs/host-wire-protocol.md:114`, which says that the command validates its destination without following links. The five tarballs of the install hold no file named for either record (`tar -tzf` of each tarball piped into `grep -c -i -e campaign-evidence -e runtime-manifest -e search-admission`: 0 for each of the five). The repository's own script says why: `scripts/smoke-tarball-install.ts:719`, "The generator of test-only search admission records; no release file holds such records." The one writer is `crates/daemon/examples/search_admission_records.rs` ("A generator of test-only search admission records for a built payload's embedding bundle"), built with `cargo build -p daemon --example search_admission_records --features direct-host-fixture --locked`, which an installation does not have.

**What I ran.**

- On a standard installation (person s): s11 `eidnara-host search status` prints `{"admission":{"reason":"no_manifest","state":"refused"},"kind":"status","progress":{"blocked":"admission closed: runtime-manifest.json is absent",...},"record":{"state":"absent"}}`. The status names a file, `runtime-manifest.json`, that no document names.
- With the example built from the checkout (person r): r02 `target/debug/examples/search_admission_records <installed payload>/payload/model/gte-modernbert-base-f32/manifest.json <out>` wrote `runtime-manifest.json` (2,524 bytes) and `campaign-evidence.json` (2,783 bytes); r03 `eidnara-host install-search-admission <the two>` printed `installed`; r05, 13 s later, `search status` read `"admission":{"state":"admitted"}`, `"record":{... "cause":"Registration", ... "state":"current" ...}`, with no restart of the daemon.

**Where the path stops.** A person with the release and its documents cannot reach ranked search: step 1 of the road, the two records, has no source. So of the erase section's three bullets, the first two cannot be met as worded on any installation that the documents lead to, while the README words them as ordinary answers. Seat h303 saw the same from the other side ("the erase section's three bullets on `search_projection` and the two search directories never applied").

**For the statement O3.5.** Its second part, deletion followed by a rebuild, can be run by a person only behind this step. The other requests of this seat say what that road answers once the step is taken with the test-only records.

**What I would change.** One of two, and the README says which: either the README says in one sentence that ranked search is not offered in this release and that the sentences on it describe a state that a test fixture alone makes (and the three bullets say so), or the release ships the two records for its own payload with one line in the README: `eidnara-host install-search-admission <runtime-manifest.json> <campaign-evidence.json>`, what it enables, that the daemon needs no restart, and how to take it back (`search disable`).

**Limits.** I read the documents of the default branch's tip and the five tarballs built from it; I did not read the release notes of each tag for such a sentence.

**Added 18:46 UTC: the project's own record.** `docs/DECISIONS.md`, D60, states it as a fact of the design: "a standard installation holds no admission records, so nobody there searches by meaning", and "The tarball smoke installs the records of the test-only generator". So the first of the two changes above is the one that matches the recorded decision: the README's five sentences on ranked search, the erase's two bullets and the Pi section's clause describe a state that no release reaches, and none of them says so.
