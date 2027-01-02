# every-declared-cli-reason-id-has-a-producer

<!-- line anchors: pinned -->

Scope note: the reason ids are the CLI's closed failure vocabulary. Where the
generation store appears below, "generation" is the on-disk content-addressed
payload generation, not the connection generation of `connection.rs`.

## Discovery trigger

`remediation_for` (`crates/daemon/src/bin/eidnara-host.rs:155-195`) is pinned by
a test to the release contract's reason-level remediations: each declared failing
id has one but `harness_unavailable`, which the contract leaves to its subreason.
Reading the table for what emits each id, rather than what maps it, separates the two
questions.

## Evidence trail

The declared list is `cli.reasons.failing_by_precedence` in
`release/host-release.json:94`, 31 entries at the survey. Surveying `crates/` for a Rust site
that emits each, excluding test code and excluding the `remediation_for` table
itself, splits them cleanly.

Twenty have a Rust producer. `internal_error`, `no_data_dir`,
`unsupported_platform`, `lifecycle_busy`, and `wedged` come from
`instance_failure` (`eidnara-host.rs:865-885`), with
`unsupported_platform` also at `:1557`. `insufficient_storage`,
`native_payload_invalid`, and `unsupported_state_schema` come from
`generation_failure` (`eidnara-host.rs:887-894`), with `native_payload_invalid` also at
`:1613`, `:1616` and `:1628`. `native_payload_missing` is at `crates/daemon/src/bin/eidnara-host.rs:1733` and
`:1751`; `startup_timeout` at `eidnara-host.rs:1308` and `:1445`;
`incompatible_daemon` at `eidnara-host.rs:1164`, `:1377` and `:2145`;
`not_running` at `eidnara-host.rs:1168`; `authentication_failed` at
`crates/daemon/src/bin/eidnara-host.rs:2139`, `:2165`, `:2251`, `:2440`, `:2455` and in
`crates/host-runtime/src/client.rs:4002`; `shutdown_timeout` in
`client.rs:874-918` and `eidnara-host.rs:2292`; `harness_unavailable` in
`crates/host-runtime/src/model_execution/mod.rs:262` and `:274`; `starting` and `stopping` are
phase strings from `crates/host-runtime/src/lifecycle.rs:299` and `:307`.
`storage_unavailable` and `storage_starting` had no producer at the survey; since
issue #1674 `crates/daemon/src/bin/eidnara-host.rs#cmd_status` emits both from the
`storage_state` of the running daemon's reply: the first as the reason of its
result and of the failing check `readiness.storage`, the second as that check's
warning. `unsupported_filesystem` had none either; since issue #2345
`crates/daemon/src/bin/eidnara-host.rs#spawn_failure` emits it where the `exec` of
the spawned daemon is refused with `EACCES` or `EPERM`.

Eleven appear in `crates/` only as their arm of `remediation_for` and nowhere
else: `unsupported_install_layout` (`crates/daemon/src/bin/eidnara-host.rs#remediation_for`),
`native_probe_unavailable` (`crates/daemon/src/bin/eidnara-host.rs:167`), `publication_invalid` (`:169`),
`publication_stale` (`eidnara-host.rs:170`), `publication_missing` (`:171`),
`unsupported_proof_version` (`crates/daemon/src/bin/eidnara-host.rs:175`), `incompatible_control` (`:176`),
`incompatible_module` (`crates/daemon/src/bin/eidnara-host.rs:178`), `incompatible_epochs` (`:179`),
`local_embeddings_starting` (`crates/daemon/src/bin/eidnara-host.rs:202`), and
`local_embeddings_degraded` (`:206`).

The list held 31 entries at that survey and holds 38 today. The seven that came
later were surveyed on their own, by name. `connections_full` comes from
`cmd_start`, `stop_phase` and `cmd_restart` in
`crates/daemon/src/bin/eidnara-host.rs`, where the daemon answered an
authenticated connect that each of its connections is taken. `data_dir_too_long` and
`data_dir_insecure` come from `instance_failure`
(`crates/daemon/src/bin/eidnara-host.rs`): the first for a data root whose setup
socket path fits no Unix socket address, the second for a root, or a directory on
the way to it, that the rule of owner, mode and link refuses or whose open the
system denies, and for a root that the environment spells with a `..` component.
`file_has_multiple_names` comes from `generation_failure` in the same file,
for a payload file, a record that selects one, or the daemon's log with a link
count above 1.
`kernel_ingestion_fail_closed` comes from `cmd_status` in the same file, and so
does `kernel_unavailable`, where the running daemon reports an open first store
beside a Kernel store that this build cannot use. `kernel_starting` has no Rust site
that emits it as a lifecycle reason: `kernelReadiness`
(`packages/opencode-plugin/src/shared/host-lifecycle/managed-policy.ts`) emits it
and `kernel_unavailable`, and the other uses of the word `kernel_unavailable` in
`crates/` are error codes and counters of other vocabularies.

For `unsupported_filesystem` the survey was completed outside `crates/`, and it
corrects the catalog. A producer does exist, in TypeScript:
`admitLifecycleFilesystem`
(`packages/plugin/src/shared/host-lifecycle/paths.ts:382-438`) returns
`reason: "unsupported_filesystem"` with `remediation: "set_data_directory"` at
`:386-390`, for a non-absolute root, an unresolvable root, a mount in
`UNSUPPORTED_FS_TYPES` (`:183` onward) or matching the `nfs`/`fuse` prefix tests
(`:424-430`), a non-local non-APFS mount on darwin (`:433`), or a `noexec` mount
(`:435-436`). `managed-policy.ts:658-664` runs it before anything is prepared, and
its comment names `preflight()` the sole authority for the outcome, which runs
admission again and answers with its reason (`policy.ts:845-851`). So the accurate statement at
the survey was that no *Rust* site produced the id, not that nothing in the workspace did.

## Failure scenario

The mis-mapping is in the Rust store, where the same physical conditions arrive
after admission has passed. Three sites turn a filesystem-capability failure into
a payload verdict.

The atomic exchange is the first. On Linux and macOS
`exchange_dirs` (`crates/host-runtime/src/store_fs.rs:112-115`) returns the raw
`renameat_with(..., RenameFlags::EXCHANGE)` errno, and the caller in
`generation.rs:1931-1934` maps it through `classify_errno` (`:111-116`). That
classifier sends `ENOSPC` and `EDQUOT` to `InsufficientStorage` and every other
errno to `invalid("atomic digest-target exchange failed")`, so `EINVAL`,
`ENOSYS`, and `EOPNOTSUPP` from a filesystem without `RENAME_EXCHANGE` or
`RENAME_SWAP` all become `NativePayloadInvalid`. On any other platform the cfg
arm at `store_fs.rs:117-120` returns `EOPNOTSUPP`, which the same classifier
maps to the same class - though `unsupported_platform` fires earlier there, so
that arm is unlikely to be the observed reason.

The portable rename fallback is the second. `rename_no_replace` (`store_fs.rs:53-79`)
handles missing `renameat2` flags gracefully: `EINVAL`, `ENOSYS`, and
`EOPNOTSUPP` fall through to an occupancy check (`:69-73`). But the fallback's
own `renameat` at `:74` returns every errno other than `EEXIST` and `ENOTEMPTY`
raw (`:77`), and the caller at `generation.rs:1320-1321` maps it through
`classify_errno(e, "generation rename failed")`, which is where a cross-device
`EXDEV` or a read-only-mount `EPERM` lands as `NativePayloadInvalid`; the
preceding `statat` failure at `store_fs.rs:72` takes the same path.

All of these capability failures are `GenerationError::NativePayloadInvalid`, which
`generation_failure` maps at `eidnara-host.rs:890` to
`("stopped", "native_payload_invalid")`. Its remediation, per both the contract
and `remediation_for` at `eidnara-host.rs:164`, is **`reinstall_eidnara`**. A user whose
payload bytes are entirely intact, and whose only problem is a data root on a
filesystem that cannot perform an atomic same-directory exchange or a same-device
rename, is told to reinstall Eidnara. The precedence table makes the
substitution worse rather than neutral: `unsupported_filesystem` sits at index 4
and `native_payload_invalid` at index 8, so the correct diagnosis is also the
higher-precedence one.

## Timing windows and dependencies

No timing angle. The enabling state is structural: the exchange at
`generation.rs:1402` is reached only when `rename_no_replace` reported the digest
name occupied (`:1360-1362`), validation of that occupant failed (`:1373`, falling
to `:1378`), and the digest is not protected (`:1378`). So the fault needs a
corrupt unprotected occupant at the
digest name, on a filesystem lacking atomic exchange. Groups with
`current-profile-never-names-an-unvalidatable-generation`, which owns the same
promotion path.

## What a test must construct

A data root on a filesystem without `RENAME_EXCHANGE` - or an injected
`EOPNOTSUPP` at `exchange_dirs` - plus a corrupt unprotected occupant at the
digest name, asserting the emitted reason is not `native_payload_invalid`. Nothing
constructs it. Since issue #2345 a unit test of `spawn_failure` holds the reason of a
refused spawn, and a test of `start` and `restart` the command's answer
(`crates/daemon/tests/lifecycle_cli.rs#a_daemon_binary_that_may_not_be_run_is_the_file_systems_fault_and_another_failure_is_not`);
neither constructs a failed exchange or rename of the store. An adjacent test,
`remediation_mapping_matches_release_contract` (`eidnara-host.rs:2988-3089`), compares
the table with the contract for each id the contract declares, and for the arms its
own list names, and holds `harness_unavailable` to none; it says nothing about
whether any id can be emitted.

## Investigation log

### Q: None recorded in the catalog. Verified here instead: does every declared id have a producer, and what do the conditions for `unsupported_filesystem` actually map to?

- Sources examined: `release/host-release.json:94` onward, all 31 entries;
  a per-id grep of `crates/`; `eidnara-host.rs:155-195`, `:865-894`,
  `:2988-3089`; `store_fs.rs:112-120`, `:53-79`; `generation.rs:111-116`, `:1307-1374`,
  `:1897-1900`;
  `packages/plugin/src/shared/host-lifecycle/paths.ts:178-196`, `:355-438`;
  `managed-policy.ts:658-664`; `policy.ts:845-851`.
- Findings: 20 ids have Rust producers, 11 do not. `unsupported_filesystem` has a
  TypeScript producer at `paths.ts:388`, so the catalog's "nothing in the
  workspace produces it" is an overstatement of a true narrower claim. The
  mis-mapping is confirmed at three sites, all landing on `native_payload_invalid`
  and therefore on `reinstall_eidnara`.
- Missing evidence: the 11 ids with no Rust producer were surveyed only
  within `crates/`. A partial sweep showed `unsupported_install_layout` and
  `native_probe_unavailable` referenced from plugin and CLI TypeScript, and the
  three `publication_*` ids appearing only in the contract, the generator script
  `scripts/generate-host-release-manifest.ts:325-329`, and the generated
  `release/generated/host-release-contract.rs`. I did not complete that sweep,
  so I cannot say whether those 11 are producible.
- Conclusion: partially resolved. The property is false for at least one id on
  the Rust side and the misdiagnosis is verified end to end. Whether it is false
  for the other 11, and in which language each is meant to be produced, needs the
  TypeScript half of the survey finished before any count is asserted.
