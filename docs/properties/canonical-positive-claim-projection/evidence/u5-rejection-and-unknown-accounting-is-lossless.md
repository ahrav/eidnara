# u5-rejection-and-unknown-accounting-is-lossless

## Discovery trigger

Specification sections 'Echo provenance and use authority' and acceptance U4
and U5; the delivery implementation ticket assigns this slug.

## Evidence trail

`crates/daemon/tests/claim_sources.rs` - `final_use_is_judged_per_surface_from_current_canonical_policy`, `a_purged_representation_splits_row_verdicts_and_both_accounting_sets_keep_the_object`.

The gate by the asking project: `crates/daemon/tests/claim_sources.rs#bytes_the_project_does_not_hold_are_bytes_nobody_holds`.

## Failure scenario

Merged counts hide how many rejections were also Unknown, or hide that a
permitted object also had a denied representation.

## Timing windows and dependencies

An artifact purge landing between selection and handoff: representations of a
claim with one text share an artifact, as the canonical and the promoted
summary do, and one whose text differs has its own. The purge denies each row
of its artifact while a row of another stays permitted.

## What a test must construct

A rejected claim with Unknown lineage and a permitted claim with known lineage
in one batch; a claim whose rationale differs from its summary and has its
artifact purged after its rows were selected, validated again at the later
snapshot.

## Investigation log

### Q: Can an object appear in both the permitted and the rejected set?

- Sources examined: `retrieval::claims::validate_for_surface`, which fills the
  sets per row; `kernel::cas::read::egress_facts_tx`, which denies a
  purge-tombstoned digest at any destination to a project that held it, by a
  live or an ended evidence row that still names the digest and is its own or
  one whose holder is not readable; `daemon::claim_sources`, which publishes
  each representation as a separate source over the artifact of its text.
- Findings: yes. The verdict is per row and the artifact gate is per digest and
  asking project, so a purge splits the object's rows, for each project
  that is told of it, where another representation has a different digest. The
  daemon test constructs the purge and asserts both sets hold the object.
- Missing evidence: none.
- Conclusion: the overlap is the documented contract; presentation authority is
  each row's `UseVerdict`, never a set.
