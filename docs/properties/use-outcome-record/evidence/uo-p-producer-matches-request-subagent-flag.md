# uo-p-producer-matches-request-subagent-flag

## Dated note (2026-12-26, D83)

The role rule is unchanged; the reachability is not. A native-authority
child can record a `subagent` serve at a HARD. A folding child can do so
at a committed initial or rebuilt block freeze of a nonempty available
composition, with no HARD. The current four-case witness exercises the
first kept folding pass:
`crates/daemon/src/use_outcome_writer_tests.rs#the_session_role_follows_the_pass_subagent_flag_on_each_engine`.
It asserts both roles on each engine. Earlier gates of the same test name
are evidence for the older behavior only.

## Discovery trigger

Spec #1145 C16.

Record kind: new obligation activated by #1155.

## Evidence trail

References are verified at the #1156 branch tip, the commit that carries this
revision.

- Role: `crates/daemon/src/use_outcome_writer.rs:435-439` (both branches of the
  `is_subagent` mapping).

- Guarantee under test: The stored `session_role` is `subagent` exactly when the
  writing pass's effective subagent flag was true.
- Existing check:
  `the_session_role_follows_the_pass_subagent_flag_on_each_engine`
  (`crates/daemon/src/use_outcome_writer_tests.rs:420`); Kernel half:
  `session_roles_round_trip_and_the_served_set_digest_is_order_free`
  (`crates/kernel/tests/kernel_use_outcome.rs:812`). Status: unaudited.

## Failure scenario

A role from request text rather than the pass flag.

## Timing windows and dependencies

None.

## What a test must construct

#1155.

Required faults and enabling state: A committed freeze with an available
composition for a child and a primary on both engines.

## Investigation log

### Q: OQ3-9 resolved at #1154 ticketing

- Sources examined: the specification (#1145) open questions and the code cited above.
- Findings: OQ3-9 resolved at #1154 ticketing: the column is `session_role`.
- Missing evidence: none beyond what the question names.
- Conclusion: resolved with answer - see the question text.
