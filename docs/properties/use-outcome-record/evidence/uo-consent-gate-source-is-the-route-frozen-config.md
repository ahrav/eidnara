# uo-consent-gate-source-is-the-route-frozen-config

## Discovery trigger

Spec #1145 C2 and lead L5.

Record kind: existing behavior, reconstructed from the specification catalog and
re-verified at this branch tip.

## Evidence trail

References were first verified at the #1157 branch tip. Those into
`crates/daemon/src/lib.rs`, and what this record says of a pass that carries
`memory_enabled`, are verified at the tree of #1718.

- Bind: `crates/daemon/src/lib.rs#bind_session`.
- Pass: the member the pass carries is joined into its own copy of the binding in
  `crates/daemon/src/lib.rs#handle_transform_typed`, ahead of the pass's first read of the switch.
- Wrapup: `prepare_wrapup_fire` (`crates/daemon/src/lib.rs#prepare_wrapup_fire`) reads
  `self.effective_config`.
- Correction: the spec cited `config.rs:2630, 2753, 2762`, which are config
  tests at this tip.

- Guarantee under test: A pass reads `memory.enabled` from the config frozen at
  `route.open`, as off where its project was archived as the pass took its binding, and
  a pass that carries `memory_enabled` as `false` composes no
  project memory and reads no record, as on a route whose memory is off; the
  wrapup fire reads the live effective config.
- Existing check:
  `history_summarizer_diagnostics_omit_project_memory_when_memory_is_disabled_or_not_fired`
  (`crates/daemon/src/lib.rs#history_summarizer_diagnostics_omit_project_memory_when_memory_is_disabled_or_not_fired`);
  `only_an_available_composition_is_recorded`
  (`crates/daemon/src/use_outcome_writer_tests.rs:181`);
  `a_wrapup_under_a_config_that_differs_from_the_binding_records_no_serve`
  (`crates/daemon/src/use_outcome_writer_tests.rs#a_wrapup_under_a_config_that_differs_from_the_binding_records_no_serve`);
  `a_pass_that_carries_memory_off_composes_reads_and_hands_off_nothing`
  (`crates/daemon/src/memory_off_tests.rs#a_pass_that_carries_memory_off_composes_reads_and_hands_off_nothing`);
  `a_pass_under_an_archive_composes_no_memory`
  (`crates/daemon/src/memory_off_tests.rs#a_pass_under_an_archive_composes_no_memory`).
  Status: unaudited.

## Failure scenario

A reload that disabled memory would not stop a pass on a route bound before it;
this is the documented contract, and the writer (#1155) follows the pass.

## Timing windows and dependencies

Between bind and the pass.

## What a test must construct

A reload between bind and pass, asserting the pass follows the frozen value; a
wrapup under a reloaded config (marker `uo_wrapup_fired_under_reloaded_config`).

Required faults and enabling state: A route bound with memory on, then a reload
that turns it off (and the reverse), then a pass and a wrapup; a route bound with
memory on, then a pass that carries `memory_enabled` as `false`; a route bound with
memory on, then an archive of its project and a pass, then the restore and a pass.

## Investigation log

### Q: Lead L5

- Sources examined: the specification (#1145) open questions and the code cited above.
- Findings: Lead L5: the pass and the wrapup read consent from different
  sources. Owner: daemon owner (needs human input).
- Missing evidence: an owner decision or the named read.
- Conclusion: needs human input.

### Q: Gap G4

- Sources examined: the specification (#1145) open questions and the code cited above.
- Findings: Gap G4: the summarizer reattach path reads `memory_enabled` from the
  live effective config (`crates/daemon/src/lib.rs#maybe_spawn_reattach`), a third consent source beside the frozen
  binding and the live wrapup config; a recovering pass that carries
  `memory_enabled` as `false` turns memory off in its copy of that load, which
  `a_pass_that_carries_memory_off_settles_the_reserved_firing_it_recovers`
  (`crates/daemon/src/lib.rs#a_pass_that_carries_memory_off_settles_the_reserved_firing_it_recovers`)
  checks; the fire path states the frozen-config rule in its own comment
  (`crates/daemon/src/lib.rs#prepare_history_summarizer_fire`). Recorded, not fixed; whether the reattach
  should follow the frozen config is an owner decision (needs human input).
- Missing evidence: an owner decision or the named read.
- Conclusion: needs human input.
