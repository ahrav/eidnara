# dec-a-project-tier-can-write-leaves-outside-the-documented-allow-list

## Discovery trigger

The discovery compared a prose allow-list with a separate project-tier read
block. The active property instead checks the explicit permissions in the
[catalog record](../catalog.md#dec-a-project-tier-can-write-leaves-outside-the-documented-allow-list)
against the classified merge. An implementation-derived allow-list cannot serve
as the oracle for an accidental policy change.

Source snapshot: working tree based on
`74044960ee91641dec95c8552f15282844a18b13`, verified
2026-09-09. Rust references below name `crates/daemon/src/config.rs`.
TypeScript references name files under `packages/opencode-plugin/src/config/`.
The [PR's decisions](https://github.com/ahrav/eidnara/pull/330) establish the
tier policy of that snapshot, which kept `memory.enabled` and
`memory.auto_promote` project-allowed. [#1308](https://github.com/ahrav/eidnara/pull/1308)
replaces that decision for these two switches only: a project may only turn
either off, as Section 7.9 of `docs/host-wire-protocol.md` and the schema descriptions
of both keys in `packages/opencode-plugin/src/config/schema/eidnara.ts` state.
Source and tests establish implementation evidence. The absent source-catalog
`CONFIGURATION.md` is not current evidence. A Rust reference labeled "in the
current tree" and each reference of the form `file#name` name a definition of the
current tree, a reference to a line of a `packages/`
or `docs/` path names it in the current tree, and every
other line reference names the snapshot. The historical discovery notes keep
the sources of their time.

## Evidence trail

`ConfigKey::pointer()` (`config.rs:588-618`) names 25 consumed keys.
`tier_class()` (`:657-693`) assigns 14 to `UserOnly`, nine to
`ProjectAllowed`, and two to `ProjectRaiseOnly`. These counts describe the
source snapshot, not the expected policy used by the check. In the current tree,
`tier_class()` (`crates/daemon/src/config.rs#tier_class`) assigns 26 of 38 keys
to `UserOnly`, five to `ProjectAllowed`, and seven to `ProjectRaiseOnly`:
`execute_threshold_percentage`, `memory.enabled`, `memory.auto_promote`,
`memory.auto_capture`, `memory_reviewer.enabled`, `terse_text_compression.enabled`, and
`terse_text_compression.min_chars`.

`merge_tiers_with_warnings` (`:710-755`) applies the user tier first, then
examines each supplied project key. A user-only key warns without calling
`apply_key`. An allowed key uses the same parser as the user tier. A raise-only
key is applied to a candidate and accepted only when its tightening predicate
holds. A changed but rejected candidate warns; an unchanged candidate does not.
The effective threshold is clamped to `[1, 90]` after the merge.

The predicates at `:682-692` require a higher threshold or a gate transition
from open to closed. In the current tree the predicates for `memory.enabled`,
`memory.auto_promote` and `memory.auto_capture`
(`crates/daemon/src/config.rs#tier_class`) require the switch to go from
true to false, and a rejected value warns with "project tier
may only turn it off" (`crates/daemon/src/config.rs#TURN_OFF_ONLY_REFUSAL`). The predicates for
`memory_reviewer.enabled` and `terse_text_compression.enabled` are of that form and have that warning, over a
default of false. With the review go `source_capture.enabled` and `contradiction_candidates.enabled`
where the review alone had turned them on. The one for `terse_text_compression.min_chars` requires a
higher value, and a lower one warns with "project tier may only raise it"
(`crates/daemon/src/config.rs#RAISE_ONLY_REFUSAL`). The loaders hold both keys to
the same through `constrainProjectTextCompression`
(`packages/opencode-plugin/src/config/project-security.ts#constrainProjectTextCompression`),
which also removes, with a warning, a project length that is no whole number
from the user's own through 10000. The daemon differs for two of these: it
reads a whole number above 10000 as 10000, and reads no value from one that is no
whole number and stays silent. Neither shortens more than the user asked for.
For the switches of memory the TypeScript
loaders reach the same effective values before the merge through
`constrainProjectMemorySwitches`
(`packages/opencode-plugin/src/config/project-security.ts#constrainProjectMemorySwitches`), which
removes any project leaf other than a literal `false` over a user `false`. The
daemon and the loaders read a `memory.enabled`, `memory.auto_promote` or
`memory.auto_capture` that is no boolean one way: as the `false` of its tier, with
a warning that names the key and the file, also where the other tier holds a
literal `true` or `false`. A `memory` that is no object counts so for each of the
three (`crates/daemon/src/config.rs#switch_at`,
`packages/opencode-plugin/src/config/project-security.ts#memorySwitchIn`). A
project's `memory.auto_search.enabled` of such a form counts as a project `false`,
and a user's as a user `false`, which a project `true` still overrides. A tier file
that gives no object counts as a `false` of its tier for each of the four; at the
daemon an earlier object that it holds of that file stands in for it, and a loader
holds none.
For a project's `enabled` at the top level that is not `true` the daemon keeps
the project's memory off, and the loaders drop the key with a warning and read
memory as if the key were not there.

Before any of this each reader judges the project's root, its `.eidnara` directory and the file
(`crates/daemon/src/config.rs#read_project`,
`packages/opencode-plugin/src/config/project-security.ts#whatCountsOfProject`): each has to be
the user's, and by its mode writable for no other account, where the user's private group is no other
and the sticky bit is no excuse. Where one is not, or the look at it fails, the reader goes on with a tier that
holds the file's noes alone, in each spelling that the daemon takes for one and each as a literal `false`: the four switches of memory in each reader, and in the daemon
that of the review. A `false` of `terse_text_compression.enabled` and a `min_chars` go with them, and the merge takes
the second where it is higher. Such a tier brings no rejection, so the admission is the user's tier's, and one warning
names the file; one that does not parse has the reader's standing lines in its place, one in the daemon and two in each
plugin. A file that cannot be read, and a link in its place, is refused as before below any root. An object that
the daemon admitted while the three were the user's alone stands in for a file that does not parse, and one that it
took from such a tier stands in for none, but its noes stay in force beside a refused file (`keeps_noes_in`). The daemon looks again at each load, since a held tier goes by the stamp of the file, which a change of
the root's mode does not move. The tier of the checkout's root above a route's root
(`crates/daemon/src/config.rs#checkout_root_above`) gets no look: it turns memory, capture or the review off and sets nothing
else from any root. An access list is not read, and an account in the user's private group passes.

The loaders keep a literal `false` through schema recovery with
`keepMemorySwitchOptOuts`
(`packages/opencode-plugin/src/config/project-security.ts#keepMemorySwitchOptOuts`). A parse
that falls back to schema defaults restores the switches from its own input, so
a user-tier parse keeps the user's `false` (OpenCode
`packages/opencode-plugin/src/config/index.ts#pluginConfigFromParse`, Pi
`packages/pi-plugin/src/config/index.ts#parsePiConfig`). A merged parse that cannot be
repaired returns a clone of the validated user tier and ignores the project
config for that load, but for its memory switches (the same two functions). After the merged parse, each
loader restores a `false` from both tiers as their files were read, the user's behind
the replacement of its tokens, and takes a project's `true` for the search hint
(`packages/opencode-plugin/src/config/index.ts#inspectPluginConfig`,
`packages/pi-plugin/src/config/index.ts#loadPiConfigDetailed`). The loaders take the
two (`packages/opencode-plugin/src/config/project-security.ts#memoryOptOutTier`) ahead
of `stripUnsafeProjectConfigFields`, which deletes a `memory` that is no object; in Pi this also restores a
project `false` that the fallback to a user block dropped.

The schedule is user-only (`config.rs:667`), so a project cannot
reopen the gate through `memory_classifier.tasks.review-user-memories.schedule`.
`memory_classifier.inject_docs` is also user-only (`:669`), in agreement with the
catalog's configuration-table row. `smart_drops` and `temporal_awareness` are
project-allowed (`:680-681`); a project may override either boolean direction,
not only its default value.

The twelve privileged keys of the snapshot are named at `:627-640`. Their
budget keys are `memory.injection_budget_tokens`, its `memory.budget_tokens`
alias, `memory.user_profile_budget_tokens`, and
`history_summarizer.context_limit_tokens`. The `const` assertion at `:696-708`
forbids `ProjectAllowed` for a privileged key. It does not enforce the complete
policy: changing a user-only key to raise-only, or changing an unprivileged
key's class, needs an independent expected result to detect it. In the current
tree `privileged()` (`crates/daemon/src/config.rs#privileged`) names 26 keys,
including `memory.enabled` and `memory.auto_promote`, so a change of either
switch to `ProjectAllowed` fails to compile.

The daemon reads project config itself (`:262-274`), so TypeScript filtering
does not replace the Rust policy. TypeScript independently removes project
`cache_ttl` and
`memory.injection_budget_tokens`
(`packages/opencode-plugin/src/config/project-security.ts#stripUnsafeProjectConfigFields`). The guidance path is resolved
after the merge from the user tier only (`config.rs:278-279`, `:408-419`);
its `apply_key` arm intentionally does nothing (`:921-923`).

## Failure scenario

A regression classifies `memory_classifier.inject_docs` as project-allowed and removes
its privileged mark. A project setting it to `true` then overrides a user
setting it to `false`. The documented user-only rule must fail even if an
implementation-derived permission list accepts the change. This is a regression
scenario, not observed behavior at the source snapshot.

## Timing windows and dependencies

No injected fault is needed. Reachability is `explicit-config-only`: construct
a project `.eidnara/eidnara.jsonc` with a value that differs from the user tier.
`effective_with_warnings` reads that path and merges the tiers at
`config.rs:262-274`. User-only versus user-plus-project comparisons must use
the same user config and defaults.

## What a test must construct

Use the catalog's fixed key lists to construct distinct user and project values,
including both boolean directions, both threshold directions, and the schedule
alias, with a distinct project value for each of the 26 user-only keys the
catalog Check names. Assert final values and warning keys independently of
`tier_class`, `privileged`, and `ALL`. Include the user-only guidance-path
resolution, not only the in-memory merge.

Observe tier policy and file admission apart. In the in-memory merge, the
project tier is read only through the registered pointers, so a key outside
`ConfigKey::pointer()` leaves the effective config unchanged, except a `memory`
that is no object, which reads as each of the four switches off, a
`memory.auto_search` that is no object, which reads as its `enabled` off, and the keys by which
`switch_keys`, a top-level `memory.auto_promote` and a project's top-level
`memory.auto_capture` turn a memory switch off. File admission is
a separate verdict: an unknown key inside the `history_summarizer` or
`compaction` block of a file-backed tier, but for a project's file that is not the user's alone, marks the configuration `Unresolved`
and withdraws fold authority (`authority_rejections`,
`crates/daemon/src/config.rs#authority_rejections` in the current tree), even when a previously
admitted copy of that tier still supplies its values, apart from each of the four
switches that the rejected tier reads as off, where no project turns the search
hint of a rejected user's file on again.

Existing checks remain `unaudited`. The first seven are snapshot evidence at
`74044960e`:

- `config.rs:1297-1302`, `:1317-1350`, and `:1353-1387` assert specific
  threshold and budget outcomes with literal expectations.
- `:1407-1446` asserts auto-search and terse_text_compression project overrides.
- `:1458-1480` asserts docs-injection rejection and a temporal override;
  `:1916-1931` asserts that project config cannot turn user docs injection off.
- `:1637-1666` asserts that project flags and schedules cannot open a closed
  user-memory gate, and a no-op closed gate emits no warning.
- `:1671-1700` pins the snapshot's twelve privileged names and rejects
  `ProjectAllowed` for them, but does not pin each key's exact class.
- `:1705-1815` supplies all 25 keys registered at the snapshot and asserts
  selected outputs, including all three effective token budgets. Its warning
  count at `:1786-1796` is derived from the implementation's classes.
- `:1820-1855` checks pointer registration and prohibits raw `.pointer("`
  reads. It does not establish permissions or detect a `Value::get` read or a
  runtime-built pointer that bypasses the table.
- In the current tree, `privileged_keys_are_the_model_budget_and_schedule_levers`
  (`crates/daemon/src/config.rs#privileged_keys_are_the_model_budget_and_schedule_levers`) pins 26 privileged names, including
  the three memory switches, and the hostile fixture
  (`crates/daemon/src/config.rs#hostile_project_tier_cannot_change_privileged_values_and_warns_per_key`) supplies all 38 registered keys with
  a warning count derived from the classes.
- In the current tree, `project_tier_may_only_turn_memory_and_auto_promote_off`
  (`crates/daemon/src/config.rs#project_tier_may_only_turn_memory_and_auto_promote_off`) asserts four rows for each memory
  switch: user `false` with project `true`, which reads `false` with the exact
  warning; user `true` with project `false`, which reads `false` with no
  warning; and no user tier with project `true` and with project `false`, which
  read the project value with no warning. It has no row whose project value
  equals the user's. The OpenCode and Pi loader tests named "project memory
  switches" assert the agreeing-false row, a non-boolean project value over a
  user `false` (the loaders warn of the ignored value and of its form),
  both switches in one project block, and the opt-outs through schema recovery.
- In the current tree, `a_project_turns_text_compression_off_and_not_on`
  (`crates/daemon/src/config.rs#a_project_turns_text_compression_off_and_not_on`) asserts six pairs of
  the two tiers, among them no user tier with project `true`, which reads `false`
  with the exact warning, and
  `a_project_raises_the_length_for_text_compression_and_does_not_lower_it`
  (`crates/daemon/src/config.rs#a_project_raises_the_length_for_text_compression_and_does_not_lower_it`)
  asserts five project lengths over a user's 900. The loader tests of both
  plugins assert the rule for their own merge.
- In the current tree,
  `the_users_file_alone_turns_the_review_on_with_its_model_and_evidence_consents`
  (`crates/daemon/src/config.rs#the_users_file_alone_turns_the_review_on_with_its_model_and_evidence_consents`)
  asserts twelve pairs of the two tiers. Ten have no warning: a project's `false` over a user's
  `true` with neither, one and both consents turned on by the user's file, over a user's `false`
  and over a user's file that names no switch; a `true` over a `true`; and a value that is no
  boolean, three of them over a user's `true` and one over a `false`. A project's `true` over a
  user's `false` and over no user tier reads `false` with the exact warning. The plugins delete
  the block.
- In the current tree,
  `memory_reads_off_wherever_a_parsed_tier_does_not_leave_it_on` loads sequences
  of both files through one configuration cache and asserts `memory.enabled`, the
  admission and each warning that names `/memory/enabled`: for values that are no
  boolean, a `memory` that is no object, and the opt-out of a rejected tier.
- In the current tree, `a_wrong_form_names_its_key_and_its_file` in
  `crates/daemon/src/config.rs` and the case of that name in
  `packages/pi-plugin/src/config/index.test.ts`, which runs both loaders, assert for
  each of the four switches and each tier the value and the warning. The rows of
  `memory-switch-cases.json` hold the three readers to one record, but for the
  differences that `PLUGIN_DIFFERS` in
  `packages/opencode-plugin/src/config/__tests__/memory-switch-cases.ts` names with their reasons.

These checks justify partial exercise, not a complete independent policy oracle.

## Investigation log

### Historical discovery notes

The two entries below retain the original investigation from the
[pre-refresh evidence snapshot](https://github.com/ahrav/eidnara/blob/eccca05ec111fdf39df3795f08b7ca31ee713d96/docs/properties/daemon/decisions/evidence/dec-a-project-tier-can-write-leaves-outside-the-documented-allow-list.md).
Their line references and conclusions describe discovery-time sources, not
the source snapshot verified above. They do not support the active confidence
claim; the current disposition follows them.

### Q: Is `smart_drops` intended to be project-overridable?

- Sources examined: `config.rs:6-7` (the allow-list, which omits it);
  `config.rs:467-469` (user tier) and `:541-543` (project tier), which are
  symmetric and therefore look deliberate; `CONFIGURATION.md:752` (source-catalog path, not present at HEAD) (default
  `false`) and `:767` (the "stays off while cache stability is being validated"
  rationale); `selection.rs:1229` and `:1236` (the gates).
- Findings: the code is symmetric and tested, which argues for deliberate. The
  header and `CONFIGURATION.md:767` (source-catalog path, not present at HEAD) argue that enabling it is a decision the user
  makes knowingly. Those two positions are in tension for a repository-supplied
  config, which the user does not author.
- Missing evidence: whether the TypeScript leg applies the same tiering. The
  repository has a `packages/plugin/src/config/project-security.ts` (source-catalog path, not present at HEAD) whose name
  suggests a per-leaf project policy exists there; reading it is outside 4f scope
  and would settle whether the two legs agree.
- Conclusion: needs human input. Either the header should name the three leaves or
  the project block should stop applying `smart_drops`.

### Q: Are the other two leaves harmful from a project tier?

- Sources examined: `config.rs:132-133` (both default `true`); the consumers,
  `inject_docs` gating the `<project-docs>` sub-block (`project_docs.rs` per the
  scope map at `:342`) and `temporal_awareness` gating the temporal gap overlay
  (`crates/daemon/src/transform.rs#temporal_gap_prefix`).
- Findings: a project can only turn them off, which removes content rather than
  adding it. `inject_docs: false` from a project means the repository declines to
  have its own `ARCHITECTURE.md` and `STRUCTURE.md` injected, which is a coherent
  thing for a repository to want.
- Missing evidence: none.
- Conclusion: resolved with answer. Both are outside the stated policy but neither
  is an escalation, so the record's impact statement rests on `smart_drops` and
  the memory budget.

### Q: Does the classified merge settle the discovery's policy questions?

- Sources examined: the PR's explicit decision to retain `smart_drops` and
  `temporal_awareness` as project-allowed; `config.rs:657-693`; the merge at
  `:710-755`; the tests listed above; for the two memory switches, #1308,
  Section 7.9 of `docs/host-wire-protocol.md`, and the schema descriptions named in
  the source snapshot section.
- Findings: the policy explicitly permits both flags, denies project docs
  injection and schedules, and only lets a project close the user-memory gate.
  #1308 replaces the snapshot's decision for `memory.enabled` and
  `memory.auto_promote` only: a project may only turn either off. The catalog's
  explicit permissions are the expected contract; the class table is the
  implementation checked against it.
- Missing evidence: a full independent per-key policy regression check.
- Conclusion: resolved with answer for policy intent. Exercise remains partial;
  existing tests are recorded as unaudited rather than claimed as full proof.
