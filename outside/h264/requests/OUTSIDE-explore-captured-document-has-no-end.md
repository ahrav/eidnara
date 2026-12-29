OUTSIDE explore: a repository document that source capture took has no end: off the list, unreadable, capture turned off or deleted, its exact bytes stay

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h264 (explore, system), build `origin/main` at `c7abf6afca63`, the run of `OUTSIDE-explore-table.md` (six cells, OpenCode 1.19.6 and Pi 1.10.0 over `direct_host_fixture`, x86_64).

**What I saw.** With `source_capture.enabled` each file of `project_docs.files` that a pass reads becomes a live `repository_documents` descriptor. The kernel then holds, for each of my four marked documents: the file's exact bytes at `context/kernel/artifacts/objects/<2>/<62>`, named by the SHA-256 of the file (`objects/25/8adb993c…` for the `STRUCTURE.md` of cell `oc-on`, whose text hashes to `258adb993c9bff4f…`), and a row of `evidence_meta` with that digest in `artifact_digest`, the file's byte count in `byte_length`, `retention_class` `canonical` and `retain_until` NULL:

```
sqlite3 kernel.sqlite "select retention_class, coalesce(retain_until,'NULL'), byte_length, case when invalidated_commit_seq is null then 'live' else 'invalidated' end, substr(artifact_digest,1,10) from evidence_meta where retention_class='canonical' order by byte_length;"
canonical|NULL|2385|live|652dd91ec9
canonical|NULL|2421|live|258adb993c
canonical|NULL|2456|live|536edb1fdd
canonical|NULL|2492|live|44155fa272
```

The same four lines came out of every snapshot of `oc-on` and of `oc-on-keep`: before the change, behind it, and behind the delete of the session (the messages and tool results of the same root carry `harness_capture` and a `retain_until` 30 days ahead). Then I changed what the source permits, with the content standing, and started the daemon and the harness anew:

| the change | capture stays on (`oc-on-keep`, `pi-on-keep`) | capture turned off with it (`oc-on`, `pi-on`) |
|---|---|---|
| the file is deleted (`STRUCTURE.md`) | descriptor retired (`documents_retired` 1); its `evidence_meta` row stays live and its bytes stay on disk | descriptor live, bytes, digest and length stay |
| the path leaves `project_docs.files` (`docs/GUIDE.md`) | descriptor live, bytes, digest and length stay | the same |
| the file gets mode 000 (`docs/LOCKED.md`) | descriptor live (`documents_unreadable` 5 in OpenCode, 2 in Pi), bytes stay | the same |
| nothing but capture off (`ARCHITECTURE.md`) | does not apply | descriptor live, bytes, digest and length stay |

Counted by the fixture's control `liveSourceDescriptors` and by the scan of each snapshot: in `oc-on` and `pi-on` 4 of 4 document descriptors were live behind the change, in the `keep` cells 3 of 4, and 4 of 4 exact copies with digest and length stood in all four cells (scan: `artifacts/objects/…` holds the silent word of each document once; `evidence_meta.artifact_digest` holds each SHA-256, `evidence_meta.byte_length` each byte count). The delete of the session (OpenCode) took 26 of 29 captured message and tool rows and none of the documents, which belong to no session. In the cells with capture off from the start (`oc-off`, `pi-off`) the kernel held nothing of a document: 0 descriptors, 0 files, no digest.

So a captured document ends in one case, and then only half: a later pass with capture still on finds the file missing at a path that is still on the list. Its descriptor is retired; its bytes and its evidence row, with digest and length, stay live with no deadline. In every other case that I laid (off the list, unreadable, capture turned off, and deleted behind capture turned off) nothing leaves at all.

**Where it stands in the code.**
- `crates/daemon/src/harness_sources.rs:1370-1381`, `evidence_request`: "Captured message text and tool results are `harness_capture` evidence owned for `HARNESS_CAPTURE_RETENTION_MS` from `observed_at`; every other class is `canonical` and never ages out."
- `crates/daemon/src/source_capture.rs:1253` `plan_documents` visits the documents of the pass alone, which are the paths on the list; `:1329` `plan_document` retires for `DocumentRead::Missing` (`:1342`) and skips for `Unreadable` (`:1346`); `:1821` `stale_documents` sweeps rows at listed paths under another repository identity and no other.
- `:1385` `retire_document` calls `retire_descriptors` (`harness_sources.rs:2439`), which retires the observation; the evidence is retired only on the session's road, where `retire_page` (`source_capture.rs:1615`) also calls `retire_uncited_evidence` (`:1625`).
- `:342` `consents`: with capture off no adapter runs, so no pass looks at the documents again.
- The tests hold this on purpose: `a_configured_document_list_captures_each_entry_under_its_configured_path` (`source_capture_tests.rs:3857`: "a path that leaves the list is neither read nor retired") and `unreadable_documents_are_counted_and_retire_nothing` (`:3142`, property `sc-repodoc-only-verified-missing-retires`). So this is built as designed; what I report is where the design leaves a person who takes a permission back.

**What the documents say.** The schema: `source_capture.enabled` "retain[s] the exact bytes of user message text, tool outputs, tool errors, and the configured repository documents a pass reads for its prompt block, as Kernel source descriptors for later authorized reading"; `project_docs.files`: "when source_capture.enabled is set, retains as Kernel source descriptors". The README says of a deleted session's captured texts that a file "can lie on the disk for some 30 days more", says that `"project_docs": { "files": [] }` "leaves the block out", and says nothing of a captured document: not that it has no deadline, not that emptying the list, turning capture off or deleting the file leaves the copy, and no step that removes it short of removing the whole store.

**Against the owner's two sentences.** "What a source permits is decided before content is accepted" holds at acceptance: with capture off nothing of a document reaches the kernel. It does not hold backwards: a permission taken back (stored to reference alone, by turning capture off; reference to none, by taking the path off the list or the file away) leaves bytes, digest and length, where the sentence on a reference-only source allows "identifiers and permitted metadata alone". The later readers of a `repository_documents` descriptor are the attestation verifier (`crates/daemon/src/attestation_verifier/classify.rs:373`, `attest.rs:690`), the memory reviewer (`memory_reviewer/review_cycle.rs:1417`) and the search projection (`docs/search-projection.md`, source class `repository_documents`, rebuilt from the kernel's live descriptors); they read the stored copy, and none asks the host whether it may still read the file. That part is by reading: I ran none of the three.

**What I would change, smallest first.**
1. One sentence in the README beside `project_docs.files` and one beside `source_capture.enabled`: a captured document is kept whole with no deadline, and neither emptying the list nor turning capture off removes it.
2. `retire_document` retires the evidence that it alone cites, as `retire_page` does for a session, so that the one built end takes the bytes with it.
3. The sweep of `plan_documents` also retires the project's live capture-domain document rows whose path is no longer on the list (a path off the list is a permission taken back, not a failed read, so the rule "only a verified missing file retires" keeps its sense for the paths that are still listed).
4. A pass of a route whose consent is off retires the project's document rows once, or `eidnara doctor` names them, so that turning capture off is not silent about what it leaves.

A prototype of 2 and 3 with its tests is on my branch if my time allows; the result note says whether it stands and what it cost.

**Limits.** One run a cell. The fixture daemon is the tip's library; the installed product was not run. No clock was moved: that nothing ever ends a `canonical` row is read from `evidence_request` and from the NULL in `retain_until`, not waited for. The garbage collection of `crates/kernel/src/cas/gc.rs` (14 days of grace for a referenced artifact) was not run; a live evidence row keeps its artifact referenced.
