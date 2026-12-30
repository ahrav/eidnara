# p6-plugin-cannot-replace-a-foreign-source-decision

## Discovery trigger

The specification's Property Catalog ([#1169](https://github.com/ahrav/eidnara/issues/1169)), surface S2, S6. Existing behavior at the branch tip; its existing checks are `unaudited`.

## Evidence trail

The route builds the replacement spec with `plan.source_kind` and calls `supersede_decision` (`crates/daemon/src/kernel_routes/commit.rs:1339`); `validate_successor` (`crates/kernel/src/slice/write.rs#validate_successor`) refuses a different source kind or id, and for a fold compares the stored survivor's. On a route that names a principal, the admission policy refuses a decision that stands under the project alone, of another lineage than the memory tool's, ahead of that (`crates/daemon/tests/principal_records.rs#an_agent_on_a_named_route_rewrites_no_row_of_the_project_but_the_tools`). `refuse_succession_events` (`crates/kernel/src/admission.rs#refuse_succession_events`) refuses `Correct`, `Replace`, and `ApprovalRevoked` submitted as admission events.

## Failure scenario

A plugin replaces an attestation with model text under the attestation's lineage.

## Timing windows and dependencies

None.

## What a test must construct

A plugin route replacement naming a decision of another source kind, from a route that names nobody or of a row that the named route may change.

## Investigation log

### Q: Do the cited references exist at the branch tip under the cited names?

- Sources examined: every `path:line` in the record, read at the branch that adds this part.
- Findings: Each cited line is the first line of the named test, function, or constant, or the named line inside it.
- Missing evidence: none.
- Conclusion: resolved with answer.
