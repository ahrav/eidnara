# p2-new-citation-is-alias-only

## Discovery trigger

Specification [#1130](https://github.com/ahrav/eidnara/issues/1130), proposed obligation for N3 and constraint C9, activated by the U3 ticket [#1135](https://github.com/ahrav/eidnara/issues/1135).

## Evidence trail

`Citation::lookup` (`crates/daemon/src/memory_capture/cite.rs:301`) runs inside the publish envelope (`crates/daemon/src/memory_capture.rs:5679`).

## Failure scenario

A citation copied from model output would let the extraction cite any evidence id it chose.

## Timing windows and dependencies

None. The read and the writes share one envelope.

## What a test must construct

A published message cited through its own descriptor (`crates/daemon/src/source_capture_tests.rs:3528` compares each event's evidence id with the descriptor of the job's own message and block); an output naming a source outside the batch, refused before publish (`crates/daemon/src/source_capture_tests.rs:3791`).

## Investigation log

### Q: Can a descriptor of another session alias the job?

- Sources examined: `message_lineages` and the lineage encoding.
- Findings: The session id is an identity field of the lineage, so another session yields another lineage id.
- Missing evidence: a test with one message id published in two sessions.
- Conclusion: resolved with answer by construction; the two-session fixture is queued in `fault-map.md`.
