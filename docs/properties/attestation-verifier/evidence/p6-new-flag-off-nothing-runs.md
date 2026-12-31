# p6-new-flag-off-nothing-runs

## Discovery trigger

The specification's Property Catalog ([#1169](https://github.com/ahrav/eidnara/issues/1169)), surface N7. Converted to active by [#1173](https://github.com/ahrav/eidnara/issues/1173), which lands the bounded pass in `crates/daemon/src/attestation_verifier/bounded_pass.rs`, the `verifier.enabled` key in `crates/daemon/src/config.rs`, and the plugin configuration peers.

## Evidence trail

`verifier_enabled` defaults to false (`crates/daemon/src/config.rs:371`). `ConfigKey::VerifierEnabled` is privileged and `TierClass::UserOnly`, so `merge_tiers_with_warnings` drops a project-tier value with the per-key warning "ignoring /verifier/enabled from project tier; setting is user-tier only". `ConfigCache::verifier_enabled` (`crates/daemon/src/config.rs#verifier_enabled`) resolves the user tier that `XDG_CONFIG_HOME` and `HOME` name and reads no project's tier, as the contradiction-candidates gate does, since the key is user-tier only (`crates/daemon/src/config.rs#a_user_only_load_reads_no_projects_file` rejects a load that names a project, `/` included); the production reader (`crates/daemon/src/verifier_task.rs#enabled_reader`) is asked once for each bound project, at its first root, and one memoized merge serves them all while the user tier was read whole and keeps its identity, so an edit to the user tier is read by the next call; `the_pass_reader_reads_the_user_tier_alone` (`crates/daemon/src/config.rs#the_pass_reader_reads_the_user_tier_alone`) reads true from the user tier beside a project root whose own tier file holds false and finds the project tier unread; `the_pass_reader_follows_the_user_tier_and_drops_a_project_tier_value` (`crates/daemon/src/config.rs#the_pass_reader_follows_the_user_tier_and_drops_a_project_tier_value`) rewrites the user tier through one cache and reads a project-tier value alone as false with the warning. The flag counts only from a tier that the load admitted: where an `eidnara.jsonc` cannot be looked up, does not parse, or is rejected, the merge can go by the document that an earlier load admitted, and `verifier_enabled` answers false; `crates/daemon/src/config.rs#a_grant_of_the_json_counts_for_nothing_beside_a_jsonc_that_cannot_be_looked_up` holds the first for the grant of the `eidnara.json` beside it, with nothing held and with the grant held, `crates/daemon/src/config.rs#a_user_only_load_keeps_the_last_whole_file_behind_one_that_is_no_object` the second behind a held grant, and `crates/daemon/src/config.rs#a_grant_of_a_rejected_file_counts_for_nothing` the third for the grant of the rejected file itself.

The daemon spawns one verifier task per data home after the store opens (`crates/daemon/src/lib.rs:4678`), through `task` (`crates/daemon/src/verifier_task.rs:21`), which reads the flag for each bound project through `enabled_reader`. `Verifier::pass` (`crates/daemon/src/attestation_verifier/bounded_pass.rs:351`) filters the bound projects by that flag first (`:379`) and returns without counting a pass when none is enabled, before it derives a repository identity, captures a Kernel target, or reads a page. Every repository open in a pass follows that filter: the identity derivation (`:485`) runs only for the enabled projects' roots, and `verify` (`:749`) only inside `ProjectRun::run` (`:526`). `passes` counts only passes whose body ran (`:426`).

The TypeScript peers: `EidnaraConfigSchema` defines `verifier` as a strict object with `enabled` defaulting to false; `stripUnsafeProjectConfigFields` deletes a project-tier `verifier` block and warns "Ignoring verifier from project config" when it sets the switch; the shared fixture `packages/opencode-plugin/src/config/__fixtures__/source-capture-parity.json` runs through the Rust cache, the OpenCode loader, and the Pi loader a second time with its `source_capture` blocks renamed to `verifier`.

`a_flag_off_pass_runs_nothing_and_a_reload_to_false_stops_the_next_pass` (`crates/daemon/tests/attestation_verifier_bounded_pass.rs:442`) holds N + 2 verifiable decisions: with the flag false the pass records no poll, no counter moves, and `COUNT(object_registry WHERE source_kind='verifier')` is 0; the same store with the flag true opens the repository N times and commits N attestations (the positive control); a reload to false then stops the next pass before any poll. `the_task_steps_only_under_the_flag_and_stops_on_cancellation` (`crates/daemon/tests/attestation_verifier_bounded_pass.rs:825`) drives the task's `run` (`crates/daemon/src/verifier_task.rs:104`) with the flag off and then on.

## Failure scenario

A pass that opens a repository or writes before the flag is read, or a verifier row in a default store.

## Timing windows and dependencies

A reload between two passes: the next pass reads the flag again at its start.

## What a test must construct

F12: flag absent, a reload from true to false, a project-tier flag.

## Investigation log

### Q: Do the cited references exist at the branch tip under the cited names?

- Sources examined: every `path:line` in the record and this file, read at the #1174 branch tip.
- Findings: Each cited line is the first line of the named test, function, or constant, or the named line inside it.
  #1308 resolved the `crates/daemon/src/config.rs` and plugin test references by symbol in the current tree and
  corrected the verifier default (from line 293), `ConfigCache::verifier_enabled` (from lines 555 to 564), the three
  `config.rs` tests (from lines 4114, 4154, and 4196), the OpenCode verifier fixture (from line 1262), and the
  `project-security.test.ts` test (from line 145); each earlier line named other code.
- Missing evidence: none.
- Conclusion: resolved with answer.

### Q: Is the project-tier refusal tested in every loader?

- Sources examined: `every_fixture_row_matches_through_the_configuration_cache` in `mod verifier_parity` (`crates/daemon/src/config.rs#verifier_parity`), the `verifier parity fixture` blocks in `packages/opencode-plugin/src/config/index.test.ts:2276` and `packages/pi-plugin/src/config/index.test.ts:1479`, and `strips verifier from project config in either direction` (`packages/opencode-plugin/src/config/project-security.test.ts:174`).
- Findings: Each loader reads every fixture row; a project-tier `verifier.enabled` never changes the effective value and draws exactly one warning.
- Missing evidence: none.
- Conclusion: resolved with answer.
