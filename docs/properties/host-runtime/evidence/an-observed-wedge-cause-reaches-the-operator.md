# an-observed-wedge-cause-reaches-the-operator

## Discovery trigger

The catalog recorded this as a reachability record: the classifier computes
thirteen distinct wedge reasons and the sole production consumer forwards one.
The lens is output coverage rather than state construction - the reasons are
already computed and already asserted by in-crate tests, so the only question is
whether any of them crosses the process boundary. That makes it verifiable by
counting producers and tracing the single consumer.

## Evidence trail

The list and the bullets down to the note on #1504, steps 1 to 4 of the failure
scenario and the first and the last question of the investigation log are the survey
at discovery. Its line numbers and `quarantined_observation` are of that tree. The
note on #1824 below has the reasons as they stand: eleven.

Thirteen distinct reason strings can accompany a `Wedged` verdict. The count is
**verified** at thirteen. One is produced in `probe_lifecycle` and twelve in
`classify`, all in `crates/host-runtime/src/lifecycle.rs`:

1. `:965` `"lifetime fence held without a runtime directory"` - the only one
   outside `classify`.
2. `:1093` `"lifetime and runtime locks disagree"`
3. `:1097` `UNSUPPORTED_STATE_SCHEMA_REASON`, i.e. `"unsupported_state_schema"`
   (`:35`)
4. `:1100` `"lifecycle record failed security checks"`
5. `:1103` `"publication failed security checks"`
6. `:1113` `"record carries no payload digest"`
7. `:1119` `"instance lock held without a lifecycle record"`
8. `:1121` `"lifecycle record is corrupt"`
9. `:1127` `"publication is corrupt or violates the contract"`
10. `:1141` `"starting record expired"`
11. `:1151` `"publication daemon ID does not match the record"`
12. `:1155` `"running record without a publication"`
13. `:1165` `"stopping record expired"`

Reasons 2 through 9 go through the `wedged` closure defined at `:1075-1082`;
reasons 10 through 13 are tuple arms feeding the construction at `:1169-1176`.
There are only two `state: LifecycleState::Wedged` constructions in the file
(`:964` and `:1076`), so this enumeration is exhaustive.

- **Correction.** The catalog says "the reason table is complete in one
  function." It is not: twelve reasons live in `classify` and the thirteenth,
  `:965`, is produced in `probe_lifecycle` before `classify` is ever called. The
  total of thirteen is right; the single-function claim is not.
- The sole production consumer of the field is
  `crates/daemon/src/bin/eidnara-host.rs`. A grep for `.reason` on a probe shows
  exactly one read: `:388`, inside `quarantined_observation` (`:387-395`), which
  compares against `host_runtime::UNSUPPORTED_STATE_SCHEMA_REASON` and returns `None`
  for anything else.
- So **one of thirteen** reaches the operator. In `cmd_probe` (`:588-611`) the
  forwarded case is `:598-599`, which emits reason `"unsupported_state_schema"`.
  Every other wedge falls to `:600-606`, and `LifecycleState::Wedged` maps to the
  bare string `"wedged"` at `:605`. The twelve remaining reasons are discarded
  before serialization.
- The distinction is not recoverable downstream. `remediation_for`
  (`:86-118`) keys on the emitted reason: `"wedged"` yields
  `inspect_daemon_process` (`:97-103`) while `"unsupported_state_schema"` yields
  `align_versions` (`:92`). Twelve causes therefore share one remediation.
- **A probe error collapses to the same result.** When `probe()` itself fails,
  `probed`, whose result `cmd_probe` returns,
  calls `crates/daemon/src/bin/eidnara-host.rs#instance_failure`. One of
  its arms, of `InstanceError::Insecure` and `InstanceError::NamespaceDrift`, returns exactly `("wedged", "wedged")`, the same
  words as the twelve collapsed classifier reasons. Confirmed. No probe returns the
  second one: `start` and `restart` find it when they check the namespace again.
  - **Refinement:** the catalog describes this as "erasing the distinction
    between fence incoherence and an I/O failure." An I/O failure is in fact
    distinguishable: `InstanceError::Io` maps to `("wedged", "internal_error")`
    there. The indistinguishable pair is
    `Insecure`/`NamespaceDrift` against the twelve collapsed reasons, not `Io`.
- The crate has no second channel. `crates/host-runtime/Cargo.toml` lists no `tracing`,
  `log`, or `env_logger` dependency, so the crate cannot emit these strings to a
  log even in principle. Verified.
- **Since #1504 a refused root has one.** `crates/daemon/src/bin/eidnara-host.rs#instance_failure`
  writes a line to standard error,
  the error's own text or, for a refused root, the type, the owner and the mode it read there,
  best effort: a standard error that nobody reads loses the line. A probe that
  fails with `Insecure` for the data root itself, or for a directory on the way
  to it, answers `("unavailable", "data_dir_insecure")`
  and names its directory there, and `("wedged", "wedged")`
  stands in the result line for an `Insecure` only of
  what lies beneath the root, and for `NamespaceDrift`, whose text reaches
  standard error from the two checks that pass it to `instance_failure` through
  `crates/daemon/src/bin/eidnara-host.rs#unverified` and from neither check of
  `crates/daemon/src/bin/eidnara-host.rs#start_phase`.
  `a_refused_data_root_is_named_on_stderr_beside_its_closed_words`
  (`crates/daemon/tests/lifecycle_cli.rs`) runs `status` on a root that is a
  symbolic link, asserts `unavailable` and `data_dir_insecure`, and reads the
  link's path on standard error; it compares nothing with a classifier wedge's
  output.
- **Since #1824 a classifier wedge has one too.** Beside the reason `wedged` for a
  probe's verdict, `status`, `probe`, `start`,
  `stop` and `restart` write the line of
  `crates/daemon/src/bin/eidnara-host.rs#wedged_line`: the
  probe's reason, and last a path. The path is `connection.json` or
  `host-lifecycle.json` where that file failed the security check or could not be
  read, and the
  runtime directory for every other reason. Where nobody reads a full standard
  error, each command gives the line up after 100 ms. The classifier has eleven wedge reasons at that change, one in
  `crates/host-runtime/src/lifecycle.rs#probe_lifecycle` and ten in
  `crates/host-runtime/src/lifecycle.rs#classify`: the third and the sixth of
  the list above are gone, with `quarantined_observation`. All eleven reach a
  standard error that is read, and the result line keeps the one word `wedged` for them.
  An error at the two checks of `start_phase` is still answered as `wedged`, and
  `crates/daemon/src/bin/eidnara-host.rs#left_as_seen` writes its text. An
  answer with the state `wedged` and another reason has no line of this kind: that
  of a refused launcher envelope, and a `startup_timeout`.
  The same change takes one `Io` out of `internal_error`: where the system denies
  the open of the data root or of a directory above it, the answer is
  `("unavailable", "data_dir_insecure")`, and `instance_failure` writes a fixed cause
  with that directory in place of the error's text.

## Failure scenario

1. Any wedge other than the quarantined-schema case occurs - say a replaced
   runtime directory under a live daemon, which produces reason `:965`, or a
   record that failed its security checks, which produces `:1100`.
2. `probe_lifecycle` returns a `LifecycleProbe` whose `reason` names the cause
   precisely.
3. `cmd_probe` calls `quarantined_observation` at `:598`. The reason is not
   `UNSUPPORTED_STATE_SCHEMA_REASON`, so `:389` returns `None`.
4. The match falls to `:605` and the emitted reason becomes `"wedged"`.
   `remediation_for` attaches `inspect_daemon_process`.
5. The operator receives an identical result line for a namespace replacement, a corrupt
   record, an insecure publication, a fence disagreement, an expired phase, a
   daemon-ID mismatch, and a probe that failed with `Insecure`,
   whose directory standard error names since #1504. The advice
   is the same where the causes are not. Since #1824 standard error tells the
   causes apart, and the result line and its advice do not.

## Timing windows and dependencies

No timing angle beyond a standard error that is closed, or full and unread, which loses the
line. At discovery this was a static output-coverage gap: the forwarding decision was
a single conditional at `:388`, evaluated identically on every path. The record
depends on the classifier's reason set staying complete, which
`probe-never-reports-stopped-while-either-fence-is-held` and
`clock-anomalies-do-not-invalidate-live-evidence` both rely on from the other
direction - those records reason about which verdict is correct, while this one
asks whether the correctness detail leaves the process.

## What a test must construct

For each distinguished wedge reason, assert some operator-visible output differs,
for one command on one data root with a standard error that is read, and by the
cause in the line and not by the path alone.
This is location and output coverage, not a state to construct, so the test lives
at the CLI boundary. Since #1824 the output that differs is the line on standard
error; the emitted `DaemonResult` keeps `"wedged"` by design. Two reasons are already
fixtured in-crate and can be lifted directly:
`crates/host-runtime/src/lifecycle.rs#lifetime_and_runtime_lock_disagreement_is_wedged`
produces reason 2, and
`crates/host-runtime/src/lifecycle.rs#a_replaced_eidnara_subtree_is_not_reported_stopped_while_the_daemon_lives`
produces reason 1. The probe-error path with an `Insecure` shape is run by the test
that the note on #1504 above names; what is open there is the comparison with a
classifier wedge.

The lines of three of the eleven reasons are read at the CLI boundary since #1824, in
`crates/daemon/tests/lifecycle_cli.rs`.
`emitted_check_ids_are_pinned_per_state_and_a_held_lifetime_fence_reports_wedged`
holds the lifetime fence without a runtime directory, and
`a_wedge_of_a_daemon_whose_file_is_open_to_others_names_the_file` opens each of
the two files of a running daemon to others, under five commands. They read the
prefix, the word `wedged`, that there is a cause, and the path. They compare no reason's words
with words of their own: those are
for a person, and no script may read them. The second test holds the causes of the two
files to differ under each command, and each line to hold no string of eight bytes or
more of either file and neither the key nor the daemon's id in hexadecimal digits. So
they tell two reasons apart, by the file and by the cause. The held fence ends in the
path that the other eight share, and no test
fails where a line has another reason's words and the causes of the two files still
differ, or where a line holds a number or a shorter string of either file, such as
the pid. The second test also opens `eidnara/run`
itself, which is an `Insecure` probe error, and reads that directory's path.

## Investigation log

### Q: How many distinct wedge reasons can the classifier produce, and how many reach the operator?

- Sources examined: every `state: LifecycleState::Wedged` construction in
  `lifecycle.rs` (`:964`, `:1076`); the `wedged` closure `:1075-1082` and all its
  call sites; the tuple arms at `:1141`, `:1151`, `:1155`, `:1165`; the constant
  at `:35`; a complete grep for `.reason` in `eidnara-host.rs`; `cmd_probe`
  `:588-611`; `quarantined_observation` `:387-395`; `remediation_for` `:86-118`.
- Findings: thirteen distinct strings, matching the catalog's count. Exactly one,
  `"unsupported_state_schema"`, is forwarded, via the single conditional at
  `:388`. The other twelve collapse to `"wedged"` at `:605`. **Correction:** the
  reasons are not all in one function - twelve are in `classify`, one (`:965`) is
  in `probe_lifecycle`.
- Missing evidence: none.
- Conclusion: resolved. Thirteen computed, one conveyed, twelve lost. The note on
  #1824 in the evidence trail has the count at that change: eleven computed, all
  conveyed on standard error.

### Q: Does a probe error also collapse to the same output?

- Sources examined: `crates/daemon/src/bin/eidnara-host.rs#cmd_probe` and
  `crates/daemon/src/bin/eidnara-host.rs#probed`;
  `crates/daemon/src/bin/eidnara-host.rs#instance_failure`;
  `crates/daemon/src/bin/eidnara-host.rs#remediation_for`; the dependency list of
  `crates/host-runtime/Cargo.toml`.
- Findings: confirmed for two errors - `Insecure` and `NamespaceDrift` both emit `("wedged", "wedged")`, identical to a
  collapsed classifier wedge. `Io` is distinguishable as `"internal_error"`,
  so the catalog's framing of the erased pair needs the refinement noted above.
  No `tracing` or `log` dependency exists in the crate, so the crate has no
  second channel; the host command names the path of an `Insecure` error on
  standard error since #1504.
- Missing evidence: none.
- Conclusion: resolved with a refinement. A probe error does collapse to the same
  result line, but through `Insecure` rather than through `Io`; `NamespaceDrift`
  shares the words and comes from the later check of `start` and `restart`.

### Q: Is only the forwarded reason a contract, with the other twelve as pure diagnostics?

- Sources examined: the `quarantined_observation` doc comment `:378-386`, which
  explains why that one reason must be keyed on; the closed reason union in
  `remediation_for` `:86-118`; in-crate tests asserting `observed.reason`
  directly.
- Findings: the code justifies forwarding the quarantined-schema reason because
  `InstanceGuard::acquire` refuses to start over it, so callers must key on the
  reason rather than the state. Nothing states a status for the other twelve.
- Missing evidence: no design note declaring the twelve diagnostics-only.
- Conclusion: resolved by #1824. The reasons are diagnostics for a person: the
  host command writes them on standard error, and the result line keeps `wedged`.
  When the question was asked, no operator could observe them, since the crate has
  no logging channel either.
