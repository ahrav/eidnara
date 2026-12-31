# Fold authority (M1 and M2)

<!-- line anchors: pinned -->

This part catalogs fold authority and session metadata bounds, as specified
by [#834](https://github.com/ahrav/eidnara/issues/834) and landed by
milestones M1 (tickets #852 to #856) and M2 (tickets #857 to #859). It
carries the 28 records of the specification: FA-E01 to FA-E14 (existing
behavior at `265df096` that the milestones preserve or deliberately
invalidate) from #834's first comment, and FA-N01 to FA-N14 (new
obligations, each with a falsifier) from the specification body. It also
carries the 17 knowledge-delivery records of
[#1060](https://github.com/ahrav/eidnara/issues/1060), KD-E01 to KD-E04 and
KD-P01 to KD-P13, and KD-E05, the project-memory epoch hold that succeeds KD-E02,
under "Knowledge delivery records (#1060)". The record
text follows the specification; `Reachability`, `Exercised`, `Confidence`,
and `Existing check` are re-derived here against the landed code and the
recorded PR runs.

## Evidence boundary

Code references are verified at `0ff62b29a`, the code tip of #859 PR C
(`fold-authority/m2-exit-bounds`), unless a record names another tree;
package references are verified at `d7b330113`, the package tree all three
slices share (no file under `packages/` changes between PR A and PR C).
#859 lands in three stacked slices: PR A (`fold-authority/m2-exit`) on
`main` at `74e347d9e`, PR B on PR A, and PR C on PR B. `main` holds #905 and
#906 with their review commits (merges `21681e0ea` and `74e347d9e`). A
reference the specification cites at `265df096` that moved or was deleted is
corrected in the record's evidence file. Every other `file:line` was carried
to `0ff62b29a` (or `d7b330113`) through the diffs from the tree it was last
verified at, then checked against the current line. A record that names an
earlier commit of the stack as a state (`286ffaf81` or `d7b330113` for PR A,
`b45416ac0` for PR B, `bdf564e3a` through `78fc312db` for PR C) describes the
tree before a later slice changed it. The pre-rebase commits stay reachable
under the `fold-authority/*-prerebase` branches. #1308 restored the citations
an earlier sweep had moved by later changes' line offsets to their lines at
these trees, resolved by symbol, and labels a location it adds in its own tree
"in the current tree". Sweeps left other citations that match neither their tree
nor the current one; where a line does not show the cited symbol, resolve it
by the symbol.

`Exercised` cites the recorded run of the PR that supplies it. The recorded
runs are the gate tables of the PR descriptions:

| PR | Ticket | Branch | Head at read | Base | Merge on `main` |
| --- | --- | --- | --- | --- | --- |
| #898 | #852 | `fold-authority/m1-loader-parity` | `4c964f93a` | `main` | `dd5dcc170` |
| #899 | #853 | `fold-authority/m1-conflict-disposition` | `566a35c10` | `main` | `f653cecc4` |
| #900 | #854 | `fold-authority/m1-setup-doctor` | `2effd440f` | `main` | `38b816f33` |
| #903 | #855 | `fold-authority/m1-daemon-authority` | `ccab18208` | `main` | `09f76a917` |
| #904 | #856 | `fold-authority/m1-plugin-authority` | `0023302db` | `main` | `73bf811de` |
| #905 | #857 | `fold-authority/m2-identity-rows` | `5d9ff4581` | `main` | `21681e0ea` |
| #906 | #858 | `fold-authority/m2-derived-state` | `f6dde3fa3` | `main` | `74e347d9e` |
| #859 PR A | #859 | `fold-authority/m2-exit` | `fd0b52aa5` | `main` (`74e347d9e`) | open |
| #859 PR B | #859 | `fold-authority/m2-exit-covered-systems` | `b45416ac0` | `fold-authority/m2-exit` | open |
| #859 PR C | #859 | `fold-authority/m2-exit-bounds` | the commit that adds this catalog | `fold-authority/m2-exit-covered-systems` | open |

The #859 runs are recorded in the gate blocks of the three #859 PR
descriptions, which are being opened now. Each block names its command, the
commit it ran at, and its result counts:

- PR A: the full workspace test run at `fd0b52aa5` (6,124 passed, 0 failed,
  66 ignored), with fmt, clippy, rustdoc, and the comment-marker script
  green. PR A holds `286ffaf81`, `d7b330113` (comments and the regenerated
  TUI tree only), and `fd0b52aa5` (the bound for the archive fold sequence).
- PR B: the full workspace test run at `b45416ac0` (6,131 passed, 0 failed,
  66 ignored), with the same gates green.
- PR C: the full workspace test run at `0ff62b29a` (6,156 passed, 0 failed,
  66 ignored), with the same gates green. PR C holds `bdf564e3a`,
  `6267f66d4` (the store-side cut of the abandon path's failure detail),
  `6fc85742f` (bounds checked on redacted forms for stored diagnostics, the
  task-list setter and capture, and the synthetic task-list pair),
  `186f3c076` (final shaping of metadata text in the store, prefixes stable
  under both redactors, a 1,024-byte `last_recut` bound, and stored-form
  state-sync checks), `e02b22383` (the composite metadata witness and
  caller-side and receipt-retention tests), `78fc312db` (the render identity
  bound counts all five request inputs), `0ff62b29a` (bounds for the
  summarizer's withdrawal and abandon records), and the commit that adds
  this catalog, which changes no code, so the run at `0ff62b29a` stands for
  PR C's head.
- TypeScript: `bun run check:repo` (4,849 passed, 0 failed) and the plugin
  smoke check green, on the package tree `d7b330113` the three slices share.

A test named green in PR A's run also ran green in PR B's and PR C's runs
unless the record says otherwise.

### Update for #1060 (tickets #1061 to #1065)

FA-E01, FA-E02, FA-N05, FA-N06, and the KD records cite code and tests at
`07ea883b5`, the head of #1071, which holds the four stacked code PRs of
#1060; the records were first read at `a15da13a4` and every `file:line`
was moved to `07ea883b5` by a line diff and re-read there. KD-E05 cites the
tree at the head of the change that adds it, and later tests by name.
Every other
record keeps the boundary above. The recorded runs are
the verification blocks of these PR descriptions:

| PR | Ticket | Branch | Head at read | Base | Recorded run |
| --- | --- | --- | --- | --- | --- |
| #1068 | #1061 | `delivery/1061-daemon-pi-native-witnesses` | `f04c54e4d` | `main` (`08de9051a`) | `cargo +1.98 nextest run --profile ci -p daemon --lib` 1,871 passed; workspace clippy, fmt, and rustdoc green; CI green |
| #1069 | #1062 | `delivery/1062-pi-every-mode-delivery` | `6d527babf` | #1068 | `bun run check:repo` exit 0 (pi-plugin 421 passed) |
| #1070 | #1063 | `delivery/1063-opencode-whole-array` | `dbdac1150` | #1069 | `bun run check:repo` exit 0 at `6c6368174`; opencode-plugin 3,786 passed and smoke green at `dbdac1150` |
| #1071 | #1064 | `delivery/1064-e2e-delivery-witnesses` | `07ea883b5` | `main` | the three new end-to-end files green against the built fixture; `validate-mode-manifest` and `check:repo` green |

#1068 to #1071 have merged to `main` (#1071 as `9312f69c5`, whose tree
equals `07ea883b5`); a record that cites one of them cites the stack head
above.

## Scope

The records cover five surfaces: the configuration loaders (Rust
`crates/daemon/src/config.rs`, the OpenCode plugin's `config/`, the Pi
plugin's loader, and the CLI's mode resolution); conflict disposition, setup,
and doctor in the CLI and the plugin; the daemon's durable per-session fold
authority and its native gate; the plugin's status surfaces; and the
session's durable metadata, its identity rows, derived state held in the
daemon cache, and the selected-identity budget. Canonical window-protocol
records live in `docs/properties/window-protocol/`; this catalog links shared
obligations to those records. WP-E10 shares FA-E03's durable-text guard.

## Reachability classes

- `default-production` - reached by a default install. An empty summarizer
  chain is the default, so native authority is the default path.
- `explicit-config-only` - reached only with an admitted, non-empty
  summarizer chain or, since #2431, an admitted `compaction.edits`
  (`crates/daemon/src/config.rs#serves_edits`), so the session's stored
  authority is Eidnara's.
- `test-only` - reached only by a test seam.

Each record states the evidence for its label.

## Index

| ID | Record | Type | Check | Surface | Status | Exercised | Owner |
| --- | --- | --- | --- | --- | --- | --- | --- |
| FA-E01 | [`fa-e01-additive-retains-ingress-identities`](#fa-e01-additive-retains-ingress-identities) | safety | `always` | daemon | invalidated | yes | #903 (#855), #905 (#857); #1068 (#1061) output-shape witness |
| FA-E02 | [`fa-e02-raw-mode-controls-host-surfaces`](#fa-e02-raw-mode-controls-host-surfaces) | safety | `always` | plugin, pi | invalidated | yes | #898 (#852); #904 (#856); #1069 (#1062) off-mode Pi clauses; OQ-4 refusal text for an empty chain (needs human input) |
| FA-E03 | [`fa-e03-whole-meta-refuses-oversize`](#fa-e03-whole-meta-refuses-oversize) | safety | `always` | store | active | partial | #905 (#857), #859 PR A, #859 PR C; first-commit refusal witness unowned (shared with WP-E10); covered-row refusal witness unowned |
| FA-E04 | [`fa-e04-selected-identities-follow-the-whole-range`](#fa-e04-selected-identities-follow-the-whole-range) | safety | `always-or-unreached` | summarizer | invalidated | partial | #859 PR C, #859 PR A, #905 (#857); mixed-range count unasserted |
| FA-E05 | [`fa-e05-empty-chain-refusal-is-late-and-change-gated`](#fa-e05-empty-chain-refusal-is-late-and-change-gated) | safety | `always` | daemon | invalidated | partial | #903 (#855), #904 (#856); #859 PR A; ignored no-fire commit error unowned |
| FA-E06 | [`fa-e06-route-snapshots-and-background-work-have-different-lifetimes`](#fa-e06-route-snapshots-and-background-work-have-different-lifetimes) | reachability | `sometimes` | daemon | active | partial | #903 (#855); #859 PR A; firing across route teardown unowned |
| FA-E07 | [`fa-e07-empty-baseline-and-absent-baseline-have-permissive-helper-semantics`](#fa-e07-empty-baseline-and-absent-baseline-have-permissive-helper-semantics) | safety | `always` | daemon | active | yes | #906 |
| FA-E08 | [`fa-e08-empty-served-history-means-unserved-and-cold`](#fa-e08-empty-served-history-means-unserved-and-cold) | safety | `always` | daemon | active | yes | #906; production reachability of a known-empty history unowned |
| FA-E09 | [`fa-e09-missing-identities-have-consumer-specific-policies`](#fa-e09-missing-identities-have-consumer-specific-policies) | safety | `always` | daemon, store | active | partial | #905; empty-selected-set witness unowned |
| FA-E10 | [`fa-e10-rust-model-resolution-is-user-jsonc-only`](#fa-e10-rust-model-resolution-is-user-jsonc-only) | safety | `always` | daemon | invalidated | partial | #898 (#852); #859 PR A; final-component symlink witnessed for the user and the project tier |
| FA-E11 | [`fa-e11-typescript-expands-user-config-and-rejects-module-keys`](#fa-e11-typescript-expands-user-config-and-rejects-module-keys) | safety | `always` | plugin, pi | invalidated | yes | #898 (#852); #904 (#856) last TypeScript gate |
| FA-E12 | [`fa-e12-cli-mode-resolution-does-not-use-the-plugin-loader`](#fa-e12-cli-mode-resolution-does-not-use-the-plugin-loader) | safety | `always` | cli | invalidated | yes | #898 (#852), #900 (#854); #904 (#856) last TypeScript gate |
| FA-E13 | [`fa-e13-conflicts-disable-and-repair-toward-off`](#fa-e13-conflicts-disable-and-repair-toward-off) | safety | `always` | plugin, cli | invalidated | partial | #899 (#853), #900 (#854); #904 (#856) last TypeScript gate; TUI startup witness unowned |
| FA-E14 | [`fa-e14-native-status-conflates-pruning-with-folding`](#fa-e14-native-status-conflates-pruning-with-folding) | safety | `always` | plugin | invalidated | yes | #899 (#853), #904 (#856) |
| FA-N01 | [`fa-n01-config-derived-authority`](#fa-n01-config-derived-authority) | safety | `always` | daemon, plugin, pi, cli | active | yes | #898 (#852); #859 PR A; #904 (#856) last TypeScript gate; "never `false`" reading (needs human input) |
| FA-N02 | [`fa-n02-first-commit-adopts-authority`](#fa-n02-first-commit-adopts-authority) | safety | `always` | daemon, store | active | yes | #903 (#855); #859 PR A; two-route concurrent adoption unowned (refinement) |
| FA-N03 | [`fa-n03-authority-change-requires-quiescent-bind`](#fa-n03-authority-change-requires-quiescent-bind) | safety | `always-or-unreached` | daemon, store | active | yes | #903 (#855); #859 PR A; busy summarizer through a reopened handler unowned |
| FA-N04 | [`fa-n04-quiescent-change-completes`](#fa-n04-quiescent-change-completes) | liveness | `always-or-unreached` | daemon, store | active | partial | #903 (#855); #859 PR A; post-kill obligation (b), a kill between the reset commit and the pass commit, unowned |
| FA-N05 | [`fa-n05-native-authority-gates-fold-work`](#fa-n05-native-authority-gates-fold-work) | safety | `unreachable` | daemon | active | partial | #903 (#855); #859 PR A; #1068 (#1061) native 96 percent first-unit witness (the rerun caller has structural coverage only); wrapup ordering before snapshot and boundary work uncounted (needs human input) |
| FA-N06 | [`fa-n06-native-state-stays-additive`](#fa-n06-native-state-stays-additive) | safety | `always` | daemon, store | active | partial | #903 (#855), #905 (#857), #906 (#858); #859 PR A; #1068 (#1061) Pi passes; "bootstrap" writer (needs human input) |
| FA-N07 | [`fa-n07-conflict-disposition-is-authoritative`](#fa-n07-conflict-disposition-is-authoritative) | safety | `always` | plugin, cli | active | partial | #899 (#853), #904 (#856); TUI startup under `warn` unowned; TUI reading of a load failure (needs human input) |
| FA-N08 | [`fa-n08-repair-uses-the-proposed-document`](#fa-n08-repair-uses-the-proposed-document) | safety | `always-or-unreached` | cli | active | yes | #900 (#854), #904 (#856); rollback-first failure report (needs human input) |
| FA-N09 | [`fa-n09-only-accepted-results-publish-derived-state`](#fa-n09-only-accepted-results-publish-derived-state) | safety | `always-or-unreached` | daemon | active | yes | #906; reference model unowned |
| FA-N10 | [`fa-n10-unknown-served-history-defers-hints`](#fa-n10-unknown-served-history-defers-hints) | safety | `always-or-unreached` | daemon | active | yes | #906, #859 PR A |
| FA-N11 | [`fa-n11-baseline-validity-requires-a-matching-join`](#fa-n11-baseline-validity-requires-a-matching-join) | safety | `always-or-unreached` | daemon | active | yes | #906; transform-driven diagnostics-only commit unowned |
| FA-N12 | [`fa-n12-identity-observations-survive-window-loss`](#fa-n12-identity-observations-survive-window-loss) | safety | `always-or-unreached` | daemon, store | active | yes | #905 |
| FA-N13 | [`fa-n13-selected-identities-have-a-byte-budget`](#fa-n13-selected-identities-have-a-byte-budget) | safety | `always-or-unreached` | summarizer | active | yes | #859 PR C, #859 PR A |
| FA-N14 | [`fa-n14-module-meta-is-message-independent`](#fa-n14-module-meta-is-message-independent) | safety | `always` | daemon, store | active | yes | #859 PR C, #859 PR B, #859 PR A, #905 (#857), #906 (#858), #903 (#855); covered lists stored in `meta` before #859 PR B (needs human input) |
| KD-E01 | [`kd-e01-pi-repeat-byte-identity`](#kd-e01-pi-repeat-byte-identity) | safety | `always` | daemon | active | yes | #1068 (#1061) |
| KD-E02 | [`kd-e02-native-memory-epoch-hard`](#kd-e02-native-memory-epoch-hard) | safety | `always` | daemon, store | invalidated | yes | #1068 (#1061); #1071 (#1064) end to end; KD-E05 succeeds it |
| KD-E03 | [`kd-e03-native-cold-import-prefix-omission`](#kd-e03-native-cold-import-prefix-omission) | safety | `always` | plugin, pi | invalidated | yes | #1069 (#1062), #1070 (#1063) |
| KD-E04 | [`kd-e04-pi-tool-present-reflects-registration`](#kd-e04-pi-tool-present-reflects-registration) | safety | `always` | pi | active | yes | #1069 (#1062) |
| KD-E05 | [`kd-e05-native-memory-epoch-hold`](#kd-e05-native-memory-epoch-hold) | safety | `always` | daemon, store | active | yes | the change that adds it, #1993 (the folding path); succeeds KD-E02 |
| KD-P01 | [`kd-p01-every-mode-submission`](#kd-p01-every-mode-submission) | safety | `always` | pi | active | yes | #1069 (#1062) |
| KD-P02 | [`kd-p02-daemon-only-authority`](#kd-p02-daemon-only-authority) | safety | `always` | plugin, pi | active | yes | #1069 (#1062), #1070 (#1063) |
| KD-P03 | [`kd-p03-truthful-capabilities`](#kd-p03-truthful-capabilities) | safety | `always` | pi | active | yes | #1069 (#1062) |
| KD-P04 | [`kd-p04-off-mode-compaction-isolation`](#kd-p04-off-mode-compaction-isolation) | safety | `always` | pi | active | yes | #1069 (#1062) |
| KD-P05 | [`kd-p05-on-mode-machinery-preservation`](#kd-p05-on-mode-machinery-preservation) | safety | `always-or-unreached` | pi | active | yes | #1069 (#1062) |
| KD-P06 | [`kd-p06-whole-array-native-submission`](#kd-p06-whole-array-native-submission) | safety | `always` | plugin, pi | active | yes | #1069 (#1062), #1070 (#1063) |
| KD-P07 | [`kd-p07-decline-preserves-host-input`](#kd-p07-decline-preserves-host-input) | safety | `always` | plugin, pi | active | yes | #1069 (#1062), #1070 (#1063); OQ-2 option (a) for OpenCode |
| KD-P08 | [`kd-p08-folding-narrowing-preserved`](#kd-p08-folding-narrowing-preserved) | safety | `always-or-unreached` | plugin, pi | active | yes | #1069 (#1062), #1070 (#1063) |
| KD-P09 | [`kd-p09-unresolved-configuration-requests-delivery`](#kd-p09-unresolved-configuration-requests-delivery) | safety | `always` | pi | active | yes | #1069 (#1062) |
| KD-P10 | [`kd-p10-request-local-knowledge`](#kd-p10-request-local-knowledge) | safety | `always` | pi | active | yes | #1069 (#1062), #1071 (#1064) |
| KD-P11 | [`kd-p11-model-free-delivery`](#kd-p11-model-free-delivery) | safety | `always` | plugin, pi, daemon | active | yes | #1071 (#1064), #1068 (#1061) |
| KD-P12 | [`kd-p12-bounded-delivery-published-once`](#kd-p12-bounded-delivery-published-once) | safety | `always-or-unreached` | plugin, pi, daemon | active | yes | #1071 (#1064), #1068 (#1061) |
| KD-P13 | [`kd-p13-added-memory-told-once-beside-a-held-block`](#kd-p13-added-memory-told-once-beside-a-held-block) | safety | `always-or-unreached` | daemon, store | active | yes | the change that adds it (#1993) |

Owner lists the PR whose recorded run supplies the status, then, after a
semicolon, the evidence still unowned, a later PR whose run supplies a
witness the earlier owner lacked, or the decision that needs human input.
PRs that jointly supply a status are comma-separated.
Semantics: 31 `always`, 13 `always-or-unreached`, 1 `sometimes`, 1
`unreachable`, 0 `reachable` (the KD records add 14 `always` and 4
`always-or-unreached`).

Exercise distribution: 35 `yes`, 11 `partial` (FA-E03, FA-E04, FA-E05,
FA-E06, FA-E09, FA-E10, FA-E13, FA-N04, FA-N05, FA-N06, FA-N07), 0 `not
yet`. The FA-E04 and FA-E13 index rows read `yes` before #1065 while their
records read `partial`; the rows now follow the records, and FA-N05 stays
`partial` for its uncounted wrapup ordering clause.
Status: 35 `active`, 11 `invalidated` (FA-E01, FA-E02, FA-E04, FA-E05,
FA-E10, FA-E11, FA-E12, FA-E13, FA-E14, KD-E02, KD-E03).

## Records

### fa-e01-additive-retains-ingress-identities

Type: safety
Reachability: default-production - the additive path runs whenever the
stored authority is native (`crates/daemon/src/transform.rs:3341-3342` at
`07ea883b5`), and an empty chain, the default, selects native; the replaced
identity clause is unreachable at HEAD because the additive path writes no
identity.
Status: invalidated
Invalidated: #855 (PR #903, `8b1e04944`) moves identity insertion,
provisional-tail removal, and tail and basis re-adoption onto the folding
path, so the additive path retains no identity; FA-N06 replaces the
identity-retention clause. #857 (PR #905, `871ebfb08`) then removes the
identity map from the record entirely. The output clause survives: an
additive pass serves m0, m1, then the ingress messages unchanged.
Exercised: yes - the replacement is witnessed: #903's
`native_authority_skips_every_fold_step_even_with_a_live_chain` asserts an
empty identity table after native passes (also green in #859 PR A's run at
`fd0b52aa5`). The surviving output clause is witnessed by #1068 (#1061, head
`f04c54e4d`): `a_native_pi_pass_serves_m0_m1_then_every_row_and_starts_no_summarizer`
serves a Pi window holding every closed role, a leading
`eidnara:compactionSummary:` row, and a paired tool call under a native
binding, and asserts two `eidnara:synthetic:` user rows, then exactly the
submitted rows in order, a null `boundary`, and the recipe `insert(2)` then
`keep(source: input, start: 0, count: n)`; the keep is the daemon's
statement that the client serves the submitted values themselves, so
retained `Arc` identity follows from the recipe and is checked at the codec
seam (`crates/daemon/src/codec/pi.rs:2422`
`untouched_golden_rows_replay_by_pointer_and_edits_re_encode`).
Guarantee: Accepted compaction-off passes prepend m0/m1, preserve ingress
messages, and retain non-provisional identities.
Check: `always` - replaced clause (not checked at HEAD): identity keys become
`(previous - provisional) ∪ eligible-new`. Surviving clause: on every
accepted additive pass the output's first two messages are the m0 and m1
synthetic units and the rest equals the ingress messages in order.
Fault/timing angle: Repeated appends or a replaced native slice.
Required faults and enabling state: Native authority; several passes with
distinct mids; a native slice replacing the history.
Confidence: high -
[evidence](evidence/fa-e01-additive-retains-ingress-identities.md). At
`07ea883b5` the output construction is `transform.rs:3187-3199`, the
scalar-only ingress update on the additive path is `:3038` (calling
`apply_ingress_scalars`, `:5740`), and the folding-only
`apply_ingress_identities` (`:5759`) is called from the folding path
(`:4303`); at `0ff62b29a` they were `:3054-3065`, `:2904`, `:5583-5598`, and
`:5602` (corrected from `:3064-3074`, `:5593-5608`, and `:5612`, which ran
past each construct). Correction: the spec's existing check
`compaction_mode_projection_cache_reclassifies_synthetic_prefix` (D`lib.rs:42489`
at `265df096`) was deleted on `main` by `252d9e179` and does not exist at
HEAD.
Existing check: `crates/daemon/src/fold_authority_handler_tests.rs:54`
`native_authority_skips_every_fold_step_even_with_a_live_chain` (empty
identity table via `assert_native_state`, `:19-29`); `:671`
`native_metadata_does_not_grow_with_the_message_count` (lines at
`07ea883b5`). Output clause: `crates/daemon/src/pi_native_serving_tests.rs:652`
`a_native_pi_pass_serves_m0_m1_then_every_row_and_starts_no_summarizer` and
`:710` `the_same_pi_windows_differ_by_binding_alone` (#1068).
Impact: High at `265df096`: compaction-off accumulated durable metadata. At
HEAD the surviving clause matters for native serving: a changed ingress
message would be served under the host's own compaction.
Open questions:
- Does a test assert the additive output is m0, m1, then ingress? Resolved:
  #1068's `a_native_pi_pass_serves_m0_m1_then_every_row_and_starts_no_summarizer`
  asserts it under a native binding (#1060 KTD6 holds).

### fa-e02-raw-mode-controls-host-surfaces

Type: safety
Reachability: default-production - at HEAD compaction-off mode is the
default, because an empty chain makes `isCompactionEnabled` false
(`packages/opencode-plugin/src/config/agent-disable.ts:21-29`).
Status: invalidated
Invalidated: PR #898 (#852) replaces the "raw boolean only" clause with the
chain clause of FA-N01 (`bd592e4a0`), and its merged history withdraws
folding on an unresolved admission (`f5b10fefe`,
`packages/opencode-plugin/src/config/fold-authority.ts:197-206`). The clauses
"off omits `eidnara_reduce`" and "fold commands refuse while their
definitions stay registered" survive unchanged, the first until #2431, since when
the user tier's `compaction.edits` set to `true` keeps the tool
(`packages/opencode-plugin/src/config/agent-disable.ts#isReduceOffered`). #900 and #904 consume the
predicate through `foldAuthorityOf` and do not change it.
Exercised: yes - the `bun run check:repo` gates of #898 through #904 ran the
updated predicate test, the tool-registry tests (including an empty chain
registering the compaction-off tool set), and the command refusal tests; the
plugin source at HEAD is `d7b330113`'s, which differs from #904's head only
in comments and generated TUI source, and #859 PR A's `check:repo` ran on it;
this held before #1069 and #1070 changed plugin source. Pi's off-mode host
surfaces (no eviction, no tag strip, `session_before_compact` answering
`undefined`, `eidnara_reduce` absent) are KD-P04's guarantee and are
witnessed there by #1069 (#1062, head `6d527babf`); this record's surviving
clauses for Pi are the tool omission and the command refusals.
Guarantee: At `265df096`, TypeScript compaction mode depended only on the raw
`compaction.enabled` boolean, not model availability; off omitted
`eidnara_reduce` and refused fold commands while keeping their definitions
registered.
Check: `always` - the predicate equals `compaction?.enabled !== false` and a
non-empty normalized chain; when it is false the registry omits exactly
`eidnara_reduce` (since #2431 only where
`packages/opencode-plugin/src/config/agent-disable.ts#isReduceOffered` is false
too), the commands stay registered with the "Unavailable"
description, and flush, recomp, and wrapup refuse without a daemon call; on
Pi the registration set omits `eidnara_reduce` under the same condition and the
fold commands refuse without a daemon call. `always` because the boot latch is resolved once per
startup on every configuration. Pi's off-mode eviction, tag-strip, and
compaction-answer clauses are KD-P04's check.
Fault/timing angle: An empty chain with an absent or true compaction
setting; a boot latch that disagrees with the session's project.
Required faults and enabling state: An empty configuration, explicit
`false`, a model with each compaction setting, a blank model; for Pi, a
compaction-off process issuing a fold command.
Confidence: high -
[evidence](evidence/fa-e02-raw-mode-controls-host-surfaces.md). Read at HEAD
and at `265df096`. Corrections: `agent-disable.ts:19-23` is now `:21-29`,
`tool-registry.ts:34-48` is `:38-48`, line 223 of `hook.ts` is now `hook.ts:241`, and
`compaction-accessor-guard.test.ts:66` is `:67`. Pi decides its mode in two
places, verified at `07ea883b5`: the boot latch `compactionOff`
(`packages/pi-plugin/src/index.ts:391-393`; at `0ff62b29a` `:358-365`) gates
`eidnara_reduce` registration and `tool_present` (`:606`), and the
`session_before_compact` answer also reads the session's project
configuration (`:955-958`); the per-event consequences of the latch are
KD-P04's record (#1060 OQ-1, owner approval 2026-10-21).
Existing check: `packages/opencode-plugin/src/config/compaction-accessor-guard.test.ts:67`
"isCompactionEnabled requires a summarizer chain and a compaction setting
that is not false"; `packages/opencode-plugin/src/plugin/tool-registry.test.ts:127`
and `:154` "an empty summarizer chain registers the compaction-off tool set";
`packages/opencode-plugin/src/hooks/context/command-handler.test.ts:162`
"refuses /${command} without a daemon call when compaction is off"; Pi
tool omission and command refusals `packages/pi-plugin/src/tools/index.test.ts:19`,
`packages/pi-plugin/src/commands/eidnara-commands.test.ts:109`, `:369`, and
`packages/pi-plugin/src/commands/eidnara-wrapup.test.ts:131` (#1069), with
`pi-delivery.test.ts:290` for the `eidnara_reduce` omission in a running
session; the Pi eviction, tag-strip, and compaction-answer witnesses
(`pi-delivery.test.ts:280`, `:290`, `:324`) are KD-P04's.
Impact: High. Before #898, "enabled" did not establish folding capability.
Open questions:
- OQ-4 (#1060, catalog owner): the refusal reply and the command
  descriptions say `compaction.enabled: false` even when the cause is an
  empty chain (`hooks/context/command-handler.ts:616-624`,
  `features/builtin-commands/commands.ts:19-20`), and the test pins that text.
  Should the text name both causes? Resolved: since #1853 the refusal in
  both harnesses and OpenCode's three command descriptions name the cause that
  holds: the missing summarizer, `history_summarizer.disable`, the key, or a
  refused configuration
  (`packages/opencode-plugin/src/config/fold-authority.ts#compactionOffText`,
  `packages/opencode-plugin/src/hooks/context/command-handler.ts#createEidnaraCommandHandler`,
  `packages/opencode-plugin/src/features/builtin-commands/commands.ts#getEidnaraBuiltinCommands`,
  `packages/pi-plugin/src/commands/daemon-session-routes.ts#compactionOffCommandText`).
- The TUI comment at `packages/opencode-plugin/src/tui/index.tsx:1099` (at
  `286ffaf81`) said `isCompactionEnabled` defaults to `true` after a
  config-load failure, while `isCompactionEnabled({})` is `false`. Resolved:
  `d7b330113` removed the comment.

### fa-e03-whole-meta-refuses-oversize

Type: safety
Reachability: default-production - every transform commit serializes
`ModuleMeta` and scans it through `json_content`
(`crates/memory-store/src/lib.rs:11069-11076`, `:3050-3060`), whose
single-pass preparation applies `ensure_durable_text_bound` first (`:4303`,
`:4599-4605`, 512 KiB at `:429`).
Status: active
Exercised: partial - #905's `a_refused_commit_writes_no_identity_row`
commits an oversized `meta` over an existing row and asserts `InputLimit`,
unchanged identity rows, and an unchanged row version (green in #905's run
and in #859 PR C's run at `0ff62b29a`). #859 PR A's matrix asserts every
cell stays under the guard. No witness refuses a first transform commit and
checks the row stays absent. Since #859 PR B the commit also writes
covered-system rows, scanned in meta-shaped documents that each pass the same
guard inside the transaction; no test refuses an oversized covered-system
document or checks the covered rows after a durable-text refusal.
Guarantee: Transform metadata is one bounded durable text field; an
oversized first commit is refused and leaves the row absent.
Check: `always` - the guard accepts a byte length at most 524,288 and rejects
larger with `InputLimit`. The `meta` guard runs while the commit is prepared,
before the transaction executes; covered-system document validation runs
inside the transaction, after the `cache_state` write, and its refusal rolls
the transaction back. Either way a refused first commit leaves no
`cache_state` row, and a refused later commit leaves the row version,
identity rows, and covered-system rows unchanged. Every commit passes
through the guard.
Fault/timing angle: Ordinary history growth crossed the limit at
`265df096`; at HEAD, FA-N14 keeps ordinary growth below it, so the guard is
the recoverable backstop.
Required faults and enabling state: A fresh store; exact-boundary inputs; a
field or restored legacy value past the bound; a covered-system document
past the bound.
Confidence: high -
[evidence](evidence/fa-e03-whole-meta-refuses-oversize.md). The guard chain
and the refusal test were read at `0ff62b29a`. The `meta` guard runs in
preparation (`crates/memory-store/src/lib.rs:11069-11076`) before
`write.execute` opens the transaction (`:11102`); the covered-system row scan
(`prepare_document`, `:4854-4878`; `apply_covered_system_message_delta`,
`:5047-5149`) runs inside that transaction after the `cache_state` write
(`:11207-11214`), so its refusal rolls the transaction back and the durable
rows stay as they were. Cross-reference:
[WP-E10](../window-protocol/catalog.md#wp-e10-durable-meta-bound-refuses-the-cliff)
catalogs the same guard for the window protocol and records that the refusal
half had no witness; #905's store test now supplies one for a later commit.
Corrections to the spec's citations (at `265df096`): the constant moved from
S`:427` to `:429` and the guard from `:3998-4004` to `:4599-4605`; the
existing check D`transform_meta_bound.rs:20-99` was deleted by #833
(`7a8fb84b`); the growing fields S`:1668`, `:1876`, `:2014` left the record
(identity map by #905, fingerprints and baseline parts by #906).
Existing check: `crates/memory-store/src/lib.rs:33881`
`a_refused_commit_writes_no_identity_row`; `:32203`
`a_prepared_content_field_that_grows_past_the_durable_bound_on_redaction_is_refused`
(exact boundary on prepared content); `:32030`
`state_sync_metadata_scan_failure_rolls_back_earlier_writes` (oversized
stored meta refused inside a state sync); `:34403`
`covered_system_rows_past_one_scan_document_split_and_retire_every_receipt`
(covered rows split across scan documents, #859 PR C);
`crates/daemon/src/transform_meta_bound.rs:1273` (guard not reached, `:1265-1268`).
Impact: High. Without the guard an oversized record would be written; with
it, a record that keeps growing repeats a refused commit and the plugin
serves raw history.
Open questions:
- Does a witness refuse a first transform commit and leave the row absent?
  No. Unresolved, needs a transform-level first-commit refusal test; shared
  with WP-E10's open question.
- Does a refused commit leave the covered-system rows unchanged? No test
  checks it. Unresolved, needs a refusal, by the `meta` guard and by an
  oversized covered-system document, that compares the rows before and
  after.

### fa-e04-selected-identities-follow-the-whole-range

Type: safety
Reachability: explicit-config-only - firing assembly needs an Eidnara
authority and a non-empty chain (`crates/daemon/src/config.rs:181-185` at `0ff62b29a`).
Status: invalidated
Invalidated: #859 PR A (`fold-authority/m2-exit`, `fd0b52aa5`) charges each
flushed block's serialized identities against a 256 KiB budget, so the
selected range now shrinks to fit; FA-N13 replaces the "no separate byte
budget" clause. The other clauses survive: the selection equals the
identities of every non-synthetic message in the chunk's range, and a
missing identity is a no-fire.
Exercised: partial - for the surviving clauses, #859 PR C's recorded run at
`0ff62b29a` (6,156 passed) ran
`a_generated_history_fires_the_longest_whole_block_prefix_within_the_identity_budget`,
64 generated histories of user, assistant, tool-exchange, system, and
blank-user noise turns in random order. Its expected selection takes every
message from the first non-system message through the last message of the
fitting prefix, so system and noise messages between text blocks are in it,
and `BudgetCase::assert_matches_oracle` asserts the firing's selection
equals it exactly, in order. The property generates 64 cases whose turns
include system and blank-user noise roles; whether a given case places such
a message inside the selected range is probabilistic, and no assertion
counts those cases. The same run ran the fixed
oracle tests and
`history_summarizer_boundary_construction_matches_owned_reference`, which
asserts `MissingBlockIdentity` for a range with an unidentified message.
The fixed oracle cases are synthetic stress states with directly
constructed 30,000-character fingerprints
(`crates/daemon/src/history_summarizer_chunk.rs:1749-1782`).
Guarantee: Firing assembly copies every non-synthetic message's identity
vector inside the selected range with no separate byte budget.
Check: `always-or-unreached` - surviving clauses: a successful assembly's
selection equals, in order, the identities of the non-synthetic messages
from the chunk start through its end; a message in range without a stored
vector returns `MissingBlockIdentity`. Replaced clause: no byte budget.
Fault/timing angle: Noise-heavy inputs, same-role runs, an oversized first
block.
Required faults and enabling state: Non-empty chain, eligible range, supplied
identity vectors; a range containing system and noise messages.
Confidence: high -
[evidence](evidence/fa-e04-selected-identities-follow-the-whole-range.md).
At `265df096` the selection was a filter over messages in
`[start_index, end_index]` (D`history_summarizer_chunk.rs:698-715`, read
there). At `0ff62b29a` it is built from each flushed block's message list
(`:119-150`, `:386-395`), which carries pending system and noise messages
into the next block (`:233-267`, `:284`, `:302`, `:337`); the missing check
returns at `:1026-1029`.
Existing check: `crates/daemon/src/history_summarizer_chunk.rs:2169`
`a_generated_history_fires_the_longest_whole_block_prefix_within_the_identity_budget`
(#859 PR C, mixed roles); `:1960`, `:1981`, `:1995` (exact selection through
the oracle, `:1910-1914`);
`crates/daemon/src/lib.rs:18652`
`history_summarizer_boundary_construction_matches_owned_reference` (missing
identity at `:18836-18841`); `crates/daemon/src/history_summarizer_chunk.rs:2814`
`budget_stop_and_tool_only_ranges_are_recorded` (range, not identities).
Impact: High at `265df096`: a rendered-token budget did not bound durable
identity bytes. At HEAD a selection that skipped a message in range would
leave it unfenced at publication.
Open questions:
- Does a test compare the builder-derived selection with the range filter on
  a range holding system or noise messages? Resolved: yes, since #859 PR C,
  through the generated-history proptest; it does not count the mixed
  ranges it generates.

### fa-e05-empty-chain-refusal-is-late-and-change-gated

Type: safety
Reachability: explicit-config-only - the surviving late path needs a stored
Eidnara authority with an empty live chain (`cfg` from `effective_config`,
`crates/daemon/src/lib.rs:5418`), which requires removing the chain after
adoption; the default empty chain adopts native and stops at the gate.
Status: invalidated
Invalidated: PR #903 (#855) replaces it with the early `native_authority`
gate of FA-N05 (`crates/daemon/src/lib.rs:9453-9464`). The trigger-then-
`no_models` order, the change-gated `record_no_fire`, and the ignored commit
error survive only as defense for a stored Eidnara authority whose live chain
is empty (a stall that `session.status` reports since #904).
Exercised: partial - `no_fire_reason_is_durable_change_gated_and_cleared_by_fire`
(binding with a chain, live configuration without one: records `no_models`
once, a repeat leaves `row_version` unchanged) and
`session_status_names_a_stalled_eidnara_summarizer_in_the_authority_prefix`
ran in the PR #903 gate and #859 PR A's run at `fd0b52aa5`. No test forces the
ignored commit error or the trigger-false arm with an empty live chain.
Guarantee: At `265df096`, Idle preparation evaluated the trigger before
rejecting an empty chain; identical repeated no-fire reasons did not rewrite
metadata; the commit error was ignored.
Check: `always` - under an applied Eidnara authority with an empty live
chain: a non-firing trigger returns `trigger_false` or `busy`
(`crates/daemon/src/lib.rs:5565-5588`); a firing trigger returns `no_models`
(`:5590-5596`); an unchanged stored reason causes zero commits and a failed
commit leaves the pass result unchanged (`:5895-5912`). `always` because
every such pass runs the path.
Fault/timing angle: Chain removal after adoption, repeated turns, a lost
commit race on the no-fire write.
Required faults and enabling state: A stored Eidnara authority; an empty live
chain; both trigger outcomes; a repeated reason; a forced commit failure.
Confidence: high -
[evidence](evidence/fa-e05-empty-chain-refusal-is-late-and-change-gated.md).
Read at HEAD. Corrections: callers `lib.rs:9014`, `:9150` are now `:9011`,
`:9077`; the entry `:9451-9468` is `:9510-9521`;
`history_summarizer_chunk.rs:619-623` is `:908-912`;
lines 1655-1657 of `history_summarizer.rs` are
`history_summarizer.rs:1986-1988`; the checks at
`lib.rs:42058` and `:39354` are at `:41167` and `:37569`.
Existing check: `crates/daemon/src/lib.rs:42380`
`no_fire_reason_is_durable_change_gated_and_cleared_by_fire`; `:38743`
`session_wrapup_no_models_is_terminal_and_retains_command`;
`crates/daemon/src/fold_authority_handler_tests.rs:1062`
`session_status_names_a_stalled_eidnara_summarizer_in_the_authority_prefix`.
Replacement: FA-N05.
Impact: High at `265df096`: an empty-chain session paid for preparation on
every firing turn. At HEAD, medium: a stalled Eidnara session never folds and
only the stall status says so.
Open questions:
- Does a failed `record_no_fire` commit leave the pass unaffected?
  Unresolved, needs a forced commit failure.

### fa-e06-route-snapshots-and-background-work-have-different-lifetimes

Type: reachability
Reachability: explicit-config-only - unequal captured configurations on one
session need a configuration edit between two binds
(`SessionBinding.config`, `crates/daemon/src/lib.rs:228-242`).
Status: active
Exercised: partial - PR #903 (#855) gate and #859 PR A's run at `fd0b52aa5`:
`a_sibling_binding_keeps_the_change_pending_until_a_quiescent_bind` and
`a_sibling_bound_during_the_change_keeps_it_pending` hold two routes with
unequal captured configurations on one session;
`no_fire_reason_is_durable_change_gated_and_cleared_by_fire` shows
preparation reading a live chain that differs from the captured one. No test
holds a firing across route teardown, and no test combines the three.
Guarantee: One session can hold sibling route bindings with unequal captured
configurations while summarizer preparation reads the live configuration and
an admitted firing outlives route teardown.
Check: `sometimes` - within one campaign, observe two participating
bindings on one session with unequal captured configurations, a preparation
read (`effective_config`, `crates/daemon/src/lib.rs:5418`) that sees an edited
live chain, and a firing task spawned by `spawn_history_summarizer_firing`
(`:6194`) still running after `unbind_route` (`:4487`) removed its route.
`sometimes` because this is enabling state to reach, not an invariant.
Fault/timing angle: A configuration edit between binds; a route close while
a firing awaits its producer.
Required faults and enabling state: A changed mtime, two route handles, a
non-empty chain, a held producer.
Confidence: high -
[evidence](evidence/fa-e06-route-snapshots-and-background-work-have-different-lifetimes.md).
Read at HEAD. The durable authority (FA-N02, FA-N03) decides which path runs;
it does not unify captured configurations, and one firing still reads the
live chain beside the captured `memory_enabled` (`lib.rs:5640`).
Corrections: `lib.rs:211-251` is now `:227-263`; `:5722` is `:5428`;
`:5924-5925` is `:5640`; `config.rs:2158` is `:2350`.
Existing check: `crates/daemon/src/fold_authority_handler_tests.rs:245`,
`:778`; `crates/daemon/src/lib.rs:42380`;
`mtime_cache_reuses_unchanged_reads_and_invalidates_on_mtime_change` in `crates/daemon/src/config.rs`
([line 2350 at `0ff62b29a`](https://github.com/ahrav/eidnara/blob/0ff62b29a/crates/daemon/src/config.rs#L2350)),
a test that exists only at that tree; the current tree has
`tier_cache_reloads_a_rewrite_that_keeps_its_mtime`
(`crates/daemon/src/config.rs:3922`) in its place, which asserts that a
rewrite restoring the mtime is read.
Impact: High. Route mode alone is not a session-wide authority fact, which
is why FA-N02 stores one.
Open questions:
- Does a firing held at its producer complete after its only route unbinds?
  Unresolved, needs a teardown witness with a blocked producer.

### fa-e07-empty-baseline-and-absent-baseline-have-permissive-helper-semantics

Type: safety
Reachability: explicit-config-only - corrected from `default-production`.
At `265df096` the folding path ran whenever `compaction_enabled` held
(default true). Since `8b1e04944` (#903) it runs only when the stored
authority folds (`crates/daemon/src/transform.rs:3217-3218`), which needs a
non-empty user-tier chain (`crates/daemon/src/config.rs:181-185` at `0ff62b29a`)
or, since #2431, `compaction.edits` (`crates/daemon/src/config.rs#serves_edits`).
Status: active
Exercised: yes - #906's recorded workspace gate runs
`durable_scalars_join_retained_parts_by_generation`, which evaluates
present-but-empty parts at the matching generation (clause 1) and refreshes
with no previous baseline on a non-bust pass (clause 2, generation 1,
evaluable, parts present), with matching non-empty parts as the control.
Guarantee: An empty measured prefix matches every current sequence whose
excluded prefix has the recorded length and digest, and a refresh with no
previous baseline creates an evaluable baseline.
Check: `always` - `same_measured_prefix` over parts with an empty list
returns `Some(0)` for every current sequence whose excluded prefix has the
recorded length and digest (with `excluded_prefix_len` 0 and the digest of
the empty slice, every current sequence);
`refresh_tail_hygiene_baseline(measured, _, None, _, _)` yields generation 1,
evaluable, not invalidated, with parts at generation 1. Absent parts under a
durable baseline never reach `same_measured_prefix`. `always` because both
are pure helper contracts that hold on every call.
Fault/timing angle: Baseline absence or genuinely empty retained parts.
Required faults and enabling state: Empty parts at the matching generation;
no previous baseline; a non-empty measurement control; a missing-parts
control.
Confidence: high -
[evidence](evidence/fa-e07-empty-baseline-and-absent-baseline-have-permissive-helper-semantics.md).
Read `same_measured_prefix` (`crates/daemon/src/tail_hygiene.rs:1036-1069`)
and `refresh_tail_hygiene_baseline` (`:1080-1165`) at `0ff62b29a`. Correction
to the spec (at `265df096`, `tail_hygiene.rs:983-1043`): the helper takes
`BaselineParts` and compares an excluded-prefix digest that `e15a09a6` added
after `265df096`, so "matches every current sequence" now holds for every
sequence whose excluded prefix matches. The spec's
`transform.rs:4881-4893` is `crates/daemon/src/transform.rs:4963-4986`; a
non-bust pass with no durable baseline still leaves it absent rather than
calling refresh with `None`.
Existing check: `crates/daemon/src/tail_hygiene.rs:2278`
`durable_scalars_join_retained_parts_by_generation` (#906); `:2148`
`defer_delta_and_boundary_advance_are_additive` and `:2210`
`non_append_mutation_invalidates_until_a_bust` (non-empty baselines; spec
`:2035`, `:2079` at `265df096`).
Impact: High. Missing retained parts cannot masquerade as an empty baseline;
FA-N11 now carries that obligation at the join.
Open questions: None.

### fa-e08-empty-served-history-means-unserved-and-cold

Type: safety
Reachability: explicit-config-only - corrected from `default-production`
for the same reason as FA-E07: hint admission and divergence run only past
the native gate (`crates/daemon/src/transform.rs:3217-3218`). The label
rests on that gate, not on a constructed state: whether a production folding
pass can retain a known-empty served history is unresolved (see Open
questions).
Status: active
Exercised: yes - #906's recorded workspace gate runs
`a_new_hint_defers_only_when_its_target_may_have_been_served_outside_a_bust`
("known empty" row: an empty retained vector does not defer) and
`first_divergence_classifies_each_boundary_kind_and_ignores_appends` (an
empty old sequence reports nothing). This is verified exercise of the
helper state only: both tests supply the empty vector directly
(`crates/daemon/src/transform.rs:13357`,
`crates/daemon/src/divergence.rs:164-165`), and no Handler test promotes an
empty served history, so production reachability of the state is
unresolved.
Guarantee: An empty served-fingerprint vector suppresses divergence reporting
and does not establish prior service for hint deferral.
Check: `always` - `first_divergence(&[], new)` returns `None`;
`user_hint_deferred(text, Some(&[]), block_id, false)` returns false; a newly
decided hint is deferred iff its text is non-empty, the pass is not a bust,
and either the retained history is absent (FA-N10) or it names the target
block or, for block 0, the bare mid. `always` because both are pure helper
contracts.
Fault/timing angle: A first pass, or a retained history that is genuinely
empty. Absence is a separate state since #906 and no longer reaches this
contract.
Required faults and enabling state: Empty and matching fingerprints; a
block-zero bare-mid match; bust and non-bust controls; an absent-history
control.
Confidence: high -
[evidence](evidence/fa-e08-empty-served-history-means-unserved-and-cold.md).
Read `first_divergence` (`crates/daemon/src/divergence.rs:42-48`),
`user_hint_deferred` (`crates/daemon/src/transform.rs:7916-7934`), and the
admission call (`:4222-4227`) at `0ff62b29a`. Correction to the spec (at
`265df096`): `user_hint_target_was_served` (`transform.rs:8082-8089`) read
`meta.served_output_fingerprint`; #906 replaced it with `user_hint_deferred`
over the retained history, and the admission at `:4150-4156` is now
`:4222-4227`.
Existing check: `crates/daemon/src/divergence.rs:124`
`first_divergence_classifies_each_boundary_kind_and_ignores_appends` (empty
old row at `:164-165`); `crates/daemon/src/transform.rs:13339`
`a_new_hint_defers_only_when_its_target_may_have_been_served_outside_a_bust`
(#906).
Impact: Medium. A known-empty history that established prior service would
defer every first hint.
Open questions:
- Can a production folding pass promote an empty served vector, or is the
  known-empty state reachable only in tests? Unresolved, needs a pass whose
  served output has no blocks.

### fa-e09-missing-identities-have-consumer-specific-policies

Type: safety
Reachability: explicit-config-only - transform enforcement runs on the
folding path (`crates/daemon/src/transform.rs:3694`, past `:3217-3218`);
publication needs an admitted firing, which needs a configured chain.
Status: active
Exercised: partial - #905's recorded workspace gate runs
`publish_rejects_a_selected_message_whose_identity_row_is_gone` (missing
row), `a_completed_tail_that_turns_provisional_is_removed_and_re_adopted_exactly`
(a transform over a deleted row adopts the new vector with no error),
`a_window_that_drops_a_selected_message_fences_the_publication_out_and_keeps_its_rows`
(the window that drops a selected mid records the withdrawal, the
publication is fenced out, and the identity rows are unchanged), and
`publish_rejects_a_firing_whose_selected_message_left_the_window`;
the same run includes the existing
`selected_range_identity_drift_during_await_rejects_without_cooldown`
(changed row), `publish_history_summarizer_chunk_rejects_recut_epoch_mismatch_as_conflict`
(epoch), and `tail_identity_extension_during_await_still_publishes` (legal
unrelated tail). No test constructs a firing with an empty selected set.
Guarantee: Transform identity enforcement skips a missing entry; publication
rejects a missing or changed selected identity and a mismatched epoch.
Check: `always` - in `enforce_block_identity` a mid with no stored row
continues (`crates/daemon/src/transform.rs:5495-5497`) and produces no
re-adoption and lets go of no frozen unit by comparison (a reduced block that is
gone from a live message is let go of without one); publication refuses an empty selected
set (`crates/memory-store/src/lib.rs:14173-14178`), then a firing whose
`withdrawn_selected_mid` is set (`:14179-14183`), then any selected mid whose
stored vector is absent or differs (`:14184-14207`), then a revert-epoch
mismatch as `CasConflict` (`history_publication_fence_tx`, `:6680-6685`,
called at `:14209-14218`). `always` because each consumer
applies its policy on every evaluation.
Fault/timing angle: Identity removal or edit during a firing's producer
await, or a reset during a firing.
Required faults and enabling state: A configured firing; a selected mid
absent or changed; an empty selected set; a mismatched epoch; a legal
unrelated-tail control.
Confidence: high -
[evidence](evidence/fa-e09-missing-identities-have-consumer-specific-policies.md).
Read both consumers at `0ff62b29a`; the `lib.rs` line references were
refreshed after `44f3159`, the base merge, and the abandon-path cut moved
the publish transaction down by 40 lines. Corrections to the spec (at `265df096`):
S`:11825-11859` is now `crates/memory-store/src/lib.rs:14159-14218`, and the
fence reads `lookup_block_identity_rows` in the publish transaction instead
of the hydrated `meta.block_identity_by_mid` (#905); D`transform.rs:5364-5370`
is now `:5495-5497`; the `IdentityDrift` error and
`identity_drift_requires_reject` (spec `:5437-5444`) were deleted by
`6477c9f27` (window-protocol #833, D25), so a stored-versus-new mismatch now
re-adopts. For a tail message that a frozen unit targets it refused with
`FrozenTargetDrift` until owner-queue row 434, which lets go of the units.
Existing check: `crates/memory-store/src/lib.rs:26001`
`publish_rejects_a_selected_message_whose_identity_row_is_gone` (#905);
`crates/daemon/src/history_summarizer.rs:4125`
`selected_range_identity_drift_during_await_rejects_without_cooldown` (spec
`:3037`); `:4131` `tail_identity_extension_during_await_still_publishes`;
`crates/memory-store/src/lib.rs:30156`
`publish_history_summarizer_chunk_rejects_recut_epoch_mismatch_as_conflict`;
`crates/daemon/src/transform.rs:14685`
`a_completed_tail_that_turns_provisional_is_removed_and_re_adopted_exactly`
(#905); `:20472`
`a_window_that_drops_a_selected_message_fences_the_publication_out_and_keeps_its_rows`
(#905); `crates/memory-store/src/lib.rs:26056`
`publish_rejects_a_firing_whose_selected_message_left_the_window` (#905).
Impact: High. Removing identity rows weakens transform validation while
blocking publication; a fence that accepts a missing row publishes stale
content.
Open questions:
- The empty-selected-set refusal has no witness; a firing with an empty
  `selected_range_identities` is needed. Unresolved, needs that test.

### fa-e10-rust-model-resolution-is-user-jsonc-only

Type: safety
Reachability: default-production - every daemon bind resolves configuration
through `effective_for_project` (called at line 4744 of `crates/daemon/src/lib.rs`
at `0ff62b29a`, and in `crates/daemon/src/lib.rs#config_loader` in the current tree).
Status: invalidated
Invalidated: PR #898 (#852) replaces the `.jsonc`-only discovery
(`discover_tier`, `crates/daemon/src/config.rs:401-408` at `0ff62b29a`, now `.jsonc` then
`.json`) and the array-only fallbacks (`chain_models`, `:1064-1082`, now a
string or an array) under FA-N01. Surviving clauses: no variable
substitution (`:470`), the 1 MiB bound and final-component symlink rejection
(`:412`, `read_bounded_bytes` `:427-459`), user-tier-only chain keys
(`tier_class`, `:762-778`; `:829-837`), module-model precedence
(`:868-883`), and the empty-chain default with compaction on (`:142-144`).
Exercised: partial - `tier_policy_ignores_project_models_and_rejects_project_lowering`
(`config.rs:1509`),
`module_model_keys_replace_the_plugin_chain_only_when_the_module_model_is_set`
(`:2237`), `compaction_enabled_defaults_true_and_is_user_tier_only`
(`:1616`), and `an_oversized_tier_file_is_ignored_with_a_warning` (`:1420`)
cover the surviving clauses and ran green in #859 PR A's run at `fd0b52aa5`; the
replaced clauses are pinned by `jsonc_only_discovery_fails_the_fixture`
(`:2588`) and the fixture rows (PR #898). In the current tree a final-component
symlink is followed in the place of the user's file and rejected in the place of a
project's (`FinalLink`), as
`a_user_file_behind_a_link_is_read_and_memoized_by_the_file_it_names` and
`a_tier_whose_entry_is_a_final_symlink_is_never_memoized` witness.
Guarantee: Rust discovers `.jsonc` tiers only, parses without variable
substitution, bounds a tier to 1 MiB and rejects a final-component symlink,
and derives the chain only from user-tier keys with module-model precedence
and array-only fallbacks.
Check: `always` - per load. At HEAD the surviving clauses hold per load; the
replaced clauses are asserted by FA-N01.
Fault/timing angle: JSON-only files, literal variables, malformed tiers,
mtime edits.
Required faults and enabling state: Disk-backed tiers covering those forms;
a symlinked tier.
Confidence: high -
[evidence](evidence/fa-e10-rust-model-resolution-is-user-jsonc-only.md). The
read path, tier classes, and chain arms were read at `0ff62b29a`.
Corrections to the spec's `265df096` citations: defaults `config.rs:123-125`
are now `:142-144`; `:274-404` is `:310-492`; `:325-370` is `:412-459`;
`:675-691` is `:762-778`; `:772-824` is `:859-883`; the checks `:1317`,
`:1424`, `:2045`, `:2158` are now `:1509`, `:1616`, `:2237`, `:2350`.
Existing check, at `0ff62b29a`: `crates/daemon/src/config.rs:1509`
`tier_policy_ignores_project_models_and_rejects_project_lowering`; `:1616`
`compaction_enabled_defaults_true_and_is_user_tier_only`; `:2237`
`module_model_keys_replace_the_plugin_chain_only_when_the_module_model_is_set`;
`:2350` `mtime_cache_reuses_unchanged_reads_and_invalidates_on_mtime_change`;
`:1420` `an_oversized_tier_file_is_ignored_with_a_warning`; `:2390`
`unreadable_and_malformed_tiers_warn_while_missing_tiers_stay_silent`.
Impact: High. Rust resolution can disagree with plugin configuration.
Open questions:
- No test constructs a symlinked tier: unresolved, needs a symlink witness
  through `effective_for_env`.

### fa-e11-typescript-expands-user-config-and-rejects-module-keys

Type: safety
Reachability: default-production - every plugin boot loads both tiers
through `loadPluginConfigDetailed` (`packages/opencode-plugin/src/index.ts:92`).
Status: invalidated
Invalidated: PR #898 (#852) replaces two clauses under FA-N01: the module keys
are declared on the summarizer schema
(`packages/opencode-plugin/src/config/schema/eidnara.ts:132-152`), so they
are accepted, not rejected; and chain-key values are screened before
substitution (`screenUserTier`, `config/fold-authority.ts:159-181`, called at
lines 137-140 of `config/index.ts` at `d7b330113`;
`packages/opencode-plugin/src/config/index.ts:141-144` in the current tree),
so a chain reference is excluded, not expanded.
Surviving clauses: `.jsonc` before `.json` (`shared/jsonc-parser.ts:227-243`),
user-tier substitution before parsing for the rest of the document
(lines 141-147 of `config/index.ts` at `d7b330113`;
`packages/opencode-plugin/src/config/index.ts:145-151` in the current tree),
string-or-array fallbacks
(`config/schema/agent-overrides.ts:54-57`), and the project sanitizer's
strip list (`config/project-security.ts:23-39`, `:67`), now extended with the
two module keys and `context_limit_tokens`.
Exercised: yes - `config/config-paths.test.ts:66`, "keeps {env:} and {file:}
expansion enabled for user config" (`config/index.test.ts:689`), "leaves
{env:} and {file:} tokens literal in project config and warns" (`:715`), and
"keeps history_summarizer model selection user-owned when project config
tries to override it" (`:760`) cover the surviving clauses; the fixture rows
through `:1114` and `packages/pi-plugin/src/config/index.test.ts:765` pin the
replaced ones. All ran green in PR #904's `bun run check:repo` gate.
Guarantee: TypeScript discovers `.jsonc` before `.json`, expands user-tier
variables before parsing, accepts string-or-array fallbacks, rejects the
module keys as unknown, and its project sanitizer strips model, fallback,
disallowed-tool, hidden-agent escalation, disable, and cost-cap fields.
Check: `always` - per load. At HEAD the surviving clauses hold per load; the
replaced clauses are asserted by FA-N01.
Fault/timing angle: Configuration disagreement before startup.
Required faults and enabling state: The same variants as FA-E10; project
override controls.
Confidence: high -
[evidence](evidence/fa-e11-typescript-expands-user-config-and-rejects-module-keys.md).
The loader, screen, schema, and sanitizer were read at `0ff62b29a`.
Corrections to the spec's `265df096` citations: `config/index.ts:108-115` is
`:141-147` at `d7b330113` (`packages/opencode-plugin/src/config/index.ts:145-151`
in the current tree);
`config/project-security.ts:23-36` is `:23-39`; lines 512 to 564
are `:521-584`; the checks `config/index.test.ts:695` and `:740` are now
`:715` and `:760`.
Existing check: `packages/opencode-plugin/src/config/config-paths.test.ts:66`;
`packages/opencode-plugin/src/config/index.test.ts:689`, `:715`, `:760`,
`:1114`; `packages/pi-plugin/src/config/index.test.ts:765`.
Impact: High. A plugin-only reading of a key changes the chain the daemon
does not see.
Open questions:
- No sanitizer unit test names the module keys; the fixture row "a model
  only in the project tier" witnesses their effect. Resolved; recorded in
  the evidence file.

### fa-e12-cli-mode-resolution-does-not-use-the-plugin-loader

Type: safety
Reachability: default-production - every `eidnara setup` resolves modes
through `readEidnaraModes` (`resolveWriterModes`,
`packages/cli/src/commands/setup-opencode.ts:69-74` in the tree of #1329,
called at `:603`).
Status: invalidated
Invalidated: PR #898 (#852) replaces the raw lenient read and the
compaction-only forwarding under FA-N01: `readEidnaraModes` calls the plugin's
`loadUserTierConfigDetailed` (line 21 of `lib/eidnara-modes.ts` at
`d7b330113`; `packages/cli/src/lib/eidnara-modes.ts:23` in the current tree)
and `compactionEnabledFor` forwards the summarizer block (lines 54-64 at
`d7b330113`; `packages/cli/src/lib/eidnara-modes.ts:85-95` in the current
tree). PR #900
(#854) replaces "off-mode setup leaves native compaction untouched" under
FA-N08: native folds write `{ auto: true }` and leave `prune` as found
(`NATIVE_FOLDS_COMPACTION`, `setup-opencode.ts:302` in the tree of #1329).
Surviving clause: Eidnara-folds setup writes `auto` and `prune` false
(`EIDNARA_FOLDS_COMPACTION`, `setup-opencode.ts:301` in the tree of #1329).
Exercised: yes - "derives every mode from the shared config through the plugin
loader" (`packages/cli/src/lib/eidnara-modes.test.ts:24`), "forwards the
summarizer chain after substitution and reference exclusion" (`:53`), the
writer tests (`packages/cli/src/commands/setup-opencode.test.ts:670`, `:689`),
and the command tests (`setup-opencode-authority.test.ts:142`, `:293`,
`:349` in the tree of #1329) ran green in PR #904's `bun run check:repo` gate.
Guarantee: CLI mode resolution reads raw lenient JSONC and forwards only the
compaction block; off-mode setup leaves native compaction untouched; on-mode
setup writes `auto` and `prune` false.
Check: `always` - per resolution and write proposal. At HEAD the surviving
clause holds per Eidnara-folds write; the replaced clauses are asserted by
FA-N01 and FA-N08.
Fault/timing angle: Invalid configuration or stale native settings.
Required faults and enabling state: A missing or malformed file; explicit
`false`; native `auto` already false.
Confidence: high -
[evidence](evidence/fa-e12-cli-mode-resolution-does-not-use-the-plugin-loader.md).
The resolver, writer, and setup selection were read at `0ff62b29a`.
Corrections to the spec's `265df096` citations: `lib/eidnara-modes.ts` lines
15-48 are lines 17-64 at `d7b330113`
(`packages/cli/src/lib/eidnara-modes.ts:19-95` in the current tree and in the
tree of #1329); lines 99-101 and 150-168 of `commands/setup-opencode.ts` are
lines 112-114 and 163-175 at `0ff62b29a`
(`packages/cli/src/commands/setup-opencode.ts:122-124` and `:175-187` in the
tree of #1329); the check `lib/eidnara-modes.test.ts:21` is now
`:24`, renamed; `commands/setup-opencode.test.ts:632` and `:651` are now
`:670` and `:689`.
Existing check: `packages/cli/src/lib/eidnara-modes.test.ts:24`, `:53`,
`:68`, `:121`; `packages/cli/src/commands/setup-opencode.test.ts:670`
("leaves compaction untouched when compactionEnabled=false and turns it off
once mode is on", now driving the writer with an explicit patch), `:689`;
`packages/cli/src/commands/setup-opencode-authority.test.ts:142`, `:293`,
`:349` in the tree of #1329.
Impact: High. Off mode does not restore a disabled native authority.
Open questions: None.

### fa-e13-conflicts-disable-and-repair-toward-off

Type: safety
Reachability: default-production - every plugin boot with `enabled` runs
`detectConflicts` (`packages/opencode-plugin/src/index.ts:215`).
Status: invalidated
Invalidated: PR #899 (#853) replaces "any detected conflict disables server
participation and stops TUI initialization" with the disposition of FA-N07
(`index.ts:149-155`; `tui/index.tsx:1111-1117`) and "compaction repair writes
only `false`" with target-value repair (`fixConflicts`,
`shared/conflict-fixer.ts:110`, writes `:120-145`); PR #900 (#854) carries
the target values into doctor
(`packages/cli/src/commands/doctor-opencode.ts:590-593` in the tree of #1329),
under FA-N08. Surviving clauses: `OPENCODE_DISABLE_AUTOCOMPACT` forces `auto`
false in the file-based arm (`shared/conflict-detector.ts:361`), and a
supplied resolved configuration bypasses it (`:106`); the flag is now also
reported unresolved by source (`:197-204`).
Exercised: partial - the file-based arm (`shared/conflict-detector.test.ts:1043`,
rows `:1064`, `:1079`), the resolved-arm bypass (`:743`), the `warn` boot
(`src/index.entry.test.ts:203`), and target-value repair
(`shared/conflict-fixer.test.ts:659`, `:689`) ran green in PR #899's and PR
#904's `bun run check:repo` gates; the TUI startup branch has no runtime
witness.
Guarantee: Any detected conflict disables server participation and stops TUI
initialization; compaction repair writes only `false`; the environment flag
forces `auto` false in the file-based fallback, which a supplied resolved
configuration bypasses.
Check: `always` - per disposition. At HEAD the surviving clauses hold per
detection; the replaced clauses are asserted by FA-N07 and FA-N08.
Fault/timing angle: Mixed conflicts, inline override, environment-forced
settings.
Required faults and enabling state: Both modes; file and resolved arms;
conflicting plugins; an uneditable winning layer.
Confidence: high -
[evidence](evidence/fa-e13-conflicts-disable-and-repair-toward-off.md). The
detector, fixer, boot, and TUI branches were read at `0ff62b29a`.
Corrections to the spec's `265df096` citations: `conflict-detector.ts:79-143`
is now `:88-161`; `:94` is `:106`; `:295-297` is `:360-363`; `index.ts:111-113`
is `:144-155`; `tui/index.tsx:1056-1064` is `:1107-1122`;
`conflict-fixer.ts:87-100` is `:89-104`; `:128-159` is `:118-145`; the checks
`conflict-detector.test.ts:498-558` are now the `describe` at `:480` (rows
`:502`, `:558`); `conflict-fixer.test.ts:248` is `:290`; `:598-672` is `:705`
onward.
Existing check: `packages/opencode-plugin/src/shared/conflict-detector.test.ts:480`
("compaction-off mode matrix", rows `:502`, `:558`); `:743`; `:1043`;
`shared/conflict-fixer.test.ts:290`, `:659`, `:689`, `:705` ("compaction-off
mode parity", "does NOT flip compaction.auto to false when compaction-off"
at `:706`); `src/index.entry.test.ts:203`.
Impact: High. Without a warning-only disposition a user with no summarizer
loses the plugin over a host setting.
Open questions:
- TUI startup under `warn` has no runtime witness: unresolved, needs a TUI
  startup harness (shared with FA-N07).

### fa-e14-native-status-conflates-pruning-with-folding

Type: safety
Reachability: default-production - at HEAD compaction-off mode is the
default (empty chain, `packages/opencode-plugin/src/config/agent-disable.ts:21-29`),
so the field and label render under the default configuration. Correction:
the label `explicit-config-only` at `265df096` assumed an explicit `false`.
Status: invalidated
Invalidated: PR #899 (#853) replaces "native activity is `auto || prune`" with
`auto` alone and replaces "the TUI labels anything but explicit false as
native compaction" with three states (native, none, unknown), per FA-N07 and
D2c. The clause "an absent observation omits the field" survives in both
RPCs. PR #904 (#856) adds the fold-authority status beside it without
reintroducing either replaced clause.
Exercised: yes - the `bun run check:repo` gates of #899 through #904 ran the
RPC test (both RPCs agree; `auto = false, prune = true` gives `false`;
`auto = true` gives `true`; absence gives `undefined`; Eidnara folds gives
`undefined`) and the TUI label test; the plugin source at HEAD is
`d7b330113`'s, which differs from #904's head only in comments and generated
TUI source, and #859 PR A's `check:repo` ran on it.
Guarantee: At `265df096`, off-mode status reported native activity as
`auto || prune`; an absent observation omitted the field; the TUI labelled
anything but explicit false as native compaction.
Check: `always` - while Eidnara compaction is off, `native_compaction_active`
equals the host's resolved `compaction.auto`
(`packages/opencode-plugin/src/plugin/rpc-handlers.ts:789-792`) and is absent
when no observation exists (`:542-545`), identically in `sidebar-snapshot`
and `status-detail`; the TUI suffix is "compaction owner unknown" for
absence (`packages/opencode-plugin/src/tui/compaction-off.ts:9-12`). `always`
because every poll renders it.
Fault/timing angle: `auto` false with `prune` true; an unavailable host
observation.
Required faults and enabling state: Eidnara compaction off; each
observation value and absence; an Eidnara-folds control.
Confidence: high -
[evidence](evidence/fa-e14-native-status-conflates-pruning-with-folding.md).
Read at HEAD and at `265df096`. Corrections: `rpc-handlers.ts:764-769` is now
`:789-792`, `:528-531` is `:542-545`, the handlers at `:829-864` are at
`:865-908`, and `rpc-handlers.test.ts:470-522` is `:582-651`.
Existing check: `packages/opencode-plugin/src/plugin/rpc-handlers.test.ts:582`
"the snapshot carries the host's compaction ownership only while Eidnara
compaction is off"; `packages/opencode-plugin/src/tui/compaction-off.test.ts:75`
"names the owner from compaction.auto alone and marks an absent observation
unknown"; #904's `rpc-handlers.test.ts:179` and `:246` (pending and stalled
payloads). Replacement: FA-N07.
Impact: Medium. Displayed activity did not prove a fold authority existed.
Open questions:
- The doc comment on `CompactionOwnership`
  (`packages/opencode-plugin/src/plugin/rpc-handlers.ts:385-388`) said at
  `286ffaf81` that `nativeActive` covers `compaction.auto` or
  `compaction.prune`, while the code reads `auto` alone. Resolved: the
  comment was corrected at `d7b330113` and now says `nativeActive` reads
  `compaction.auto`; the behavior is correct.

### fa-n01-config-derived-authority

Type: safety
Reachability: default-production - the default configuration has an empty
chain and `compaction_enabled: true` (`crates/daemon/src/config.rs:142-144` at `0ff62b29a`),
so every daemon bind resolves the predicate through
`ConfigCache::effective_for_project` (called at line 4744 of
`crates/daemon/src/lib.rs` at `0ff62b29a`, and in
`crates/daemon/src/lib.rs#config_loader` in the current tree) and every plugin boot through `loadPluginConfigDetailed`
(`packages/opencode-plugin/src/index.ts:92`).
Status: active
Exercised: yes - one 49-row fixture
(`packages/opencode-plugin/src/config/__fixtures__/fold-authority-parity.json`)
runs through the daemon's production file path in
`every_fixture_row_matches_through_the_configuration_cache` in `crates/daemon/src/config.rs`
([line 2539 at `0ff62b29a`](https://github.com/ahrav/eidnara/blob/0ff62b29a/crates/daemon/src/config.rs#L2539)),
green in #859 PR A's run at `fd0b52aa5`
(6,124 passed); through the OpenCode loader in "every row matches through the
production loader" (`packages/opencode-plugin/src/config/index.test.ts:1114` at `d7b330113`)
and the Pi loader in "every row matches through the Pi loader"
(`packages/pi-plugin/src/config/index.test.ts:765` at `d7b330113`), both green in PR #904's
`bun run check:repo` gate. PR #898 (#852) owns all three and their negative
controls.
Guarantee: Both production loaders derive the same ordered chain, the same
admission outcome, and the same boolean from equivalent inputs.
Check: `always` - for every fixture row both loaders return the row's
`expected_chain`, `expected_admission`, and `expected_eidnara_folds`, where
the boolean is `admitted && compaction.enabled !== false &&
chain.nonempty`, with module precedence, ECMAScript trimming, deduplication,
substitution outside the chain keys, `.jsonc`-then-`.json` selection,
last-admitted recovery, and user-tier restrictions preserved. `always`
because every resolution feeds the authority decision. Falsifier: Rust
selects a model while TypeScript selects native folding, or a pre-parsed or
raw read passes the fixture.
Fault/timing angle: Loader recovery across a rejected reload; substitution
elsewhere in the document; excluded references inside chain keys.
Required faults and enabling state: Malformed tiers; mixed-type fallback
arrays; unknown keys inside the authority blocks; `{env:` or `{file:` inside
a chain key; a substituted or string `compaction.enabled`; `.json`-only
files; project-only models; a rejected reload after an admitted load.
Confidence: high - [evidence](evidence/fa-n01-config-derived-authority.md).
Both loaders, the fixture and its `contract` field, and the negative controls
(`config.rs:2573`, `:2588`; `index.test.ts:1179`) were read at `0ff62b29a`.
Contract-versus-code: D1a says a rejected admission is "never `false`"; since
`f5b10fefe`, which merged with #898 after its description, both loaders
return `false` for an unresolved configuration
(`config.rs:181-185`; `withdrawUnresolvedFoldAuthority`,
`packages/opencode-plugin/src/config/fold-authority.ts:197-206`) and carry
`Unresolved` beside it, and the fixture contract encodes that reading. The
consumers found read the admission first
(`crates/daemon/src/fold_authority.rs:105-113`;
`packages/cli/src/commands/setup-opencode.ts:667-677` in the tree of #1329;
`packages/cli/src/commands/doctor-opencode.ts:557-560` in the tree of #1329).
Existing check, at `0ff62b29a`, in `crates/daemon/src/config.rs`:
`every_fixture_row_matches_through_the_configuration_cache`
([line 2539](https://github.com/ahrav/eidnara/blob/0ff62b29a/crates/daemon/src/config.rs#L2539));
`excluded_chain_values_warn_with_their_key`
([line 2546](https://github.com/ahrav/eidnara/blob/0ff62b29a/crates/daemon/src/config.rs#L2546));
`the_pre_parsed_merge_seam_fails_the_fixture`
([line 2573](https://github.com/ahrav/eidnara/blob/0ff62b29a/crates/daemon/src/config.rs#L2573));
`jsonc_only_discovery_fails_the_fixture`
([line 2588](https://github.com/ahrav/eidnara/blob/0ff62b29a/crates/daemon/src/config.rs#L2588));
`a_rejected_reload_keeps_the_last_admitted_configuration`
([line 2599](https://github.com/ahrav/eidnara/blob/0ff62b29a/crates/daemon/src/config.rs#L2599));
`a_first_load_rejection_keeps_the_tier_outside_the_authority_blocks`
([line 2664](https://github.com/ahrav/eidnara/blob/0ff62b29a/crates/daemon/src/config.rs#L2664));
`an_unresolved_configuration_withdraws_fold_authority_from_the_retained_documents`
([line 2711](https://github.com/ahrav/eidnara/blob/0ff62b29a/crates/daemon/src/config.rs#L2711));
`retained_project_documents_are_bounded_and_the_user_document_survives_churn`
([line 2741](https://github.com/ahrav/eidnara/blob/0ff62b29a/crates/daemon/src/config.rs#L2741));
`packages/opencode-plugin/src/config/index.test.ts:1114`, `:1124`, `:1143`,
`:1158`, `:1179`; `packages/pi-plugin/src/config/index.test.ts:765`.
Impact: High. The daemon and the plugin select different fold authorities for
one session.
Open questions:
- Does "`false` with a separate `Unresolved` admission" satisfy the falsifier
  "either side turns a rejected admission into `false`"? D1a says "never
  `false`"; the landed code and fixture say `false` plus `Unresolved`, and
  every consumer found gates on the admission (needs human input).

### fa-n02-first-commit-adopts-authority

Type: safety
Reachability: default-production - every transform pass plans its authority
from the store (`load_fold_authority`, `crates/memory-store/src/lib.rs:13272`;
`fold_authority::plan`, `crates/daemon/src/fold_authority.rs:95`) and stamps
the adoption into its commit (`stamp_fold_authority`,
`crates/daemon/src/transform.rs:2154`, called at `:2756` and `:3400`); a fresh
session under any admitted configuration adopts on its first committing pass.
Status: active
Exercised: yes - PR #903 (#855) gate and #859 PR A's run at `fd0b52aa5` (6,124
passed): `the_first_committing_pass_adopts_over_a_state_sync_row` (a real
`state_sync` row, both intents),
`a_losing_first_adopter_converges_on_the_winner` (a rival commit between the
loser's plan and commit), `a_fold_artifact_written_after_the_plan_replans_the_adoption`
(row-version fence; the PR records a failing negative control without it),
`an_unresolved_configuration_adopts_nothing`,
`legacy_rows_adopt_by_their_fold_artifacts`, the 128-case
`the_transition_table_follows_the_session_authority_rules`, and
`a_non_boolean_fold_authority_is_a_serde_error_on_every_read`.
Guarantee: Only the first accepted committing pass adopts the
binding-derived authority for an unadopted session; competing routes converge
on one value.
Check: `always` - at every committed transform, `eidnara_folds` changes from
`None` to `Some(v)` only when the committing pass planned `adopt = Some(v)`
from an admitted intent at the row version it loaded, and never changes from
`Some(_)` outside the authority reset. `always` because every committing
pass passes through `stamp_fold_authority`. Falsifier: the losing pass
establishes its authority, a default `false` blocks adoption of `true`, or
row existence is taken as adoption.
Fault/timing angle: A rival adoption or artifact write between the plan's
`load_fold_authority` and the pass commit; a state-sync or diagnostic write
that creates the row before any transform.
Required faults and enabling state: Two bindings with different intents on
one session; a forced CAS loss after the plan; a row created by state sync;
an unresolved admission; keyless rows with and without fold artifacts; a
non-boolean stored value.
Confidence: high - [evidence](evidence/fa-n02-first-commit-adopts-authority.md).
The field's serde default and skip (`crates/memory-store/src/lib.rs:2482-2487`),
the SQL read and Serde error (`:13272-13315`), the planner's adopt arms
(`fold_authority.rs:105-112`), the admission-aware intent
(`crates/daemon/src/config.rs:181-185` at `0ff62b29a`), and the row-version fence
(`transform.rs:2158-2163`) were read at HEAD; the witnesses were run in the
cited gates. The competing adopter is a direct store commit from the
pre-commit hook, not a second handler pass.
Existing check: `crates/daemon/src/fold_authority_handler_tests.rs:135`
`the_first_committing_pass_adopts_over_a_state_sync_row`; `:163`
`a_losing_first_adopter_converges_on_the_winner`; `:742`
`a_fold_artifact_written_after_the_plan_replans_the_adoption`; `:203`
`an_unresolved_configuration_adopts_nothing`; `:329`
`legacy_rows_adopt_by_their_fold_artifacts`;
`crates/daemon/src/fold_authority.rs:200`
`the_transition_table_follows_the_session_authority_rules`;
`crates/memory-store/src/lib.rs:29736`
`a_non_boolean_fold_authority_is_a_serde_error_on_every_read`.
Impact: High. Routes that read different authorities for one session mix
fold coordinates.
Open questions:
- Is a rival commit from the pre-commit hook a sufficient stand-in for two
  concurrent first passes through two routes? Resolved: it moves the row
  version exactly as a second pass would, so the fence is exercised; a
  two-route interleaving is a refinement.

### fa-n03-authority-change-requires-quiescent-bind

Type: safety
Reachability: explicit-config-only - a change needs an adopted session and a
later bind whose admitted configuration derives the other authority
(`fold_authority.rs:113-130`), which only a configuration edit or a second
configuration root produces.
Status: active
Exercised: yes - PR #903 (#855) gate and #859 PR A's run at `fd0b52aa5`:
`a_quiescent_bind_changes_authority_in_both_directions_through_the_reset`
(epoch + 1 per change), `a_sibling_binding_keeps_the_change_pending_until_a_quiescent_bind`,
`a_sibling_bound_during_the_change_keeps_it_pending` (sibling inserted after
the plan; the PR records a failing negative control without the fence),
`a_busy_summarizer_keeps_the_change_pending_across_a_restart` (binding table
cleared, store kept), `an_emergency_rerun_after_publication_keeps_the_change_pending`,
`an_ordinary_recomp_reset_preserves_the_adopted_authority`, and the store
tests for the replacement write, a busy summarizer, and a pending
publication on an Idle session.
Guarantee: A disagreeing bind changes authority only with no sibling
binding, an Idle summarizer, and no pending publication, validated inside
the reset transaction, and the replacement value is written in that
transaction.
Check: `always-or-unreached` - whenever `eidnara_folds` changes from
`Some(a)` to `Some(b)`, the same transaction advanced `revert_epoch`, emptied
core and metadata, deleted identity rows, and observed summarizer Idle and no
pending publication row (`crates/memory-store/src/lib.rs:13344-13355`, `:13373`,
`:13400`), and the change ran under the bindings mutex with no participating
sibling (`crates/daemon/src/lib.rs:302-314`). `always-or-unreached` because
most sessions never change authority. Falsifier: authority changes without
the epoch-fenced reset; a blocked change alters the serving mode; an ordinary
recomp reset changes authority.
Fault/timing angle: A sibling binds, or the summarizer leaves Idle, or a
publication becomes pending, between the plan and the reset.
Required faults and enabling state: An adopted authority; a changed
configuration; each quiescence blocker alone; a sibling bind interleaved
after the plan; a recomp reset; an emergency rerun.
Confidence: high -
[evidence](evidence/fa-n03-authority-change-requires-quiescent-bind.md). The
planner's change and pending arms, the fence, the in-transaction re-check,
the replacement write beside the epoch advance, and recomp's preservation
(`reset_session_for_recomp`, `crates/memory-store/src/lib.rs:13248`) were read
at HEAD. The "restart" in the busy-summarizer witness clears the binding
table in place rather than reopening the handler.
Existing check: `crates/daemon/src/fold_authority_handler_tests.rs:219`
`a_quiescent_bind_changes_authority_in_both_directions_through_the_reset`;
`:245` `a_sibling_binding_keeps_the_change_pending_until_a_quiescent_bind`;
`:778` `a_sibling_bound_during_the_change_keeps_it_pending`; `:289`
`a_busy_summarizer_keeps_the_change_pending_across_a_restart`; `:656`
`an_emergency_rerun_after_publication_keeps_the_change_pending`; `:314`
`an_ordinary_recomp_reset_preserves_the_adopted_authority`;
`crates/memory-store/src/lib.rs:29782`
`the_authority_reset_writes_its_replacement_and_ordinary_resets_keep_the_authority`;
`:29815` `a_busy_summarizer_refuses_the_authority_reset`; `:29842`
`a_pending_publication_refuses_the_authority_reset_of_an_idle_session`.
Impact: High. A change under a live firing publishes old coordinates into a
session that claims the new authority.
Open questions:
- Does a reopened handler over a store with a non-Idle summarizer keep the
  change pending? Unresolved, needs a busy-summarizer case through the
  `restarted` helper; the store-level refusal covers the durable check.

### fa-n04-quiescent-change-completes

Type: liveness
Reachability: explicit-config-only - requires the same disagreeing
configuration as FA-N03 on a quiescent session.
Status: active
Exercised: partial - obligation (a) only. PR #903 (#855) gate and #859 PR A's run
at `fd0b52aa5`:
`authority_changes_survive_restarts_and_serve_first_passes` (folded session,
reopen, native change, reopen, Eidnara change on `big_messages_from(40)`
committing with no coverage and epoch + 1),
`a_descended_target_whose_binding_disagrees_resets_to_a_first_pass`, and the
100 seeded histories of `bounded_operation_histories_follow_the_authority_model`.
Obligation (b) is not exercised: no test kills
the process between the reset commit and the same pass's commit, and the
final slice is not headed by an OpenCode compaction summary.
Guarantee: With quiescence maintained and storage available, one disagreeing
bind applies the reset and the next accepted transform starts as a first
pass on the current array.
Check: `always-or-unreached` - two bounded obligations. (a) Fault-free
recovery: after interference stops (no rival committer, no sibling binding,
no durable quiescence blocker), with quiescence and an admissible request
maintained, the first transform invocation that plans the change completes
at that invocation's exit: it commits one authority reset, then commits the
pass with `coverage_ordinal` `None` and `revert_epoch` advanced by exactly
one. The bound is one call of `apply_once_with_estimator`
(`crates/daemon/src/transform.rs:2013`): the attempt counter starts at 0
(`:2019`), each retry requires it below `MAX_CAS_RETRIES = 8` (`:81`,
`:2027`, `:2061`, `:2094`, `:2113`), and the committed reset takes one
increment (`:2045-2054`), so the call makes at most nine attempts, with the
counter at 0 through 8, and one authority reset. (b) Post-kill: after a
process death between the reset commit and the pass commit, and a reopen,
one reopened pass completes without a second authority reset.
`always-or-unreached` because the change is optional; both bounds are in
attempts and invocations, not time.
Fault/timing angle: Process death after the reset commit and before the
pass's own commit; a restart before the next transform.
Required faults and enabling state: A quiescent adopted session; a
disagreeing admitted bind; a native slice; for (a), interference stopped
before the invocation; for (b), a test-only kill point after
`reset_session_for_authority` commits, then a reopen.
Confidence: medium - [evidence](evidence/fa-n04-quiescent-change-completes.md).
The attempt loop, the reset's full clearing
(`crates/memory-store/src/lib.rs:13357-13427`),
and the empty binding table after reopen were read at HEAD. The restart
witnesses fall between transform calls, so the kill window inside one call
is argued from the reset leaving no coverage, not tested.
Existing check: `crates/daemon/src/fold_authority_handler_tests.rs:840`
`authority_changes_survive_restarts_and_serve_first_passes`; `:591`
`a_descended_target_whose_binding_disagrees_resets_to_a_first_pass`; `:219`
`a_quiescent_bind_changes_authority_in_both_directions_through_the_reset`;
`:1030` `bounded_operation_histories_follow_the_authority_model`.
Impact: High. A transition that stays pending forever, or a first pass that
reuses pre-change history.
Open questions:
- Does a first pass after a kill between the reset and the pass commit serve
  the current slice without pre-change state? Unresolved, needs a test-only
  kill point and a reopen.

### fa-n05-native-authority-gates-fold-work

Type: safety
Reachability: default-production - an empty chain is the default, so a fresh
session adopts native (`DaemonConfig::eidnara_folds`,
`crates/daemon/src/config.rs:181-185` at `0ff62b29a`) and every non-subagent
pass reaches the gate (`crates/daemon/src/lib.rs:9678-9689`).
Status: active
Exercised: partial - the preparation clause is covered from both callers
and the wrapup refusal is witnessed; the wrapup ordering clause, "before
snapshot or boundary work", has no counter and is the open question below.
PR #903 (#855) gate and #859 PR A's run at `fd0b52aa5`:
`native_authority_skips_every_fold_step_even_with_a_live_chain` (first-unit
caller, live chain non-empty, preparation full-load count unchanged, trigger
timings zero, no producer start or connect, no `last_no_fire`, a repeat
writes no row) and `wrapup_is_refused_under_native_authority` (`ok: false`,
`reason: native_authority`, zero producer starts); that witness
runs at 45,000 of 50,000 tokens, 90 percent, below `Emergency95`. #1068
(#1061, head `f04c54e4d`) adds the high-pressure first-unit witness:
`a_native_pi_pass_serves_m0_m1_then_every_row_and_starts_no_summarizer`
serves a long Pi window at 48,000 of 50,000 tokens, 96 percent, under a
native binding that keeps a live chain (`compaction.enabled: false`); the
pass settles with `no_fire` `native_authority`, zero trigger timings, and
zero producer starts and connects, and `the_same_pi_windows_differ_by_binding_alone`
shows the same window at the same pressure folds with one start under an
Eidnara binding. At 96 percent the scheduler's hard-wall band is
`Emergency95` (`crates/daemon/src/scheduler.rs:489-497`, `:716-718`), so the
pass takes the emergency branch of the first unit (`lib.rs:9097-9098`,
through `prepare_history_summarizer`, `:9640-9651`). The rerun caller
(`lib.rs:9292`) is not a reachable native state: native preparation returns
`Complete` (`:9660-9664`), which settles in the first unit (`:9135-9151`),
and the rerun follows only a completed `Busy` wait in
`finish_emergency_pass` (`:9156`), which native authority never produces.
Every caller reaches the one gated function (`:9653`), so the rerun caller
is covered structurally by the shared gate, not by a witness. Wrapup's
snapshot and boundary work are not counted.
Guarantee: Under native authority the shared preparation entry returns
before its store load, trigger evaluation, or firing, from both callers, and
`session.wrapup` refuses before snapshot or boundary work.
Check: `unreachable` - under an applied native authority,
`prepare_history_summarizer_fire` (`crates/daemon/src/lib.rs:5475`) and
`record_no_fire` (`:6086`) never execute from any caller (`:9123`, `:9145`,
`:9292`), and the wrapup handler returns `reason = "native_authority"`
(`:7460-7468`) before the transform snapshot read. `unreachable` because
these are named code points that must not run. Falsifier: live
configuration bypasses stored authority; any `record_no_fire` commit.
Fault/timing angle: A configuration change after binding that makes the live
chain non-empty; an Eidnara-intent sibling over a stored native session.
Required faults and enabling state: A stored native authority with a
non-empty live chain; a first-unit pass, including one at or above 95
percent of the context limit (the native high-pressure first-unit case);
a `session.wrapup` call. The rerun caller has no native construction: it
needs a completed `Busy` wait, which native preparation never returns.
Confidence: high -
[evidence](evidence/fa-n05-native-authority-gates-fold-work.md). The gate is
the first statement of `prepare_history_summarizer_with` and reads the
pass's applied authority (`summarizer.eidnara_folds`, set from
`pass.result.fold_authority.eidnara_folds` at `lib.rs:9648` and `:9112`),
not the live configuration. The wrapup refusal follows an entry
`load_fold_authority` (`lib.rs:7450`), which the record's "before snapshot
or boundary work" allows.
Existing check: `crates/daemon/src/fold_authority_handler_tests.rs:54`
`native_authority_skips_every_fold_step_even_with_a_live_chain`; `:115`
`wrapup_is_refused_under_native_authority`; `:271` and `:804` (native
diagnostics while a change is pending); `crates/daemon/src/pi_native_serving_tests.rs:652`
and `:710` (#1068, the 96 percent native arm and its Eidnara control).
Impact: High. Unauthorized folding and hidden segment creation beside the
harness's own compaction.
Open questions:
- Does a native pass at or above 95 percent settle in the first unit with
  `native_authority`? Resolved: #1068's 96 percent arm settles with
  `native_authority` and starts no producer; the rerun caller is not
  reachable under native authority, so its coverage is the shared gate.
- Should wrapup's snapshot and boundary reads be counted? Needs human input:
  PR #903 lists the counters as follow-up coverage pending an owner decision.

### fa-n06-native-state-stays-additive

Type: safety
Reachability: default-production - native is the default authority, and
every native non-subagent pass takes the additive path
(`crates/daemon/src/transform.rs:3341-3342` at `07ea883b5`).
Status: active
Exercised: partial - PR #903 (#855) gate and #859 PR A's run at `fd0b52aa5`:
`assert_native_state` (no identity rows, no `tail_hygiene_baseline`, no
coverage, no folded sequence) runs after native passes in
`native_authority_skips_every_fold_step_even_with_a_live_chain`,
`a_quiescent_bind_changes_authority_in_both_directions_through_the_reset`,
`authority_changes_survive_restarts_and_serve_first_passes` (from a folded
session with identity rows), `a_resent_descent_after_a_change_to_native_is_acknowledged_as_a_replay`,
`native_metadata_does_not_grow_with_the_message_count`, and every native
step of the bounded histories; the store test
`a_native_authority_state_sync_keeps_the_session_free_of_fold_coordinates`
covers state sync with seeds. #1068 (#1061, head `f04c54e4d`) adds Pi-profile
passes: `assert_native_commit` runs `assert_native_state` after every native
commit of three Pi witnesses (`pi_native_serving_tests.rs:652`, `:778`, and
`:843`; the binding comparison at `:710` checks only the stored authority)
and also asserts the ingress scalars
(`newest_live_block_id`, `newest_live_ordinal`, and `last_usage` equal the
pass's), with at least one committed pass in each history, including after
a memory HARD and a state-sync epoch bump. The "bootstrap" writer the record
names is not identified by any witness.
Guarantee: Native-mode accepted metadata contains no fold coverage, identity
map entries, served fingerprints, or tail baseline; shared ingress scalars
and additive injections remain.
Check: `always` - after every commit to a session whose stored authority is
`Some(false)`: no `block_identities` rows, `coverage_ordinal` and
`tail_hygiene_baseline` absent, `folded_history_segment_seq == 0`, and no
derived state promoted (`derived: None`, `transform.rs:3296`), while
`newest_live_block_id` and `last_usage` follow ingress. `always` because
every native writer must hold it. Falsifier: identity adoption runs through
shared ingress; seeding repopulates forbidden state.
Update, 2026-12-29 (#2073): where the user lists a transient tool, a pass of a native
session writes the `block_identities` rows of its transient answers, of the
results of their to-do and `question` calls and, since #2362, of each shell line that the user ran in Pi while the list takes `bash`,
and of no other message (`crates/daemon/src/transform.rs#new_answer_identities`;
`crates/daemon/src/transient_tests.rs#a_session_that_pi_folds_stores_the_fixed_word_of_a_transient_shell_line`). Each
has the word `transient` for what is withheld, by which a later pass knows the
answer once the harness's compaction has taken its result. Whether a shell line is
withheld goes by the list alone, not by the word in its row
(`crates/daemon/src/transient_tests.rs#a_shell_line_goes_by_the_list_and_not_by_its_stored_word`).
These are the rows that a native pass writes: of the plain result of a listed tool it writes none. One that stands stays once the tool has left the list, or the list is empty, so the
table is sure to be empty only in a session in which no pass, of either authority, had a transient block. A reset of the folds
keeps the rows that hold the word, in a session of either authority, and deletes the others, so a session that Eidnara folded before can hold the row of such a result.
`crates/daemon/src/transient_answer_tests.rs#an_answer_stays_withheld_once_its_result_has_left_the_window`
reads the rows. Where no pass had a transient block the guarantee stands as written, and so
what the evidence record, FA-E01 and FA-N12 say of the additive path.
Fault/timing angle: The authority reset into native, state sync with seeds,
lineage descent, and the additive passes that follow.
Required faults and enabling state: A large prior folding state followed by
a legal native transition; then additive passes, a seeded state sync, and a
descent edge.
Confidence: high - [evidence](evidence/fa-n06-native-state-stays-additive.md).
At `07ea883b5` the additive path calls only `apply_ingress_scalars`
(`transform.rs:3038`, defined at `:5740`); `apply_ingress_identities`
(`:5759`) is called only on the folding path (`:4303`); native state sync
empties the segment batch (`crates/memory-store/src/lib.rs:12099-12104`).
Served fingerprints and baseline parts are not `ModuleMeta` fields after
#905 and #906.
Existing check: `crates/daemon/src/fold_authority_handler_tests.rs:54`,
`:245`, `:865`, `:581`, `:671`, `:1055` (through `assert_native_state`,
`:19`); `crates/daemon/src/pi_native_serving_tests.rs:621`
`assert_native_commit`, used by `:652`, `:778`, and `:843` (#1068);
`crates/memory-store/src/lib.rs:26941`
`a_native_authority_state_sync_keeps_the_session_free_of_fold_coordinates`;
`crates/daemon/src/transform_read_bound.rs:764`
`native_pass_reads_are_bounded_independent_of_stored_rows`; folding-path
counterpart `crates/daemon/src/transform.rs:15616`
`a_completed_tail_that_turns_provisional_is_removed_and_re_adopted_exactly`.
Impact: High. Native sessions would keep message-proportional state that no
reader uses.
Open questions:
- Does "bootstrap" mean the state-sync seed boundary (witnessed) or the
  lineage `AlreadyBootstrapped` disposition (not constructed under native
  authority)? Needs human input.

### fa-n07-conflict-disposition-is-authoritative

Type: safety
Reachability: default-production - every plugin boot with `enabled` runs
`detectConflicts` (`packages/opencode-plugin/src/index.ts:208-228`), and with
the default empty chain an OpenCode `compaction.auto = false` left by an
earlier setup is the `warn` state.
Status: active
Exercised: partial - PR #899 (#853) owns the detector matrix
(`packages/opencode-plugin/src/shared/conflict-detector.test.ts:502`), the
mixed rows (`:558`), the unresolved-source tests (`:578`, `:589`, `:606`),
the fixer (`shared/conflict-fixer.test.ts:659`), both status RPCs
(`plugin/rpc-handlers.test.ts:582`), the TUI label
(`tui/compaction-off.test.ts:75`), and the entry-bundle boot "a configuration
with no fold authority boots with a warning and keeps the RPC server"
(`src/index.entry.test.ts:203`); PR #904 (#856) adds the pending and
root-mismatch `warn` (`shared/fold-authority-status.test.ts:282`,
`plugin/rpc-handlers.test.ts:179`). All ran green in #899's and #904's
`bun run check:repo` gates. No runtime witness covers TUI startup under
`warn` (`tui/index.tsx:1111-1117`); #899 records typecheck and the
compiled-TUI freshness check as its only coverage, and no test asserts the
sidebar stays up.
Guarantee: Detection produces one desired compaction target, one actionable
patch, its unresolved entries, and one disposition, consumed consistently by
server boot, TUI, setup, doctor, and formatting.
Check: `always` - native folds with resolved `auto = false` alone give `warn`
with desired target `auto = true` (`shared/conflict-detector.ts:117-121`);
the actionable patch carries `{ auto: true }` only when the config files
control the setting, and an `OPENCODE_DISABLE_AUTOCOMPACT`, inline
`OPENCODE_CONFIG_CONTENT`, or external host-layer override yields an empty
patch plus a source-specific `unresolved` entry (`splitCompactionPatch`,
`:172-195`; `compactionOverrideSource`, `:197-204`); any DCP, OMO, or
Eidnara-folds `auto`/`prune` conflict gives `disable`, dominating `warn`;
otherwise `none` (`conflictDisposition`, `:166-170`); each
consumer branches on that value only; `native_compaction_active` equals the
host's resolved `compaction.auto` and is absent without an observation
(`plugin/rpc-handlers.ts:543-545`, `:790-791`). `always` because every boot
and CLI run evaluates it. Falsifier: a warning disables RPC or the sidebar;
prune or absence reports native compaction active.
Fault/timing angle: Mixed conflict classes; a missing host observation;
environment or inline sources a file edit cannot change.
Required faults and enabling state: Warn plus DCP or OMO; `auto = false,
prune = true`; an absent observation; `OPENCODE_DISABLE_AUTOCOMPACT` or
inline `OPENCODE_CONFIG_CONTENT` forcing `auto = false`; for #904, a daemon
summary with a pending target or a different configuration root.
Confidence: high -
[evidence](evidence/fa-n07-conflict-disposition-is-authoritative.md). The
detector, fixer, boot, TUI, setup, doctor, diagnostics, and RPC consumers
were read at `d7b330113`. At `286ffaf81` two comments disagreed with the
code, and `d7b330113` corrected both: the TUI said `isCompactionEnabled`
"defaults to `true`" after a load failure (`tui/index.tsx:1099` there), but
it is `false` for `{}` (`config/agent-disable.ts:21-29`), and `d7b330113`
removed the comment; `CompactionOwnership` said `nativeActive` reads `auto`
or `prune` (`plugin/rpc-handlers.ts:385-386` there), and it now says
`auto`, which the code reads alone (`plugin/rpc-handlers.ts:791`).
Existing check: `packages/opencode-plugin/src/shared/conflict-detector.test.ts:502`
(seven mode-by-host rows asserting disposition, patch, and flags); `:558`
(native `warn` plus DCP or OMO gives `disable` and keeps `{ auto: true }`);
`:578`, `:589`, `:606` (environment, inline, and host-only `auto = false`:
`warn`, an empty patch, and one unresolved entry naming the source); `:625`
("formats a warning without claiming Eidnara is disabled");
`shared/conflict-fixer.test.ts:659`, `:679`, `:689`;
`plugin/rpc-handlers.test.ts:582`, `:179`; `tui/compaction-off.test.ts:75`;
`src/index.entry.test.ts:203`; `shared/fold-authority-status.test.ts:282`;
`plugin/conflict-warning-hook.test.ts:198` (a warning replaces one the other
disposition left).
Impact: High. A `warn` that disables loses memory features for a user with
no summarizer; a false "native compaction" label hides a session with no
fold authority.
Open questions:
- After a configuration-load failure the TUI detects under native folds
  (`tui/index.tsx:1099-1107`) and shows `warn`, while the server refuses to
  start (`index.ts:77`). Is native the intended TUI reading of a load failure,
  or should it be unresolved (needs human input)?
- TUI startup under `warn` has no runtime witness: unresolved, needs a TUI
  startup harness.

### fa-n08-repair-uses-the-proposed-document

Type: safety
Reachability: explicit-config-only - reached only when a user runs
`eidnara setup` (`runSetup`, `packages/cli/src/commands/setup-opencode.ts:521`)
or `eidnara doctor` (`runDoctor`, `packages/cli/src/commands/doctor-opencode.ts:284`;
repairs only with `--force`).
Status: active
Exercised: yes - PR #900 (#854) owns the 21 command-level setup tests in
`packages/cli/src/commands/setup-opencode-authority.test.ts`, each in isolated
`HOME`, XDG, and `PATH` directories: keep versus remove (`:358`), thrown
write failure (`:642`, `:669`), environment-forced `auto = false` (`:561`),
SIGKILLed child between the writes (`:611`, `:628`), declined repairs
(`:538`, `:548`), and unloadable proposal or project tier (`:573`, `:524`);
and doctor's "treats a configuration that does not load as unresolved and
leaves host settings alone" (`doctor-opencode.test.ts:507`). All ran green in
#900's and #904's `bun run check:repo` gates.
Guarantee: Setup normalizes and validates its proposed document before
deriving authority, requesting consent, or choosing the host patch; repaired
files are re-detected; consent never changes the authority decision; a
loader failure is unresolved, not native.
Check: `always-or-unreached` - at setup or doctor completion: the authority
printed and the host patch applied equal `foldAuthorityOf` of the proposed
document validated by `loadUserTierConfigText`; an unresolved proposal or
project tier writes no host file; a declined repair that includes a
compaction conflict (`compactionAuto`, `compactionPrune`, or
`noFoldAuthority`) writes no compaction key and warns that OpenCode's
compaction settings stay as they are, and a declined repair with only DCP or
oh-my-opencode conflicts writes the authority's compaction patch and warns
that setup still writes it; neither decline changes the authority; "Written,
restart required" appears only when the read-back matches both files; doctor
leaves host files unchanged for an unresolved configuration.
`always-or-unreached` because the path runs only on an explicit command.
Fault/timing angle: The window between the two file writes; a declined
repair with and without a compaction conflict; environment or inline sources
a file edit cannot change.
Required faults and enabling state: Keep-chain versus remove-all-fields; a
thrown failure between the writes; `OPENCODE_DISABLE_AUTOCOMPACT` forcing
`auto = false`; a process kill between the writes; an unloadable proposal and
project tier; a declined fix that holds only an oh-my-opencode conflict.
Confidence: high -
[evidence](evidence/fa-n08-repair-uses-the-proposed-document.md). The setup
order (`packages/cli/src/commands/setup-opencode.ts:652-677` before consent at
`:692-743`), freshness checks (`:777-793`), authority-ordered writes
(`:835-846`), rollback and read-back (`:867-885`, `:950-971`), and doctor's
unresolved branch (`packages/cli/src/commands/doctor-opencode.ts:84-103`,
`:557-560`) were read at `0ff62b29a`; this record cites every line in the
tree of #1329, resolved by symbol. The decline rule
(`packages/cli/src/commands/setup-opencode.ts:733-744`) was read in the tree
of #1329, which scopes its warning and its kept compaction fields to a
declined fix that includes a compaction conflict.
Correction to #900's description: `betweenWrites` is not fixed after the
OpenCode write; `e414db3e0`, merged with #900, orders the writes by
authority, and `setup-opencode-authority.test.ts:611` and `:628` cover both
orders.
Existing check: `packages/cli/src/commands/setup-opencode-authority.test.ts:142`,
`:279`, `:293`, `:304`, `:325`, `:349`, `:358`, `:381`, `:390`, `:404`,
`:423`, `:454` (a plugin-only decline writes the compaction patch), `:469`,
`:524`, `:538`, `:548`, `:561`, `:573`, `:611`, `:628`, `:642`, `:669`;
`packages/cli/src/commands/doctor-opencode.test.ts:425` (authority line and
native `auto = true` repair without a registered plugin), `:464` (native
repair beside a blocking DCP conflict), `:507`.
Impact: High. Setup leaves zero or two configured fold authorities, or
reports a partial write as done.
Open questions:
- D2 says a failure between the writes is reported as "written, restart
  required" with a read-back; setup rolls back first and reports "rolled
  back" or a mismatch. #900 records the deviation for the owner, and the
  falsifier holds; does the owner accept it (needs human input)?

### fa-n09-only-accepted-results-publish-derived-state

Type: safety
Reachability: explicit-config-only - only the Eidnara folding path proposes
derived state. `apply_once` returns through `apply_additive_only` unless the
session's stored authority folds (`crates/daemon/src/transform.rs:3217-3218`),
the additive result carries `derived: None` (`:3162`), and a session adopts
Eidnara folds only from a configuration with a non-empty user-tier chain
(`DaemonConfig::eidnara_folds`, `crates/daemon/src/config.rs:181-185` at `0ff62b29a`)
or, since #2431, with `compaction.edits` set to `true`
(`crates/daemon/src/config.rs#serves_edits`).
Status: active
Exercised: yes - #906's recorded `cargo test --workspace --all-features
--locked` gate runs the promotion family:
`committing_and_no_write_passes_promote_under_a_charged_lease_and_a_restart_forgets`
(commit and no-write promotion, charged prior lease, restart absence),
`a_pass_that_loses_every_compare_and_swap_publishes_nothing` (rival on every
attempt), `a_sibling_route_waits_for_promotion_and_a_delete_revokes_the_paused_incarnation`,
`a_session_purged_while_its_pass_awaits_promotion_stays_absent`,
`a_caller_cancelled_after_the_commit_still_promotes_once_the_worker_finishes`,
`a_committed_pass_whose_boundary_read_fails_still_promotes`,
`a_worker_lost_between_commit_and_promotion_leaves_the_commit_and_no_derived_state`,
and the child-process SIGKILL cut
`a_process_killed_between_commit_and_promotion_keeps_the_commit_and_forgets_the_derived_state`.
Each also ran green in the #859 PR A run at `fd0b52aa5` (6,124 passed).
Guarantee: Only an accepted transform promotes complete immutable derived
state, including a successful no-write pass; losers publish nothing; caller
cancellation after commit still promotes when the worker finishes; process
death between commit and promotion leaves absence.
Check: `always-or-unreached` - on every successful installation by
`promote_derived` (`crates/daemon/src/lib.rs:2153-2189`): provenance, the
installed state's `accepted_row_version` is the proposing pass's committed
row version or, for a pass that wrote nothing, the row version it read,
re-read as still current at acceptance
(`crates/daemon/src/derived_state.rs:70-92`), and the pass's snapshot
generation is still InFlight or Ready; ordering, the installed
`(revert_epoch, accepted_row_version)` is not below the retained one. After
a rejected promotion the retained state is unchanged (an unknown,
superseded, or removed generation, or an older pair, `lib.rs:2175-2182`) or
absent (a state over the retained-byte limit, `:2193-2198`). An unaccepted
transform promotes nothing: an error returns before promotion (`:9242`),
and a no-write proposal whose read version is no longer current is not
accepted. An accepted commit whose later response construction fails still
promotes: the post-commit boundary read failure is carried in the output
and becomes the error only at `finished()`, after promotion (`:9278-9279`,
`crates/daemon/src/transform.rs:1742-1747`). `always-or-unreached` because
promotion runs only on the folding path, which a default configuration
never enters.
Fault/timing angle: CAS loss; caller cancellation after the commit; a sibling
route's pass on the same session waiting in the lane; session delete, purge,
route replacement, or recomp `begin` during the pause between commit and
promotion; eviction; process death or worker unwind in that pause; a
post-commit boundary-read failure.
Required faults and enabling state: A folding session with a retained prior
state; a pause at the `promote_derived:<session>` attempt hook (test builds)
or at the fixture halt point
(`EIDNARA_FIXTURE_HALT_BEFORE_DERIVED_PROMOTION`, `direct-host-fixture`
feature); a rival committer on every attempt; a second route bound to the
session; a real `session.delete`; SIGKILL of the fixture child.
Confidence: high -
[evidence](evidence/fa-n09-only-accepted-results-publish-derived-state.md).
Read at `0ff62b29a`: `ProposedDerivedState::accept`
(`crates/daemon/src/derived_state.rs:70-92`), `DerivedState::supersedes`
(`:30-33`), `TransformSnapshotCache::lease_derived` and `promote_derived`
(`crates/daemon/src/lib.rs:2142-2187`), the generation check (`:2242-2250`),
`remove` clearing derived state (`:2252-2258`), the lease taken before `begin`
in `first_unit` (`:8899-8900`), and promotion before `finished()`
(`:9247-9249`; `promote_derived_state` `:9252-9281`). The verification
strategy's reference model `(epoch, accepted_version, derived_payload,
lease)` is not built; the tests assert outcomes directly.
Existing check: `crates/daemon/src/lib.rs:36326`
`committing_and_no_write_passes_promote_under_a_charged_lease_and_a_restart_forgets`;
`:35404` `a_pass_that_loses_every_compare_and_swap_publishes_nothing`;
`:35442` `a_committed_pass_whose_boundary_read_fails_still_promotes`; `:35506`
`a_sibling_route_waits_for_promotion_and_a_delete_revokes_the_paused_incarnation`;
`:35608` `a_session_purged_while_its_pass_awaits_promotion_stays_absent`;
`:35628`
`a_worker_lost_between_commit_and_promotion_leaves_the_commit_and_no_derived_state`;
`:35656`
`a_caller_cancelled_after_the_commit_still_promotes_once_the_worker_finishes`;
`:21727`
`derived_state_keeps_the_newest_acceptance_of_a_live_generation_under_the_shared_budget`
(cache unit: older epochs and versions ignored, unknown, superseded, and
removed generations refused, exact lease charge, shared eviction);
`crates/daemon/src/derived_state.rs:122`
`newer_epochs_and_versions_supersede_and_keys_select_by_epoch_and_generation`;
`:148` `a_no_write_proposal_is_accepted_only_while_its_read_version_is_current`;
`crates/daemon/tests/derived_state_crash_cut.rs:76`
`a_process_killed_between_commit_and_promotion_keeps_the_commit_and_forgets_the_derived_state`.
All #906.
Impact: High. Speculative or older-incarnation derived state steers later
hint deferral, divergence reporting, and tail-hygiene decisions.
Open questions:
- Resolved: when the active-lease budget refuses (`MAX_ACTIVE_SNAPSHOT_LEASES`
  8, `crates/daemon/src/lib.rs:891`), `lease_derived` returns `None` and the
  pass reads absence. Its accepted proposal carries no baseline parts, and
  since `96aad0baf` (#906 on `main`) promotion keeps the retained parts of
  the same revert epoch instead of replacing them with absence
  (`:2161-2170`). Witnesses:
  `a_pass_refused_a_lease_keeps_the_retained_baseline_parts` (`:35260`) and
  `a_promotion_without_parts_keeps_the_retained_parts_of_its_epoch_only`
  (`:35293`).
- Is the direct-assertion test family accepted in place of the reference
  model the verification strategy names? (needs human input)

### fa-n10-unknown-served-history-defers-hints

Type: safety
Reachability: explicit-config-only - hint admission runs inside `apply_once`
past the native gate (`crates/daemon/src/transform.rs:3217-3218`, admission
`:4222-4227`); the additive path decides no hint and carries no derived
state (`:3162`).
Status: active
Exercised: yes - #906's recorded workspace gate runs the predicate table
`a_new_hint_defers_only_when_its_target_may_have_been_served_outside_a_bust`
(unknown, unknown plus bust, known-empty, served block, served whole message,
other block, empty-hint cases), the fixture lifecycle
`a_new_hint_defers_after_a_restart_forgets_what_was_served` (with retained
history a `SOFT+` pass admits the hint; after a fixture restart the same
hint is deferred and absent, a repeated `SOFT+` keeps it absent, and the next
`HARD` serves it once), and
`divergence_reports_nothing_against_an_unknown_served_history`. #859 PR A's run
adds `a_new_hint_is_skipped_while_every_deferral_slot_is_taken`.
Guarantee: Missing retained fingerprints mean unknown, not known-empty;
unknown defers a new non-empty hint unless the pass independently busts.
Check: `always-or-unreached` - at hint admission `user_hint_deferred` returns
true for a non-empty hint on a non-bust pass whenever the retained served
history for the session's revert epoch is absent, and false for a known-empty
history, an empty hint, or a bust; when 16 deferrals are already pending the
hint is skipped as `DeferralsFull` rather than admitted. Neither branch lets
unknown history authorize an immediate prefix mutation. Divergence against an
unknown history reports nothing. `always-or-unreached` because admission runs
only on the folding path.
Fault/timing angle: Daemon restart, eviction, `remove`, lease-budget refusal,
or a revert-epoch mismatch before a non-busting pass.
Required faults and enabling state: A folding session with no retained
derived state and an eligible non-empty hint on a non-bust pass; a
known-empty control; a bust control.
Confidence: high -
[evidence](evidence/fa-n10-unknown-served-history-defers-hints.md). Read
`user_hint_deferred` (`crates/daemon/src/transform.rs:7916-7934`),
`prior_served` (`:7936-7941`), `DerivedState::served_for`
(`crates/daemon/src/derived_state.rs:14-16`), the admission call and the
deferral cap (`crates/daemon/src/transform.rs:4222-4237`,
`MAX_PENDING_USER_HINT_BLOCK_IDS` `:148`), and the divergence call sites
(`:3553-3554`, `:3631-3632`, `:5135-5136`) at `0ff62b29a`.
Existing check: `crates/daemon/src/transform.rs:13339`
`a_new_hint_defers_only_when_its_target_may_have_been_served_outside_a_bust`
(#906); `crates/daemon/tests/eval_surface_ledger.rs:442`
`a_new_hint_defers_after_a_restart_forgets_what_was_served` (#906);
`crates/daemon/src/transform.rs:13394`
`divergence_reports_nothing_against_an_unknown_served_history` (#906);
`crates/daemon/tests/eval_surface_ledger.rs:533`
`a_new_hint_is_skipped_while_every_deferral_slot_is_taken` (#859 PR A).
Impact: High. Unknown history treated as empty lets a new hint mutate a
prefix the provider may have cached, a cache-stability violation.
Open questions: None.

### fa-n11-baseline-validity-requires-a-matching-join

Type: safety
Reachability: explicit-config-only - tail-hygiene refresh runs inside
`apply_once` past the native gate (`crates/daemon/src/transform.rs:3217-3218`,
join `:4963-4986`); `session.status` reports a tail-hygiene object only when
the durable row holds a baseline, which only a folding pass writes
(`crates/daemon/src/lib.rs:6893-6911`, write at
`crates/daemon/src/transform.rs:4973`).
Status: active
Exercised: yes - #906's recorded workspace gate runs the join table
`durable_scalars_join_retained_parts_by_generation` (no baseline gives a
fresh generation-1 baseline; missing and wrong-generation parts invalidate,
stay invalid without a bust, and recover on a bust; matching and
present-but-empty parts evaluate), the status test
`status_reads_hygiene_validity_joined_with_the_retained_parts` (missing,
matching, a diagnostics-only commit, the wrong generation, a restart), the
key test `newer_epochs_and_versions_supersede_and_keys_select_by_epoch_and_generation`
(epoch and generation selection), and the process-kill cut, whose restarted
fixture reports the baseline invalid. The status test makes its
diagnostics-only commit with a direct `store.commit`, not a transform pass.
Case (4), a disagreeing prefix, is constructed by
`non_append_mutation_invalidates_until_a_bust`
(`crates/daemon/src/tail_hygiene.rs:2210`), and the join table's
still-invalid and rebuilt steps construct cases (2) and (1) (`:2327-2349`).
Guarantee: Baseline consumers join durable scalars with retained parts by
session identity, reset epoch, and baseline generation; on a non-bust pass,
scalars without matching parts are not evaluable and invalidated; no durable
baseline, or a bust, is fresh; matching parts, including present-empty
parts, permit evaluation but do not by themselves make the baseline valid.
Check: `always-or-unreached` - both consumers take parts only from
`DerivedState::parts_for` (`crates/daemon/src/derived_state.rs:18-28`),
which returns them only for the session's cache entry, a matching revert
epoch, and a matching baseline generation. `refresh_tail_hygiene_baseline`
(`crates/daemon/src/tail_hygiene.rs:1080-1165`) then applies these cases in
order: (1) bust or fresh refresh - a cache-busting pass, or a pass with no
durable baseline, builds generation `previous + 1` (1 with none), evaluable,
from the measured parts, whatever the prior parts (`:1105-1133`); (2) sticky
invalidation on a non-bust - a durable baseline already
`generation_invalidated` stays invalid with no parts, even when the parts
match (`:1097-1104`); (3) key join - otherwise, missing or wrong-generation
parts give `evaluable: false`, `generation_invalidated: true`, and no parts,
before any prefix comparison (`:1135-1140`); (4) prefix comparison -
matching parts, including an empty list, reach `same_measured_prefix`, and a
disagreeing prefix also invalidates (`:1141-1143`); only an agreeing prefix
evaluates. Cases (1) and (2) are disjoint, so the code's order, which tests
(2) first (`:1097`), is the same decision. Matching keys permit evaluation;
they do not guarantee validity. `session.status` reports evaluable only when
the durable baseline is evaluable, not invalidated, and parts are retained
at the key (`crates/daemon/src/lib.rs:6893-6911`); it makes no prefix
comparison. A row-version advance that leaves the generation unchanged keeps
validity. `always-or-unreached` because both consumers see a baseline only
on folding sessions.
Fault/timing angle: Daemon restart, eviction or `remove`, an unrelated
row-version advance (diagnostics-only commit), a reset that advances the
revert epoch, a lease-budget refusal.
Required faults and enabling state: Durable scalars with missing, with
wrong-generation, and with genuinely empty parts, separately; a
diagnostics-only commit between promotion and the read; a restart.
Confidence: high -
[evidence](evidence/fa-n11-baseline-validity-requires-a-matching-join.md).
Read `refresh_tail_hygiene_baseline`
(`crates/daemon/src/tail_hygiene.rs:1080-1165`, the parts filter
`:1136-1140` ahead of `same_measured_prefix` `:1141`), `parts_for`
(`crates/daemon/src/derived_state.rs:18-28`), `prior_baseline_parts` and
`carried_derived_state` (`crates/daemon/src/transform.rs:7943-7966`), and the
status join (`crates/daemon/src/lib.rs:6893-6911`) at `0ff62b29a`. A
non-bust pass does not write its joined result durably: it evaluates it for
that pass's decisions (`crates/daemon/src/transform.rs:4976-4986`), so
"invalidated until a bust" holds because parts appear only from a bust or a
first refresh.
Existing check: `crates/daemon/src/tail_hygiene.rs:2278`
`durable_scalars_join_retained_parts_by_generation` (#906);
`crates/daemon/src/lib.rs:36875`
`status_reads_hygiene_validity_joined_with_the_retained_parts` (#906);
`crates/daemon/src/derived_state.rs:122`
`newer_epochs_and_versions_supersede_and_keys_select_by_epoch_and_generation`
(#906); `crates/daemon/src/lib.rs:36326`
`committing_and_no_write_passes_promote_under_a_charged_lease_and_a_restart_forgets`
(restart then non-bust stays invalid; a render-config `HARD` restores it;
#906); `crates/daemon/tests/derived_state_crash_cut.rs:76` (#906).
Impact: High. Missing parts read as an empty prefix produce false hygiene
decisions: a nudge or directive computed from a baseline that no longer
describes the served prefix.
Open questions:
- No witness makes the diagnostics-only commit through a transform pass; is
  the direct `store.commit` in the status test enough? (needs human input)

### fa-n12-identity-observations-survive-window-loss

Type: safety
Reachability: explicit-config-only - identity reads and writes belong to the
folding path (`enforce_block_identity` `crates/daemon/src/transform.rs:3694`,
`apply_ingress_identities` `:4169`, both past the native gate `:3217-3218`);
the additive path writes no identity rows. Publication needs a configured
firing.
Status: active
Exercised: yes - #905's recorded `cargo test --workspace --all-features
--locked --no-fail-fast` gate runs the store and daemon identity family:
`requested_identity_reads_do_not_grow_with_the_identity_table` (300 mids at
1k and 100k rows), `block_identity_deltas_keep_omitted_rows_and_scan_only_the_rows_they_write`,
`a_rejected_commit_writes_no_identity_row` (CAS loss),
`a_refused_commit_writes_no_identity_row` (durable-text refusal),
`a_failure_after_each_identity_mutation_rolls_the_whole_commit_back`,
`a_delta_that_writes_and_deletes_one_mid_is_refused`,
`identity_histories_match_a_per_session_reference_map` (100 seeded histories
of 32 operations with reopen), `transform_snapshot_resists_commit_between_state_and_overlay_reads`,
the descent and reset tests, the provisional-tail round trip, and
`a_window_that_drops_a_selected_message_fences_the_publication_out_and_keeps_its_rows`
(the dropped mid's row survives the window and its publication is fenced
out).
All ran green again in #906's and #859 PR A's runs.
Guarantee: Accepted identity changes are CAS-coupled upsert deltas; during
ordinary folding-window updates omitted mids survive until reset, deletion,
or native adoption, which clears legacy identity rows in the adopting
transaction; descent preserves observations. CAS and replay checks precede
identity mutation, and a later scan, serialization, or write failure rolls
back the transaction, preserving the previous durable state.
Check: `always-or-unreached` - at `commit_transform` the delta is applied
after both checks that return `Replay` (row-version CAS and history-segment
sequence, `crates/memory-store/src/lib.rs:11146-11176`) and after the
`cache_state` write, inside the same transaction (`:11204-11206`); the only
per-mid delete is the delta's `deletes` set (`:4973-4978`), which the
transform fills only for the provisional tail
(`crates/daemon/src/transform.rs:5620-5622`); requested-mid reads run inside
the snapshot read (`crates/memory-store/src/lib.rs:8859`); publication
refuses a selected mid whose row is absent or differs
(`:14184-14206`). `always-or-unreached` because identity writes happen only
on folding sessions.
Fault/timing angle: CAS loss; restart; covered edits; missing selected rows;
a commit between the state read and the identity read; failure injected
after an identity mutation before commit.
Required faults and enabling state: A large identity history with a small
incoming window; injected failure after the delete, between two upserts, and
after the upserts; a CAS-losing commit; an oversized meta; a delta that
writes and deletes one mid; descent and recomp reset.
Confidence: high -
[evidence](evidence/fa-n12-identity-observations-survive-window-loss.md).
Read `lookup_block_identity_rows` and `apply_block_identity_delta`
(`crates/memory-store/src/lib.rs:4885-5001`), `commit_transform`
(`:10918`, delta at `:11204-11206`), `load_transform_snapshot_with_hook`
(`:8814-8859`), descent's copy (`:13033-13042`), reset
(`delete_block_identities` `:5003-5005`, called at `:13400`), and
`WindowIdentities` (`crates/daemon/src/transform.rs:5404-5439`) at
`0ff62b29a`.
Existing check: `crates/memory-store/src/lib.rs:23944`
`requested_identity_reads_do_not_grow_with_the_identity_table`; `:33609`
`block_identity_deltas_keep_omitted_rows_and_scan_only_the_rows_they_write`;
`:33695` `a_rejected_commit_writes_no_identity_row`; `:33881`
`a_refused_commit_writes_no_identity_row`; `:33727`
`a_failure_after_each_identity_mutation_rolls_the_whole_commit_back`;
`:33921` `a_delta_that_writes_and_deletes_one_mid_is_refused`; `:34101`
`identity_histories_match_a_per_session_reference_map`; `:21931`
`transform_snapshot_resists_commit_between_state_and_overlay_reads`;
`:34198` `descent_copies_block_identities_and_recomp_reset_clears_them`;
`:34049` `descent_copies_identity_rows_without_their_scan_owner`; `:33950`
`receipt_retirement_reads_at_most_one_row_beyond_the_released_ones`;
`:26001` `publish_rejects_a_selected_message_whose_identity_row_is_gone`;
`crates/daemon/src/transform.rs:14685`
`a_completed_tail_that_turns_provisional_is_removed_and_re_adopted_exactly`;
`:14683` `mid_turn_tail_stays_provisional_and_re_adopts_completed_tail`;
`:20472`
`a_window_that_drops_a_selected_message_fences_the_publication_out_and_keeps_its_rows`.
All #905.
Impact: High. Deleted or loser-written identities weaken publication fencing
and transform validation.
Open questions:
- #905's test review lists follow-ups not taken: vary core and metadata in
  the rollback test and compare receipts; compare the source's
  `(mid, scan_version)` pairs across descent; exact-vector oracles in the
  meta-bound and revision 3 tests. Are these tracked? (needs human input)

### fa-n13-selected-identities-have-a-byte-budget

Type: safety
Reachability: explicit-config-only - firing assembly runs only on a session
whose stored authority is Eidnara, and Eidnara folds only with an admitted,
non-empty summarizer chain (`DaemonConfig::eidnara_folds`,
`crates/daemon/src/config.rs:181-185` at `0ff62b29a`); the default chain is empty
(`:142` there).
Status: active
Exercised: yes - #859 PR C's recorded run at `0ff62b29a` (workspace tests,
6,156 passed) ran
`an_over_budget_history_reserves_and_publishes_the_longest_fitting_prefix`:
800 alternating user and assistant messages, each mid carrying 100 control
characters, go through a real transform, so the stored identities are the
ones the pass derives. The test computes the longest fitting prefix of whole
blocks from those stored identities with the shared prefix oracle, requires
it to stop before the last block, and asserts the reservation commits
(`AwaitingProducer`, `firing_seq` 1) with exactly that selection, the chunk
range `1..=end`, the fingerprint of an unbudgeted build of that range, and a
prompt that ends at `end`; after the producer returns it asserts one
published history segment over `1..=end`, an Idle state, and one published
firing. The same run ran the three assembler oracle tests at budget - 1,
exact, and + 1 (`an_over_budget_selection_stops_at_the_longest_prefix_of_whole_blocks`,
`an_indivisible_first_block_over_the_identity_budget_no_fires`,
`escaped_and_unicode_mids_are_charged_as_they_serialize`), the 64-case
`a_generated_history_fires_the_longest_whole_block_prefix_within_the_identity_budget`
proptest over generated roles, escaped mid prefixes, and identity sizes, and
`an_indivisible_block_over_the_identity_budget_no_fires_and_reserves_nothing`
(4,000 escaped mids through a real transform, no producer start, durable
firing state Idle with no selection; since a run is split, its block is one
message of 3,000 text blocks). The fixed-case oracle tests use
directly constructed 30,000-character fingerprints
(`crates/daemon/src/history_summarizer_chunk.rs:1776-1782`), a synthetic
stress state; the handler tests do not.
Guarantee: Every admitted firing fits a fixed serialized-byte identity budget
including mids, escaping, structure, and all block identities; admission and
the exact bounded selection commit atomically.
Check: `always-or-unreached` - for every `Fire` outcome,
`serde_json::to_vec(&selected_range_identities).len()` is at most
`SELECTED_IDENTITY_BUDGET_BYTES` (262,144); the chunk is the maximal
contiguous prefix of whole blocks that both the token check and the identity
check admit, a block being one message, or a tool call through its result,
with the messages without text ahead of it (a run of one side is split
between them, and the chunk never ends on a host summary message), with the
token check's exceptions for the first block and for the first one behind a
host summary message; where the head's end leaves that prefix on a host
summary message, assembly builds once more to the nearest message a segment
can end on, and
`flush_current_block` evaluates the token limit before identity admission
(`crates/daemon/src/history_summarizer_chunk.rs#flush_current_block`); when the token
check admits the full candidate, the identity check selects its longest
prefix whose serialized selection fits; the chunk's text and fingerprint
equal an unbudgeted build of that prefix; a first block
whose selection alone exceeds the budget returns `IdentityBudget` and leaves
the durable firing state Idle, `firing_seq` unchanged, and the selection
empty. `always-or-unreached` because assembly never runs without an Eidnara
authority. Falsifier: the identity vector is truncated while the chunk keeps
the larger interval, or an indivisible refusal leaves a reservation.
Fault/timing angle: Tiny rendered messages with large identity vectors; mids
whose JSON escaping multiplies their length; the placeholder rebuild after
repeated chunk failures (`history_summarizer_chunk.rs:981-997`).
Required faults and enabling state: A non-empty chain and an eligible range;
one shrinkable selection; one indivisible oversized first block; selections
at budget - 1, exact, and + 1; escaped and Unicode mids; a shrunk chunk
carried through reservation and publication.
Confidence: high -
[evidence](evidence/fa-n13-selected-identities-have-a-byte-budget.md). The
budget constant (`crates/daemon/src/history_summarizer_chunk.rs:97`), the
per-entry charge from `"[]"` with separators (`:119-150`), the charge inside
`flush_current_block` after the token check (`:386-395`), the first-block
refusal (`:139-142`), the `IdentityBudget` return before any prompt work
(`:999-1006`), and the reservation handing the assembled selection to `fire`
(`crates/daemon/src/history_summarizer.rs:1914-1922`) were read at
`0ff62b29a`. Reattachment reuses the stored selection and rebuilds only text
(`crates/daemon/src/lib.rs:5084-5096`), so it never re-selects.
Existing check: `crates/daemon/src/history_summarizer_chunk.rs:1960`
`an_over_budget_selection_stops_at_the_longest_prefix_of_whole_blocks`;
`:1981` `an_indivisible_first_block_over_the_identity_budget_no_fires`;
`:1995` `escaped_and_unicode_mids_are_charged_as_they_serialize`; `:2169`
`a_generated_history_fires_the_longest_whole_block_prefix_within_the_identity_budget`
(#859 PR C); all four run through `BudgetCase::assert_matches_oracle`
(`:1887`), which also asserts the store reserves nothing (`:1875-1883`), and
compare with the shared `identity_prefix_oracle` (`:1369-1376`);
`crates/daemon/src/lib.rs:37436`
`an_indivisible_block_over_the_identity_budget_no_fires_and_reserves_nothing`;
`:36318` `an_over_budget_history_reserves_and_publishes_the_longest_fitting_prefix`
(#859 PR C).
Impact: High. An over-budget selection pushes the record toward the 512 KiB
durable-text guard and a repeated refused commit; truncating only the
identities would weaken the publication fence.
Open questions:
- Does any test reserve and publish a shrunk chunk with its exact selection?
  Resolved: yes, since #859 PR C,
  `an_over_budget_history_reserves_and_publishes_the_longest_fitting_prefix`
  (`crates/daemon/src/lib.rs:37464`).

### fa-n14-module-meta-is-message-independent

Type: safety
Reachability: default-production - every accepted transform commit shapes
and serializes `ModuleMeta` and passes it through the durable-text guard
(`crates/memory-store/src/lib.rs:11069-11076`, `:429`), under either
authority.
Status: active
Exercised: yes - #859 PR C's recorded run at `0ff62b29a` (6,156 passed) ran
`composition_witness_a_meta_with_every_field_near_its_bound_commits_and_reloads_within_the_total`.
It builds one `ModuleMeta` with every field near its recorded bound
(`worst_case_module_meta`): free text of `\u0001` characters that escape to
six bytes each, every collection full, integers at their extremes, the
worst-case summarizer state, the worst-case synthetic task-list pair, and a
selection of 262,014 serialized bytes, within 256 bytes of the 262,144-byte
budget. `last_recut` and `pending_rewrite_last_failure` each carry 1,008
bytes of secret-bearing text, near their 1,024-byte bound. It commits that record with its identity delta through the
store, then asserts each stored field is within its recorded bound, the
stored selection within the budget, the whole record within the recorded
total plus the budget and under 512 KiB, the row length equal to the stored
text, and the reload equal to the committed record except the two shaped
fields, which reload redacted within their bounds. At `e02b22383`, before
the render identity allowance grew, the commit reported 371,060 stored
bytes against 115,457 recorded plus the budget. The record is
a synthetic stress state: no pass produces every field at its bound at once.
The same run ran the `(N, W)` matrix
`module_meta_size_is_independent_of_message_count_and_window_size` (`(1k,
300)`, `(20k, 300)`, `(20k, 5,000)` under both authorities, with and
without an active firing, every commit accepted, metadata equal within 1%
after digit-width normalization, guard not reached, and negative controls
that must fail, including a string that grows only in escaping cost);
`every_metadata_field_has_a_recorded_bound_within_the_headroom` (every
`ModuleMeta` field listed by exhaustive destructuring, each with a finite
bound, the sum under 128 KiB, and the sum plus the selection budget at most
384 KiB, and 129 and 385 KiB since the member `carried_message`); `every_history_summarizer_field_has_an_enforced_bound`; the
per-field cap tests at the bound and one past it; the store-shaping tests
`a_secret_bearing_summarizer_detail_is_stored_within_its_bound_with_its_detection_recorded`,
`a_committed_last_recut_is_stored_within_its_bound`, and
`a_revert_keeps_last_recut_within_its_bound_when_a_surviving_id_is_long`;
the stored-form state-sync test
`state_sync_refuses_values_whose_stored_form_passes_their_bound`; and the
caller-side pair tests
`a_replacement_pair_over_its_bound_after_redaction_clears_the_persisted_pair`
and `a_replacement_pair_near_its_bound_persists_and_reloads_within_it`. The
run also ran
`a_render_identity_from_five_escaped_inputs_at_their_bound_fits_its_allowance`,
which sends a real transform pass with all five request inputs (render
config, provider, model, system prompt hash, upgrade state) at 256 `\u0001`
characters and asserts the stored `last_render_config` holds all 1,280 of
them, adds at most 512 framing bytes, and serializes within its recorded
bound. The #859 PR C description records, for each new test, the
negative control that makes it fail with its target broken.
#859 PR B's run at `b45416ac0` (6,131 passed) ran
`covered_systems_grow_in_m0_while_the_stored_meta_stays_fixed`. In the
matrix, active-firing cells seed summarizer state and then load the
selection from the first 100 window mids' identity rows (`:1216-1242`); the
final assertion requires the Eidnara cell to retain 100 selected identities
and the native cell zero, since native passes write no identity rows
(`:1260-1272`). The native active-firing cell is also a synthetic stress
state: an active summarizer under native authority is a state native passes
do not produce (`:1305-1306`).
Guarantee: Admitted metadata has a fixed serialized bound independent of N
and W, below the 512 KiB guard; every field is scalar or independently
byte-capped.
Check: `always` - at durable-write admission, the serialized `meta` of every
accepted commit stays under the sum of recorded field bounds (under 129 KiB)
plus the 256 KiB selected-identity budget, at most 385 KiB and below
524,288 bytes; covered system messages are rows of `covered_system_messages`
outside `meta`. The `(N, W)` matrix detects regressions but does not prove
the bound. `always` because every commit writes the record. Falsifier:
metadata grows with N or W, or a field's serialized value exceeds the bound
the table charges for it.
Fault/timing angle: Long native sessions; stalled folding; an active
oversized selection; many distinct covered system messages; state-sync,
plugin-supplied, or producer-supplied values at their caps; text that
escaping or redaction lengthens.
Required faults and enabling state: The `(N, W)` matrix under both
authorities and firing states; a restored growing field as a negative
control; each capped field at its cap and one past it, including secrets
whose placeholders lengthen a value at its bound; many folds with distinct
system messages; a state sync at 512 legacy segments and one past; one
commit with every field near its bound and a near-budget selection.
Confidence: high -
[evidence](evidence/fa-n14-module-meta-is-message-independent.md). Read at
`0ff62b29a`: the matrix (`crates/daemon/src/transform_meta_bound.rs:1163-1270`,
`:1273`); the bound table `recorded_metadata_bounds` (`:610-729`), which
charges `history_summarizer` at `history_summarizer_bound()` (`:273-483`,
inventory macro `:242-249`, `ModuleMeta` destructured at `:637`),
`legacy_history_segment_seqs` at 512 sequences (`:624`, `:675`),
`last_recut` and `pending_rewrite_last_failure` at their 1,024-byte bounds
(`:652`, `:661`), `last_render_config` at the five request inputs plus
`RENDER_IDENTITY_FRAMING_BYTES` = 512 (`:640`, `:754`), and
`pending_rewrite` as an exact inventory of `PendingRewriteState`
(`:653-658`), and `archive_fold_seq` as an integer (`:674`); inside the
summarizer inventory, `withdrawn_selected_mid` at the escaped size of a mid
at its 128-byte ingress bound (`:476`) and `last_abandon` as an exact
inventory of `HistorySummarizerAbandon` (`:477-481`); both sums
(`:734-743`); the worst-case
summarizer (`:485-595`); the composite witness (`worst_case_module_meta`
`:822-975`, test `:978-1072`). Store-owned shaping: `commit_transform`
passes the record through `shape_stored_meta` before serializing it
(`crates/memory-store/src/lib.rs:11069`; `:6131-6204`), which scans
`last_failure`, `last_no_fire`, every `NoFire` detail,
`pending_rewrite_last_failure`, and `last_recut` with `write.content` when a value is over its bound or a
redactor would change it, so the field's receipt records any detection, and
keeps `redacted_prefix_within_serialized_bytes` of the result
(`shaped_meta_text`). That prefix is within the bound and both the durable
and the transaction redactors leave it unchanged; a prefix a redactor would
change is cut back to the start of that redactor's earliest finding in it
(`earliest_finding`), so each scan removes a whole finding and the record
keeps its bound when state sync re-prepares it with the transaction
redactor. The daemon's `bounded_detail`
(`crates/daemon/src/history_summarizer.rs`) caps a summarizer detail at
`MAX_RAW_SUMMARIZER_DETAIL_BYTES`, 64 KiB of raw text, so a credential near
the 512-byte bound reaches the store's scan whole and is redacted before the
cut (`a_credential_that_crosses_the_detail_bound_is_redacted_whole`).
`NoFire::new` (`crates/memory-store/src/summarizer_timeline.rs:94-95`) and
`pending_rewrite_detail` (`crates/daemon/src/transform.rs:6841-6858`) keep a
raw prefix; `record_no_fire` compares the stored form
(`crates/daemon/src/lib.rs:5915-5919`).
`MAX_PENDING_REWRITE_DETAIL_BYTES` and `MAX_LAST_RECUT_BYTES` (1,024 each)
live in the store (`crates/memory-store/src/lib.rs:6104`, `:6106`), and the
descent, reset, and revert-truncation writers cut `last_recut` to the stable
prefix (`:12778-12784`, `:13360-13371`, `:13577-13582`).
`MAX_SUMMARIZER_DETAIL_BYTES` is at `:6046-6048`, re-exported by the daemon.
The task-list setter and bust capture accept a state only when its raw and
its redacted form both meet both task-list bounds (`todo_state_within_bounds`;
`set_todo_state` `:10396-10398`; `crates/daemon/src/injection.rs:223-231`);
the synthetic pair is frozen only when `SyntheticTodo::admitted` holds: its
stored form fits 24 KiB under the longest serialized anchor, and
`injection_pending_after_capture` applies the same decision, so a refused
pair leaves no injection pending (`synthetic_todo_pair_within_bounds`,
`crates/memory-store/src/lib.rs:6212-6217`, measured by `stored_json_len`,
the longer of the durable and transaction scans, `:6220-6225`;
`crates/daemon/src/transform.rs:6986-6989`). State sync checks the seeded
pair and acknowledged watermarks with `stored_json_len`
(`crates/memory-store/src/lib.rs:6385-6389`, `:6466-6470`), beside the
caps (`:5998-6002`, `:6206-6208`, `:6229`) and their check after redaction
(`:6485`, `:6489-6535`); the legacy count refusal (`:11594-11606`). The
summarizer state stores a SHA-256 chunk fingerprint and model-chain digest
(`crates/daemon/src/history_summarizer.rs:166-179`) and refuses a harness or
run id over 128 serialized bytes and keeps a 48-byte session slug
(`:1617-1625`, `:1630-1633`, `:1843-1852`, `:1905-1915`); the reservation
identity refusal (`crates/memory-store/src/lib.rs:668-690`,
`:13883-13889`); the covered-system rows
(`crates/memory-store/baseline.sql:40-58`, delta applied in the commit at
`crates/memory-store/src/lib.rs:11207-11214`, read with the snapshot at
`:8860`, removed by reset at `:13401`, and absent from a descent target at
`:13034-13036`); the request-identity bound
(`crates/daemon/src/transform.rs:149`, `:2236-2241`), the hint deferral cap
(`:148`, `:4228-4232`), and the mid bound (`crates/daemon/src/wire.rs:213`,
`:285-290`). The store's
`abandon_history_summarizer_run_if_matching_with_publish_failure`
(`crates/memory-store/src/lib.rs:13736`) redacts its caller's detail and
keeps the stable prefix within `MAX_SUMMARIZER_DETAIL_BYTES`
(`:13750-13757`, stored at `:13803-13805`). Its daemon callers pass uncut
`publish rejected: {reason}` and `memory_reviewer handoff failed: {error}`
details (`crates/daemon/src/history_summarizer.rs:737-743`, `:756-762`,
`:773-779`, `:794-806`, `:2655-2662`), and a fence reason can quote a
128-byte control-character mid (`crates/memory-store/src/lib.rs:14200-14204`),
so the store-side cut keeps that path within the 514 bytes the inventory
charges.
Existing check: `crates/daemon/src/transform_meta_bound.rs:1273`
`module_meta_size_is_independent_of_message_count_and_window_size`; `:978`
`composition_witness_a_meta_with_every_field_near_its_bound_commits_and_reloads_within_the_total`
(#859 PR C, `e02b22383`); `:1342`
`a_render_identity_from_five_escaped_inputs_at_their_bound_fits_its_allowance`
(#859 PR C, `78fc312db`); `:732`
`every_metadata_field_has_a_recorded_bound_within_the_headroom`; `:588`
`every_history_summarizer_field_has_an_enforced_bound`; `:1371`
`request_identity_strings_over_their_bound_are_refused_before_any_read`;
`:91` `a_hundred_thousand_message_session_commits_a_three_hundred_message_window`;
`crates/daemon/src/transform.rs:26445`
`covered_systems_grow_in_m0_while_the_stored_meta_stays_fixed` (#859 PR B);
`:21651` `a_replacement_pair_over_its_bound_after_redaction_clears_the_persisted_pair`
and `:21687` `a_replacement_pair_near_its_bound_persists_and_reloads_within_it`
(#859 PR C);
`crates/memory-store/tests/production_redaction.rs:968`
`a_secret_bearing_summarizer_detail_is_stored_within_its_bound_with_its_detection_recorded`
(#859 PR C);
`crates/memory-store/src/lib.rs:24425`
`state_sync_refuses_anchors_and_watermarks_over_their_bounds` (with the todo
serialized-length cap, #859 PR C); `:24695`
`state_sync_refuses_values_whose_redacted_form_passes_their_bound` and
`:25100` `state_sync_refuses_a_result_over_the_legacy_segment_cap` (#859 PR
B); `:24819` `a_redacted_detail_cut_keeps_its_length_through_another_redaction`,
`:24852` `a_committed_last_recut_is_stored_within_its_bound`, `:24872`
`a_revert_keeps_last_recut_within_its_bound_when_a_surviving_id_is_long`,
`:24912` `state_sync_refuses_values_whose_stored_form_passes_their_bound`,
`:25007`
`an_abandon_keeps_a_secret_bearing_detail_within_its_bound_after_redaction`,
`:25047` `set_todo_state_refuses_a_state_whose_redacted_form_passes_its_bound`,
and `:25850` `an_abandon_keeps_a_failure_detail_within_its_serialized_bound`
(#859 PR C); `:26840`
`a_reservation_identity_over_its_serialized_bound_is_refused_before_any_write`
(#859 PR C); `:34298`
`covered_system_rows_round_trip_in_ordinal_order_and_retire_their_receipts`,
`:34473` `covered_system_content_is_stored_as_the_meta_scan_redacts_it`,
`:34509` `reset_and_delete_remove_covered_system_rows_and_their_receipts`,
and `:34539` `descent_leaves_the_target_without_covered_system_rows` (#859
PR B); `crates/daemon/src/history_summarizer.rs:4313`
`a_producer_start_failure_records_a_bounded_detail`, `:4345`
`a_secret_bearing_start_failure_stays_within_its_bound_once_stored`, `:4419`
`a_run_id_over_the_producer_identity_bound_is_a_start_failure`, `:4455`
`a_harness_over_the_producer_identity_bound_writes_nothing`, `:6395`
`a_producer_session_id_keeps_a_bounded_slug`, `:6356`
`chunk_fingerprint_uses_id_kind_and_byte_length`, and `:2730`
`chunk_failures_count_per_chunk_and_ignore_provider_errors` (#859 PR C);
`crates/memory-store/src/summarizer_timeline.rs:490`
`a_detail_is_cut_by_its_serialized_length` (#859 PR C);
`crates/daemon/src/injection.rs:807`
`a_captured_state_whose_redacted_form_passes_its_bound_reads_as_an_empty_list`
and `:842` `a_synthetic_pair_over_its_bound_after_redaction_is_refused`
(#859 PR C);
`crates/daemon/src/wire.rs:967` `empty_and_reserved_message_ids_are_rejected`
(mid length at `:986-996`);
`crates/daemon/tests/eval_surface_ledger.rs:533`
`a_new_hint_is_skipped_while_every_deferral_slot_is_taken`;
`crates/daemon/src/fold_authority_handler_tests.rs:645`
`native_metadata_does_not_grow_with_the_message_count`.
Impact: High. A record that grows with the session crosses the guard, and
every later pass fails its commit.
Open questions:
- Resolved: does any test compose every capped field near its cap with a
  full selection and commit it? Yes, since `e02b22383` (#859 PR C):
  `composition_witness_a_meta_with_every_field_near_its_bound_commits_and_reloads_within_the_total`
  (`crates/daemon/src/transform_meta_bound.rs:978`). The record is a
  synthetic stress state.
- Resolved: the store's abandon path wrote `last_failure` without the
  512-byte cut before `6267f66d4`. `6267f66d4` (#859 PR C) cuts it in the store,
  so every caller meets the bound, and
  `an_abandon_keeps_a_failure_detail_within_its_serialized_bound`
  (`crates/memory-store/src/lib.rs:25850`) witnesses it.
- Resolved: a design review found that a value meeting its bound on input
  could pass it once redaction replaced a secret with a longer placeholder,
  for summarizer failure and no-fire details, the task-list setter, and the
  synthetic task-list pair. `6fc85742f` (#859 PR C) checked the redacted
  forms of all three; the next item records how `186f3c076` completed it.
  Each case has a secret-bearing test at its bound, listed above.
- Resolved: the bounds of `6fc85742f` held under the durable redactor only,
  and a daemon-side cut kept the redacted text, so the store's scan found no
  secret to record. `186f3c076` (#859 PR C) moves final shaping into the
  store, keeps prefixes stable under both redactors, bounds `last_recut` at
  1,024 bytes, and checks the seeded pair and acknowledged watermarks in
  their stored form; `e02b22383` adds the composite and caller-side pair
  witnesses.
- Resolved: a design review found that the recorded `last_render_config`
  bound, four request inputs plus 256 bytes, undercounted the render
  identity, which carries all five request inputs and its framing.
  `78fc312db` (#859 PR C) charges five inputs plus 512 framing bytes,
  updates the composite fixture to match, and adds
  `a_render_identity_from_five_escaped_inputs_at_their_bound_fits_its_allowance`,
  which measures the identity a real pass stores.
- A row written before #859 PR B holds its covered system list inside
  `meta`. `ModuleMeta` at HEAD has no such field and no migration copies the
  list into rows, so the first load drops it and m0 stops rendering those
  instructions until the systems are covered again. Is that accepted for
  existing sessions? (needs human input)
- Resolved: the owner decided the two content-bounded fields of #859 PR A.
  #859 PR B moved covered system messages out of `meta` into
  `covered_system_messages` rows and capped legacy history segments at 512
  per session (`MAX_LEGACY_HISTORY_SEGMENTS`), and #859 PR C replaced the
  declared 12 KiB summarizer allowance with an enforced, inventoried bound.
  The bound table has no `Unbounded` or `Configured` entry.

## Knowledge delivery records (#1060)

Specification [#1060](https://github.com/ahrav/eidnara/issues/1060) decouples
knowledge delivery from compaction. Its Property Catalog section A carries the
existing-behavior records KD-E01 to KD-E04, and section B the obligations
KD-P01 to KD-P12. Tickets #1061 to #1064 carry the code and the witnesses in
the stacked PRs #1068, #1069, #1070, and #1071; this part records them. Every
`file:line` in these records is verified at `07ea883b5`, the head of #1071,
which holds all four PRs. KD-E05, which succeeds KD-E02 after #1565, is
verified at the head of the change that adds it, and its record says so; the
tests that #2277 adds to it are cited by name. KD-P13 is #1993's, which holds the
block on the folding path too, and cites names alone. Ticket
decomposition settled three of the specification's open questions with the
owner's approval on 2026-10-21:

- OQ-1: Pi evaluates "Eidnara folds" for the window-sizing hook from the
  session's resolved project configuration on every run (#1062).
- OQ-2: option (a). For OpenCode, "no host message omitted" replaces "the
  array stays as it was" after a prior successful native pass; the existing
  fail-open path publishes the retained output and the new tail (#1063).
- OQ-3: a Pi project switch mid-session, a project file breaking
  mid-process, and a resumed session with applied `eidnara` authority in a
  now-unresolved project join the deferred boundary beside the user-tier
  configuration edit (#1062).

### kd-e01-pi-repeat-byte-identity

Type: safety
Reachability: default-production - since #1069 a compaction-off Pi session
submits a pass on every `context` event
(`packages/pi-plugin/src/index.ts:574-620`), and an empty chain, the default,
binds native authority; before #1069 the shipped Pi transform ran only with a
configured chain.
Status: active
Exercised: yes - #1068 (head `f04c54e4d`, `cargo nextest run --profile ci -p
daemon --lib`, 1,871 passed):
`a_repeated_native_pi_window_reconstructs_identical_rows` repeats a
closed-role Pi window under a native binding with a live chain; each repeat
serializes identical rows, takes a fresh output revision, and is served by
one whole `keep(source: previous)`; `committed` equals whether metadata or
the row version changed, is `false` on the unchanged arms and `true` on a new
usage reading; a repeat with no retained output falls back to
`keep(source: input)`.
Guarantee: Stable additive inputs and render state reconstruct identical Pi
rows across repeats.
Check: `always` - per repeat, the serialized reconstructed rows equal the
first pass's, the output revision is fresh, the recipe keeps the retained
output only when the offered revision and the revert epoch match
(`crates/daemon/src/lib.rs:2583-2590`, `:9765-9772`), and `committed: false`
holds only when metadata is unchanged. `always` because every repeat must
reconstruct the same rows.
Fault/timing angle: A repeat beside a render change or a lost retained
output.
Required faults and enabling state: Two accepted passes; stable clock,
usage, notes, configuration, and memory; a retained output; a repeat whose
usage changes; a repeat whose retained output is gone.
Confidence: high - [evidence](evidence/kd-e01-pi-repeat-byte-identity.md).
The retained-output selection and the per-response revision allocation
(`crates/daemon/src/edit_recipe.rs:102`) were read at `07ea883b5`.
Existing check: `crates/daemon/src/pi_native_serving_tests.rs:778`
`a_repeated_native_pi_window_reconstructs_identical_rows` (#1068);
`:241` `identical_pi_passes_re_encode_identical_rows` (folding binding).
Impact: Medium. A changed repeat breaks the provider's prompt cache.
Open questions: None.

### kd-e02-native-memory-epoch-hard

Type: safety
Reachability: default-production - a native session takes the additive
path (`crates/daemon/src/transform.rs:3341-3342`), and every project with a
canonical memory row reaches the rendered-row revision read
(`transform.rs:2898-2910`).
Status: invalidated
Invalidated: #1565 keeps a native `pi` or `opencode-aisdk` m0 across a
project-memory epoch while the pass's read still serves m0's inventory, and
the change that adds KD-E05 proves that hold from the pass's own read by the
digest of each line. KD-E05 states the hold and the causes that still take
the HARD. Every profile other than `pi` and `opencode-aisdk` keeps this record's
HARD. The witnesses below are historical: they ran
at `07ea883b5`, and the test they name is now
`a_canonical_memory_write_keeps_native_pi_m0_and_a_retirement_or_hide_rebuilds_it`,
which asserts the hold.
Exercised: yes - historical, at `07ea883b5`: #1068:
`a_canonical_memory_write_rerenders_native_pi_m0_as_hard`
makes a real kernel `commit_verified_memory` write between two Pi passes
under a native binding; the next pass is HARD with `materialize_reason`
`project_memory_epoch`, inserts one new m0 and keeps m1 and every submitted
row from the retained output, holds one `<project-memory>` block, and
carries the memory line once in the whole request; a state-sync epoch bump
then sets `project_memory_epoch_pending` and the next pass clears it; the
pass after that is a `SOFT+` whole keep with `committed: false`. #1071's
`pi-rust-delivery` shows the same delivery end to end.
Guarantee: At baseline the first accepted additive pass that observes
changed injectable memory rebuilds m0 as HARD.
Check: `always` - baseline clause, not checked on an additive `pi` or
`opencode-aisdk` pass at HEAD:
after a changed rendered-row digest or a pending epoch,
the pass is HARD, m0 holds the new memory exactly once, ingress rows are
unchanged, the pending flag is cleared (`transform.rs:3108`), and
`materialize_reason` is `project_memory_epoch` absent a higher-priority
cause (first render, legacy migration, epoch change, idle TTL;
`transform.rs:3205-3218`). `always` because every such pass must rebuild.
Fault/timing angle: A canonical commit before versus after the pass's pinned
read; a commit after the read belongs to a later pass.
Required faults and enabling state: An initialized native session; an
admitted, verified, budget-fitting positive-category memory row; a changed
rendered digest; a state-sync epoch bump.
Confidence: high - [evidence](evidence/kd-e02-native-memory-epoch-hard.md).
The pending flag is set only by state sync
(`crates/memory-store/src/lib.rs:12330-12332`); a kernel write reaches the
pass through the rendered-row revision, which the witness asserts changes.
Existing check: historical, at `07ea883b5`:
`crates/daemon/src/pi_native_serving_tests.rs:843`
`a_canonical_memory_write_rerenders_native_pi_m0_as_hard` (#1068);
`packages/e2e-tests/tests/pi-rust-delivery.test.ts:109` (#1071); folding
counterparts `crates/daemon/src/transform.rs:13958`
`project_memory_revision_change_requests_a_hard_fold` and
`crates/daemon/src/transform/must_not_wait.rs:280`
`a_project_memory_revision_is_a_hard_member_too`.
Impact: High. A stale m0 withholds a memory the user just created.
Open questions: None.

### kd-e03-native-cold-import-prefix-omission

Type: safety
Reachability: test-only - at `07ea883b5` the baseline shape needs a
consumer that supplies the sizing hook under native authority and publishes
the narrowed result; since #1069 (Pi) and #1070 (OpenCode) the adapters
supply the hook only while the configuration lets Eidnara fold, and a cold
suffix the daemon answers under native authority is declined before
publication
(`packages/opencode-plugin/src/hooks/context/transform-session-client.ts:1673-1680`).
The replacement oracle runs in default production: an empty chain binds
native authority and every cold native pass reaches `coldHead`.
Status: invalidated
Invalidated: #1069 supplies Pi's `measure` only when the session's project
lets Eidnara fold (`packages/pi-plugin/src/index.ts:820`, `:853-857`,
`packages/pi-plugin/src/transform/pi-transform.ts:282-289`); #1070 supplies
OpenCode's only when `compactionOff` is not `true`
(`packages/opencode-plugin/src/hooks/context/opencode-transform-adapter.ts:397`).
Without the hook, `coldHead` clears any head an earlier folding pass pinned
and returns `undefined`, so the client submits the whole array
(`packages/opencode-plugin/src/hooks/context/transform-session-client.ts:860-873`;
#1070's "sends the whole array and drops a pinned head for a source without
a cold import", `transform-session-client.test.ts:894`, and #1069's
"submits and publishes the whole array once the project withdraws fold
authority after a pinned cold pass", `pi-transform.test.ts:507`).
Exercised: yes - the invalidation is witnessed at the adapter harnesses:
#1069's "submits the whole array past half the cap while the project
withdraws fold authority" (401 single-block rows, with and without a leading
compaction summary) and #1070's "submits and publishes the whole array past
half the cap under native authority", which checks `output.slice(2) == H` by
object identity.
Guarantee: At baseline a successful native cold publication contains m0,
m1, the lead slots, and the suffix from the head, omitting the rows between
lead and head.
Check: `always` - baseline clause, not checked at HEAD: publication equals
`[m0, m1, ...H[:lead], ...H[head:]]`. Replacement: for every accepted native
pass, `output.slice(2)` equals the host array `H`; since D78 of
`docs/DECISIONS.md` also for one whose window ended at the cap.
Fault/timing angle: A cold session crosses the half-cap threshold.
Required faults and enabling state: No anchor; a host above 400 CK blocks
or 16 MiB; an accepted additive response and publication; for the pin arm,
a folding cold pass before the configuration withdraws fold authority.
Confidence: high -
[evidence](evidence/kd-e03-native-cold-import-prefix-omission.md). The
reverted-adapter controls in #1069 and #1070 fail the replacement oracle.
Existing check: `packages/pi-plugin/src/transform/pi-delivery.test.ts:341`;
`packages/pi-plugin/src/transform/pi-transform.test.ts:507`;
`packages/opencode-plugin/src/hooks/context/rust-mode-window.test.ts:1417`;
`packages/opencode-plugin/src/hooks/context/transform-session-client.test.ts:894`.
Impact: High at baseline: an applied pass silently dropped host history.
Open questions: None.

### kd-e04-pi-tool-present-reflects-registration

Type: safety
Reachability: default-production - every Pi pass now carries the field, in
compaction-off mode too (`packages/pi-plugin/src/index.ts:867`).
Status: active
Exercised: yes - #1069 (head `6d527babf`, `bun run check:repo`): the
capability matrix in `pi-pass-inputs.test.ts` covers all four registration
pairs, and "serves m0, m1, then every Pi message on each context event"
asserts `tool_present: false` and `todo_tool_present: true` on integrated
compaction-off passes after registration. Beyond #1069: "reads %s" in
`tools/index.test.ts` covers the registry, and "reports the tools a tool list of
Pi's keeps" in `pi-delivery.test.ts` runs a session with such a list. "streams
and saves a folding session's answer %s" there holds the answer to the same
value, "asks the registry for each attempt of a pass and goes by the last one sent"
fills the registry between two attempts, and
`a_folding_session_without_the_reduce_tool_renders_no_advice_to_reduce`
in `crates/daemon/src/transform.rs` holds the daemon's output to it.
Guarantee: Each main-runtime Pi pass reports the reduce and todowrite
capabilities that the process registered and that Pi's registry holds. Where Pi
lists no tool, the pass reports what the process registered. Each attempt of a
pass asks the registry anew. An answer loses its tags only where the last request
of its pass sent `tool_present: true` and was served under fold authority; any
other streams and saves as written.
What the registry holds in Pi 1.10.0: every registered tool, unless a list says
otherwise. `--exclude-tools` takes out what it matches, by name or pattern.
`--tools` as an allowlist keeps what it matches, by name or pattern, and every MCP
tool as well, unless one of its entries begins with `mcp__`. `--no-tools` by itself is
an empty allowlist, which keeps no tool, MCP or other. A `--tools` list of `+name` and
`-name` entries alone changes the active tools and leaves the registry whole; only
together with `--no-tools` is its outcome an allowlist. Under a list of MCP tools
alone the registry is empty until their server connects.
What `false` changes in the daemon: it serves no mark, no advice to reduce, and no
marker for a gap in time ahead of a user message, stored ones included. The newest
`protected_tags` marks no longer keep their blocks from a reduction; the other
protections stay, and so do the dates in history headings. A pass whose
`tool_present` differs from the one before makes the daemon rebuild the front of the
request once. A changed `todo_tool_present` starts no rebuild.
Check: `always` - captured `tool_present` equals whether `eidnara_reduce` is
registered in the process (`!compactionOff`,
`packages/pi-plugin/src/index.ts:527`, `:867`; since #2431 `!reduceOff` in
`packages/pi-plugin/src/index.ts#startPiEidnaraRuntime`: `compaction.edits`
set to `true` keeps the tool registered) and in Pi's registry
(`hostKeepsTool`, `packages/pi-plugin/src/tools/index.ts:117-123`), and
`todo_tool_present` equals the same of todowrite
(`packages/pi-plugin/src/index.ts:868`), compared with the registration set,
not with recomputed configuration. A host that lists no tool counts as keeping
both, and a switch of the active tools changes neither. The session counts as
tagged by the value the last request sent
(`packages/pi-plugin/src/index.ts:884-885`). `always` because every pass carries
both fields.
Fault/timing angle: Registration and per-project configuration diverge.
Required faults and enabling state: A compaction-on pass; an off-mode
field-builder case; an integrated off-mode pass after registration.
Confidence: high -
[evidence](evidence/kd-e04-pi-tool-present-reflects-registration.md). Before
#1069 the field was hardcoded `true`.
Existing check: `packages/pi-plugin/src/transform/pi-pass-inputs.test.ts:100`;
`packages/pi-plugin/src/transform/pi-delivery.test.ts:184`, `:236`;
`packages/pi-plugin/src/tools/index.test.ts:19` (the registration set).
Impact: Medium. A `true` for an unregistered tool requests a tagging surface
whose tags the off-mode strip leaves in place.
Open questions: None.

### kd-e05-native-memory-epoch-hold

Type: safety
Reachability: default-production - a session under native fold authority takes
the additive path (`crates/daemon/src/transform.rs#apply_additive_only`) and one
under Eidnara fold authority the folding path
(`crates/daemon/src/transform.rs#apply_once`), and on both every `pi` or
`opencode-aisdk` pass with an available read after a `Canonical` freeze and a
listed inventory checks the hold
(`crates/daemon/src/transform.rs#memory_epoch_hold`), but for a folding pass of
a session marked `is_subagent`. Every `file:line` in this
record is verified at the head of the change that adds it.
Status: active
Exercised: yes - `cargo test -p daemon --lib` at the head of the change that
adds this record. On a real kernel under a native Pi binding, a later memory write
holds m0; a retirement, a hide, a correction, a held block's displaced fact
once retired, a retired or newly recorded contest, a project move and a
restore to a history without the held fact rebuild it. A daemon restart that
reopens the kernel keeps m0 and every row. A restore that keeps a
statement's id, revision and kind and changes its text, its lead or its
lineage rebuilds m0 without the old line; the control restores the same
statement and keeps m0. A restore that changes only the text of the report a
statement quotes rebuilds m0 once with the new quote, and a restore of the same
report keeps m0. A read whose row cap leaves out a held fact rebuilds m0 once,
and the same read next is steady. Another session's use of a listed file on the next
UTC day keeps m0, and the file's removal rebuilds it. A ninth file that
displaces a listed one from the eight lines keeps m0, and the displaced
file's removal rebuilds it. A listed file at rank 32 of the paths the read
checks keeps m0, and at rank 33 rebuilds it. Another session's first file use, which dates a
held user statement, keeps m0, and so does that file's removal, also for a
statement whose own text ends in a minute. Two listed
paths whose JSON array the store's redaction rewrites go through the store
and keep m0. A restore after a read's facts or after its block-order marks
withholds the read through the incarnation check, the memory read and the
facts-only read alike. Under Eidnara fold authority the unit tests of the folding
path run Pi and OpenCode as well: an epoch, a pending epoch and a SOFT of another
cause hold m0; a line the read does not show, a withheld read, a disable, a move
of the project and another reader rebuild it; a pass that must defer that rebuild
serves an m0 of its own read; an inventory that a build before it lacks is
recorded at the first epoch; a session marked `is_subagent` is never held. The
unit tests run Pi and OpenCode: every pass checks
its own read whether or not the tip moved; a line the read does not show, an
oversized inventory at an epoch, a withheld read of kernel memory, a disable
and a project move take the HARD. A missing or unreadable inventory, the
forms earlier builds stored among them, rebuilds once on Pi, OpenCode,
Claude Code and `owned-llmrunner`, and on Claude Code also when that HARD
stores the oversized form; on Claude Code and `owned-llmrunner` such an m0
that moves to other document roots, with automatic injection on or off,
serves the new roots. The read's own test changes a line's category, its id,
its text and its quoted report's text, each alone, lists and shows a work
row, and leaves a `CHANGED_DOCS` line out of both; a sequence past its row's
commit keeps the line's days and minute unknown after a later commit takes it.
Guarantee: A `pi` or `opencode-aisdk` pass, additive or folding, whose m0 was
composed from a served read keeps m0's bytes across a project-memory epoch while
memory stays injected, the session stays in the project m0 was composed for, the
route's principal is the one that composed it, and the pass's own read shows
every line of m0's inventory: a line it hands the budget's trim has the same
digest of category, object id and text with every mark and date in it but a user
statement's trailing minutes, and a `NAMED_FILES` line's path is among the files
the read can list. A disable, a project move, a change of the route's principal,
a withheld read of an m0 that holds kernel memory, a line the read does not
show, an oversized inventory at an epoch, and on the folding path added lines
past what elements may tell take the HARD. A missing or unreadable
inventory takes it once on every additive profile. On the additive path a
withheld read of an m0 that holds no kernel memory changes nothing and leaves a
pending epoch pending. Every profile other than `pi` and `opencode-aisdk` takes
the HARD at every epoch. A folding m0 with no readable inventory takes it at the
first epoch; a folding session marked `is_subagent` keeps its block by its own
rule.
Check: `always` - on a `pi` or `opencode-aisdk` pass with an available read, a
`Canonical` freeze and a listed inventory, `memory_epoch_hold`
(`crates/daemon/src/transform.rs#memory_epoch_hold`) holds only when
`CanonicalMemorySnapshot::shows` (`crates/daemon/src/canonical_memory.rs#shows`)
finds each digest of the inventory among the read's: those of the lines
`injectable_snapshot_with` hands the trim
(`crates/daemon/src/canonical_memory.rs#injectable_snapshot_with`) and of the
other files `named_files::delivered` can list
(`crates/daemon/src/canonical_memory.rs#showing_files`;
`crates/daemon/src/named_files.rs#delivered`). A held pass keeps m0's bytes and
answers `project_memory_epoch` `held` once per epoch, and a `SOFT` of another
cause still refreshes m1; each HARD cause above is a HARD with
`materialize_reason` `project_memory_epoch` absent a higher-priority cause.
Fault/timing angle: A kernel restore that completes between the component
reads of one read: the read captures its tip with the incarnation
(`crates/daemon/src/canonical_memory.rs:603`) and requires that incarnation
after the block-order marks, its last kernel query (`:654`, `:667`), so the
read is withheld. A restore or a daemon restart between passes reaches the
next pass through that pass's read alone. Another session's file use moves a
listed line's count, day and record, and the hold keeps the line as m0 was
composed.
Required faults and enabling state: An initialized `pi` or `opencode-aisdk`
session under each fold authority whose m0 holds a verified, admitted,
budget-fitting memory row or a capture
statement; a later write; a retirement, a hide, a correction and a contest
of rows m0 was composed from; a second project; kernel backups that keep a
statement's id and revision with other text, lead or lineage, and one with
the same statement; a daemon restart that reopens the kernel; file records
of other sessions, nine files, 33 files, and two paths the redactor rewrites
side by side; a restore at a deterministic cut inside one read; a backup that
changes only a quoted report's text; a read whose row cap is one; two document
roots.
Confidence: high -
[evidence](evidence/kd-e05-native-memory-epoch-hold.md). A line's digest is
the first eight bytes of SHA-256 over a domain tag and the length-framed
category, id and text (`crates/daemon/src/canonical_memory.rs:66-92`), so a
reopen of the same kernel computes the same digests.
Existing check: `crates/daemon/src/pi_native_serving_tests.rs:868`,
`:1146`, `:1168`, `:1206`, `:1270`, `:1376`, `:1450`, `:1493`, `:1521`,
`:1580`, `:1600`, `:1692`, `:1723`, `:1778`, `:1808`, `:1866`, `:1914`,
`:1943`, `:2009`, `:2066`, `:2110`;
`crates/daemon/src/transform/memory_epoch.rs:173`, `:193`, `:213`, `:244`,
`:262`, `:301`, `:315`, `:345`, `:374`, `:420`, `:444`, `:468`, `:489`,
`:506`, `:526`, `:555`, `:569`, `:593`;
`crates/daemon/src/canonical_memory.rs:2270`, `:3720`, `:3786`, `:3876`;
`crates/daemon/src/canonical_memory.rs#a_statement_kept_for_one_principal_has_one_digest_dated_and_undated`;
`crates/daemon/src/transform/memory_epoch.rs#an_m0_from_before_the_principals_mark_rebuilds_once_and_the_marked_one_stands`;
`packages/e2e-tests/tests/memory-epoch-opencode.test.ts:12` and
`packages/e2e-tests/tests/memory-epoch-pi.test.ts:20`, OpenCode 1.19.6 and
Pi 1.10.0 against a mock that rejects signed thinking under a changed
prefix; under Eidnara fold authority
`crates/daemon/src/transform/memory_epoch.rs#the_folding_path_holds_m0_while_each_line_shows_and_rebuilds_it_for_a_withdrawn_one`,
`crates/daemon/src/transform/memory_epoch.rs#a_folding_pass_checks_its_own_read_whether_or_not_the_revision_moved`,
`crates/daemon/src/transform/memory_epoch.rs#a_folding_session_stored_without_an_inventory_takes_its_first_epoch_hard_and_holds_the_next`,
`crates/daemon/src/transform/memory_epoch.rs#a_folding_subagent_is_never_held_and_another_profile_rebuilds_the_m0_a_native_pass_held`,
`crates/daemon/src/transform/memory_epoch.rs#a_folding_withheld_read_a_disable_and_another_project_rebuild_a_held_m0`,
`crates/daemon/src/transform/memory_epoch.rs#a_held_folding_epoch_keeps_the_frozen_digest_through_a_soft_and_a_hard_of_another_cause`
and `packages/e2e-tests/tests/pair-memory.test.ts` (no pass of two open Pi
sessions is a HARD for `project_memory_epoch`); folding counterparts `crates/daemon/src/transform.rs:14574`
`project_memory_revision_change_requests_a_hard_fold` and
`crates/daemon/src/transform/must_not_wait.rs:280`
`a_project_memory_revision_is_a_hard_member_too`.
Impact: High. A rebuilt m0 rewrites the prompt from its first row while
signed thinking is in flight, and a provider that binds signed thinking to
its prefix rejects the request; a hold the read does not prove keeps text
the user retired or hid, or text a restore replaced.
Open questions:
- A hold queues nothing: the next HARD shows what its own read selects; this
  record adds no delivery.
- A statement's recorded minute is outside the proof. The read dates the
  user's statements only while it lists a file, so in a held m0 the minute
  may be missing, or stand as it did, until the next HARD; its value moves
  only with a restore. Each minute at the very end of the text the digest
  takes for a statement, its text with its mark behind it, is outside the
  proof, so a restore that changes only such a minute keeps m0; for a
  statement with a contest or a replacement mark the statement's own minute
  stands ahead of the mark there and stays inside, so a restore that changes
  only that minute changes the line's digest
  (`crates/daemon/src/canonical_memory.rs#a_digest_takes_a_statement_and_its_mark_as_one_text`)
  and rebuilds m0.
- A held `NAMED_FILES` line keeps the session count, last-use day and
  last-change clause m0 was composed with until the next HARD. A file past
  the 32 paths the read checks, or whose records fall outside the read's
  caps, rebuilds m0.
- `crates/daemon/src/named_files_tests.rs:613` covers the eight-line cut of
  the delivered lines. A named-file record hidden or of another sensitivity
  has no test at the hold.

### kd-p01-every-mode-submission

Type: safety
Reachability: default-production - the handler is registered in every mode
(`packages/pi-plugin/src/index.ts:574-575`).
Status: active
Exercised: yes - #1069: "serves m0, m1, then every Pi message on each
context event" under an empty chain and under `compaction.enabled: false`
(three passes for three events); "submits passes when the boot project's
configuration is unresolved"; the unresolved-configuration case in
`pi-context-handler.test.ts`; "submits no pass for a home-directory session
without allow_home_project" under both compaction-off modes (zero
transforms over two turns).
Guarantee: Pi attempts a pass for every `context` event with a session id
whose project identity is admitted or whose configuration lets Eidnara
fold, in compaction-on, explicit compaction-off, and empty-chain modes; a
compaction-off event for a session with no admitted project identity
returns before the pipeline, unless, since #2431, the user tier sets
`compaction.edits` to `true`.
Check: `always` - at context handling, an event with a session id enters the
pass pipeline (`piTransform.run`, `index.ts:578`) unless
`!eidnaraFolds && !deps.projectIdentity` (`index.ts:572`; since #2431
`!isReduceOffered(deps.config)` in the place of `!eidnaraFolds`), the one return
before it. Falsifier: an off-mode event with an admitted project identity
returns before the pipeline. Legal witness: the pipeline runs and the
budget declines; a home-directory session without `allow_home_project`
submits no pass.
Fault/timing angle: Admission refusal before the client; a session whose
project identity is withheld.
Required faults and enabling state: The full runtime in each mode; an
admission refusal; a home-directory cwd without `allow_home_project`.
Confidence: high - [evidence](evidence/kd-p01-every-mode-submission.md).
Existing check: `packages/pi-plugin/src/transform/pi-delivery.test.ts:184`,
`:217`, `:422`; `packages/pi-plugin/src/transform/pi-context-handler.test.ts:247`;
`packages/pi-plugin/src/index-env-guard.test.ts:54`.
Impact: High. A skipped event withholds every delivered block.
Open questions: None.

### kd-p02-daemon-only-authority

Type: safety
Reachability: default-production - every pass from both plugins: Pi
registers its handler in every mode (`packages/pi-plugin/src/index.ts:574-575`)
and OpenCode resolves `compactionOff` once for its hook
(`packages/opencode-plugin/src/hooks/context/hook.ts:241`).
Status: active
Exercised: yes - #1069's "carries the same pass fields for sessions the
daemon binds differently" compares a folding project, a withdrawn project in
the same compaction-on process, and a compaction-off process: equal field
names and equal values once per-session and capability fields are excluded,
with `tool_present` asserted `[true, true, false]` across the three
(`packages/pi-plugin/src/transform/pi-delivery.test.ts:259-277`); #1070's "sends
the same pass fields under either authority" does the same for OpenCode past
half the cap.
Guarantee: Neither plugin sends a per-request instruction that selects fold
versus additive processing.
Check: `always` - at dispatch, the request's field set is identical across
differently bound sessions, and its values are identical once the
per-session fields and the capability fields are excluded. The capability
fields are excluded because they are not equal by design and carry no
authority: Pi's `tool_present` follows the process's `eidnara_reduce`
registration (KD-P03), and OpenCode's `tool_present` and
`todo_tool_present` are per-session verdicts, `tool_present` from the
session's frozen and callable reduce availability
(`packages/opencode-plugin/src/hooks/context/opencode-transform-adapter.ts:456-458`)
and `todo_tool_present` from the active agent's todowrite permission and
the tool's availability (`:459-471`), checked by their own tests
(`packages/opencode-plugin/src/hooks/context/rust-mode-transform.test.ts:554`,
`:576`, `:832`;
`packages/opencode-plugin/src/hooks/context/rust-mode-window.test.ts:1593`,
`:1608`, `:1662`). The daemon's stored authority alone selects the path
(`crates/daemon/src/transform.rs:3341`).
Falsifier: a `deliver_only` flag overrides stored authority.
Fault/timing angle: None.
Required faults and enabling state: Sessions bound folding and native in one
process; both `compactionOff` values on OpenCode.
Confidence: high - [evidence](evidence/kd-p02-daemon-only-authority.md).
Existing check: `packages/pi-plugin/src/transform/pi-delivery.test.ts:236`;
`packages/opencode-plugin/src/hooks/context/rust-mode-window.test.ts:1524`.
Impact: High. A plugin override would break FA-N01 parity.
Open questions: None.

### kd-p03-truthful-capabilities

Type: safety
Reachability: default-production - every Pi pass carries the field
(`packages/pi-plugin/src/index.ts:867`).
Status: active
Exercised: yes - #1069, as KD-E04 records.
Guarantee: Every Pi pass reports `tool_present` equal to whether
`eidnara_reduce` is registered and in Pi's registry (KD-E04), with
`todo_tool_present` equal to the same of todowrite. Where the registry is empty,
both equal the registration alone.
Check: `always` - at dispatch, `tool_present` is `!compactionOff` and
`hostKeepsTool` of `eidnara_reduce`
(`packages/pi-plugin/src/index.ts:867`; since #2431 `!reduceOff`, as KD-E04 says), and `todo_tool_present` is
`todowriteEnabled` and `hostKeepsTool` of todowrite
(`packages/pi-plugin/src/index.ts:868`); the four registration pairs
are asserted at `packages/pi-plugin/src/transform/pi-pass-inputs.test.ts:100`.
Falsifier: `tool_present` `true` where `eidnara_reduce` is not registered, or
where Pi's registry holds other tools and not this one; `todo_tool_present` `true`
with todowrite disabled, or missing from the registry in the same way.
Legal witness: off mode without `compaction.edits` sends `false` while
`todo_tool_present` stays `true`; with it, both are `true`.
Fault/timing angle: None.
Required faults and enabling state: Both modes; todowrite enabled and
disabled.
Confidence: high - [evidence](evidence/kd-p03-truthful-capabilities.md).
Existing check: `packages/pi-plugin/src/transform/pi-pass-inputs.test.ts:100`;
`packages/pi-plugin/src/transform/pi-delivery.test.ts:184`, `:236`.
Impact: Medium. See KD-E04.
Open questions: None.

### kd-p04-off-mode-compaction-isolation

Type: safety
Reachability: default-production - an empty chain, the default, makes
`isCompactionEnabled` false
(`packages/opencode-plugin/src/config/agent-disable.ts:21-29`), which latches
Pi's compaction-off mode (`packages/pi-plugin/src/index.ts:391-393`).
Status: active
Exercised: yes - #1069: "leaves compaction, eviction, and assistant tags to
Pi after additive passes" (boundary-carrying replies, tagged assistant text
unchanged, no eviction, `eidnara_reduce` absent, `session.compact()`
resolves "compacted" with Pi's own compaction); "schedules no eviction in a
compaction-off process whose session runs in a folding project", which fails
when the latch return in `scheduleEviction` is removed; the compaction-on
control "evicts and strips assistant tags in a compaction-on process".
Guarantee: In compaction-off mode an additive success never schedules an
eviction, strips an assistant tag, or cancels native compaction;
`session_before_compact` returns `undefined`.
Check: `always` - at each relevant event return: the eviction scheduler
returns before any branch sync (`packages/pi-plugin/src/index.ts:920`), the
compaction gate passes the latch (`:996-999`) to
`handlePiSessionBeforeCompact`, which returns `undefined` (`:154-157`), and
the tag strip is skipped (`:987`). Since #2431 the strip goes by `reduceOff`
(`packages/pi-plugin/src/index.ts#startPiEidnaraRuntime`): with `compaction.edits` set
to `true` it runs in this mode too, behind a pass that is not additive. Falsifier: an additive success schedules
`ctx.compact`.
Fault/timing angle: An `agent_end` after an additive success whose reply
names a boundary.
Required faults and enabling state: Every compaction reason, a tagged
assistant, a fold command, a successful and a failed pass, and a boot latch
that disagrees with the session's project.
Confidence: high -
[evidence](evidence/kd-p04-off-mode-compaction-isolation.md).
Existing check: `packages/pi-plugin/src/transform/pi-delivery.test.ts:280`,
`:290`, `:324`; fold-command refusals
`packages/pi-plugin/src/commands/eidnara-commands.test.ts:109`, `:369` and
`packages/pi-plugin/src/commands/eidnara-wrapup.test.ts:131`.
Impact: High. A scheduled eviction in off mode starts a second compaction.
Open questions: None.

### kd-p05-on-mode-machinery-preservation

Type: safety
Reachability: explicit-config-only - compaction-on needs an admitted
non-empty chain.
Status: active
Exercised: yes - #1069's `check:repo` ran every case of
`packages/pi-plugin/src/transform/pi-eviction.test.ts` and every folding case
of `pi-context-handler.test.ts` with no edit other than the
unresolved-configuration case.
Guarantee: Compaction-on decisions retain their guards, precedence, and
outcomes.
Check: `always-or-unreached` - per guarded event in a compaction-on
process: a missing or evicted boundary schedules no eviction; an available
eviction answers every compaction reason first, overflow included
(`packages/pi-plugin/src/index.ts:167-171`); with no eviction available, an
overflow or a declined pass over no Eidnara compaction hands compaction back
to Pi (`:163-166`, `:962-968`), and any other reason cancels; and a refused
eviction backs off. The unchanged suites assert each.
`always-or-unreached` because a compaction-off process never reaches the
guards. Falsifier: a missing boundary permits an eviction.
Fault/timing angle: Overflow, decline, busy host, eviction refusal.
Required faults and enabling state: The existing folding and eviction
fixtures.
Confidence: high -
[evidence](evidence/kd-p05-on-mode-machinery-preservation.md).
Existing check: `packages/pi-plugin/src/transform/pi-eviction.test.ts`;
`packages/pi-plugin/src/transform/pi-context-handler.test.ts`.
Impact: High. A changed guard changes folding bytes or evictions.
Open questions: None.

### kd-p06-whole-array-native-submission

Type: safety
Reachability: default-production - a native session past half the cap
reaches `coldHead`
(`packages/opencode-plugin/src/hooks/context/transform-session-client.ts:860`)
from either adapter.
Status: active
Exercised: yes - #1069 (Pi, 401 single-block rows on a first pass and a
repeat, with and without a leading compaction summary, in compaction-off
mode and for an unresolved project inside a compaction-on process); #1070
(OpenCode, `HALF_CAP_BLOCKS + 1` messages and a grown repeat). Stored
authority still native under a folding configuration: #1070's "declines a
cold suffix the daemon serves under native authority and submits the whole
array next" and "returns to the pinned suffix once the daemon no longer
reports native authority"; #1069's "submits the whole array after the
daemon serves a cold suffix under native authority".
Guarantee: While the consumer's configuration withdraws fold authority both
adapters omit the sizing hook and submit the entire host array in order;
while the configuration lets Eidnara fold but the daemon's stored authority
is still native, the one dispatch whose window ends at the cap is published
with every host message behind the window, and every later pass submits the
array to its end until a transformed response reports another authority. Since
D78 of `docs/DECISIONS.md`; the lines and test names in the other fields are
those of #1069 and #1070, and the note at the end of
[existing-checks.md](existing-checks.md) has the names that took their place.
Check: `always` - at dispatch without the sizing hook, or with
`state.nativeAuthority` set by the latest transformed response
(`packages/opencode-plugin/src/hooks/context/transform-session-client.ts:1361`),
`native_messages.length` equals the host length and the rows are the host's
in order; a cold-narrowed dispatch answered with `no_fire:
"native_authority"` declines as `native_authority` (`:1669-1680`). Falsifier:
801 single-block rows become an 800-row window with nothing behind it.
Fault/timing angle: A cold window crossing half the cap; a leading Pi
compaction summary; a bind whose authority change is still pending when the
cold pass dispatches.
Required faults and enabling state: No anchor; a host above half the cap;
native authority by mode and by an unresolved routed project; for the
transition arm, a stored native authority under a configuration that lets
Eidnara fold.
Confidence: high -
[evidence](evidence/kd-p06-whole-array-native-submission.md). A pin left by
a folding run does not narrow a native-configured request at `07ea883b5`:
`coldHead` clears it when the hook is absent
(`transform-session-client.ts:863-866`; `pi-transform.test.ts:507`,
`transform-session-client.test.ts:894`), and a native response clears it
(`transform-session-client.ts:1360`, `:1665`). The per-project gate follows OQ-1.
Existing check: `packages/pi-plugin/src/transform/pi-delivery.test.ts:341`,
`:390`;
`packages/opencode-plugin/src/hooks/context/rust-mode-window.test.ts:1342`,
`:1389`, `:1417`.
Impact: High. See KD-E03.
Open questions: None.

### kd-p07-decline-preserves-host-input

Type: safety
Reachability: default-production - a native pass the daemon or the budget
cannot fund declines through the shared client
(`packages/opencode-plugin/src/hooks/context/transform-session-client.ts:1734`)
or Pi's admission (`packages/pi-plugin/src/transform/pi-transform.ts:234`).
Status: active
Exercised: yes - #1069 (Pi): `invalid_params`, `queue_full`, and an
invocation-budget refusal on a first pass and after a prior success, and a
held capture-admission lease on a first pass and a repeat; Pi's array
reaches the provider unchanged. #1070 (OpenCode): an invocation refusal
leaves the host array unchanged by object identity; after a prior native
success a `queue_full` publishes the retained m0, m1, and the grown array
(OQ-2 option a).
Guarantee: A native decline produces no plugin publication on Pi; on
OpenCode no host message is omitted, and the invocation refusal leaves the
array as it was.
Check: `always` - at return, Pi's array equals its array at entry, because
the Pi source sets `failOpen: false`
(`packages/pi-plugin/src/transform/pi-transform.ts:314`); OpenCode's
fallback publishes only over the retained basis
(`packages/opencode-plugin/src/hooks/context/transform-session-client.ts:1181-1183`).
Falsifier: a refusal publishes retained m0 and m1 on Pi.
Fault/timing angle: A decline after a prior success.
Required faults and enabling state: Daemon errors, a known context limit
with a growing candidate, a held admission lease.
Confidence: high -
[evidence](evidence/kd-p07-decline-preserves-host-input.md).
Existing check: `packages/pi-plugin/src/transform/pi-delivery.test.ts:449`,
`:482`; `packages/opencode-plugin/src/hooks/context/rust-mode-window.test.ts:1461`,
`:1496`.
Impact: High. A partial publication would serve stale knowledge.
Open questions: None.

### kd-p08-folding-narrowing-preserved

Type: safety
Reachability: explicit-config-only - folding needs an admitted chain.
Status: active
Exercised: yes - #1069's folding arm of the whole-array test sends the
400-block suffix and keeps its pinned head; #1070's "sends the half-cap
suffix and keeps its head pinned while Eidnara folds".
Guarantee: Compaction-on adapters measure the host, and end a window that
reaches the window cap there, behind the results of its tool calls, with the
rest of the host published behind it; the session of a subagent, which takes no
fold, is submitted to its end. Since D78 of `docs/DECISIONS.md`: the
suffix, the pinned head and the lead slots that this record named are gone, and
the lines and test names in the other fields are those of #1069 and #1070.
Check: `always-or-unreached` - while the consumer's configuration lets Eidnara
fold, the session is not known for a subagent's, and the host passes the cap,
the window ends where `windowEnd` of
`packages/opencode-plugin/src/hooks/context/transform-session-client.ts` says,
and the request carries `suffix_follows` exactly where that is ahead of the
host's end; unreached while the configuration withdraws fold authority or the
latest transformed response names native authority, on the second attempt behind
`boundary_unknown`, and in a session that is known for a subagent's, each of
which goes to the host's end at any size. Falsifier: on mode also gives no sizes
in a session that is not known for a subagent's.
Fault/timing angle: A repeat after the array has grown.
Required faults and enabling state: The same oversized input under a chain.
Confidence: high -
[evidence](evidence/kd-p08-folding-narrowing-preserved.md).
Existing check: `packages/pi-plugin/src/transform/pi-delivery.test.ts:341`;
`packages/opencode-plugin/src/hooks/context/rust-mode-window.test.ts:1444`;
`packages/pi-plugin/src/transform/pi-transform.test.ts` "Pi cold import".
Impact: High. A folding session would import its whole history cold.
Open questions: None.

### kd-p09-unresolved-configuration-requests-delivery

Type: safety
Reachability: default-production - a malformed project file withdraws fold
authority in the Pi loader (lines 480-482 of `pi-plugin/src/config/index.ts` at
`07ea883b5`; `packages/pi-plugin/src/config/index.ts:524-527` in the current
tree).
Status: active
Exercised: yes - #1069: the unresolved case in `pi-context-handler.test.ts`
asserts `transforms.length > 0` and `outcome === "compacted"`; "submits
passes when the boot project's configuration is unresolved"; the routed
unresolved arm of the whole-array test inside a compaction-on process.
Guarantee: A project whose configuration is unresolved and whose project
identity is admitted does not bypass the pass pipeline; an unresolved
home-directory project without `allow_home_project` has no admitted
identity and returns before the pipeline, as KD-P01 records.
Check: `always` - at context handling, the unresolved project's events
submit passes and Pi's compaction proceeds while `deps.projectIdentity` is
non-empty; the one return before the pipeline is
`!eidnaraFolds && !deps.projectIdentity` (`packages/pi-plugin/src/index.ts:581`),
and an unresolved configuration makes `eidnaraFolds` false, as it does
`isReduceOffered`, which that return reads since #2431. Falsifier: an
unresolved project with an admitted identity returns before the pipeline.
Fault/timing angle: None.
Required faults and enabling state: A malformed project file at the boot cwd
and in a routed project, each with an admitted project identity.
Confidence: high -
[evidence](evidence/kd-p09-unresolved-configuration-requests-delivery.md).
Existing check: `packages/pi-plugin/src/transform/pi-context-handler.test.ts:247`;
`packages/pi-plugin/src/transform/pi-delivery.test.ts:341`, `:422`.
Impact: Medium. A malformed file would silence delivery.
Open questions:
- A project file breaking mid-process, and a resumed session with applied
  `eidnara` authority in a now-unresolved project, are deferred under OQ-3
  (owner approval 2026-10-21).

### kd-p10-request-local-knowledge

Type: safety
Reachability: default-production - every native Pi pass captures from the
session-derived array (`packages/pi-plugin/src/index.ts:587-590`).
Status: active
Exercised: yes - #1069: no submitted row carries an `eidnara:synthetic:` id
across three turns and across one Pi compaction, whose summary row leads the
next pass; #1071: the delivered block appears once per request after a Pi
compaction, and Pi's compaction requests carry no project-memory block or
session-history shell.
Guarantee: Successive passes start from the host's session-derived array; a
served synthetic prefix is never re-ingested. On a branch with no fold of
Eidnara, Pi's compaction requests carry no `<project-memory>` block and no
`<session-history>` shell, so the host builds its summary without m0 or m1 text
as input. Pi hands its compactor the stored summary of the active compaction,
whoever wrote it. Where that is a fold, it is the history in its shell and the documents. A
fold of this version adds no project-memory block to it; one that an earlier
build wrote ends with the block of its day.
Check: `always` - at capture, the next `native_messages` carries no id of
the `eidnara:synthetic:` form the codec mints
(`crates/daemon/src/codec/pi.rs:38`, `:1537`); the witness asserts it on
every submitted body (`packages/pi-plugin/src/transform/pi-delivery.test.ts:184`).
On a branch with no fold, at every compaction request, the serialized request contains neither
`<project-memory>` nor `<session-history>`
(`packages/e2e-tests/tests/pi-rust-delivery.test.ts:197-201`). Over a fold of this version,
the request holds the history and no line of the project memory
(`packages/pi-plugin/src/transform/pi-eviction.test.ts:346`). The summary's
own text is the model's output and is not asserted; the input-side condition
is the oracle. Falsifier: the second ingress contains the first pass's
synthetic prefix; a compaction request carries either marker from another
place than the stored summary of a fold, or a project-memory block from a fold
that this version wrote.
Fault/timing angle: Repeated turns, host compaction.
Required faults and enabling state: Three turns and one Pi compaction.
Confidence: high - [evidence](evidence/kd-p10-request-local-knowledge.md).
Existing check: `packages/pi-plugin/src/transform/pi-delivery.test.ts:184`,
`:290`; `packages/e2e-tests/tests/pi-rust-delivery.test.ts:109`.
Impact: High. A re-ingested prefix duplicates every block.
Open questions: None.

### kd-p11-model-free-delivery

Type: safety
Reachability: default-production - every native pass reaches the native
gate (`crates/daemon/src/lib.rs:9678-9689`).
Status: active
Exercised: yes - #1071: `pi-rust-delivery` (one provider request per
completed turn, two pinned compaction requests, fixture
`historySummarizerLive() === false` and `backendCounters().started === 0`),
`rust-native-delivery` (one main request per turn and at most one title
request), and `pi-smoke` (zero summarizer starts); #1068's 96 percent native
arm for the summarizer gate (FA-N05). The ContextResearcher clause rests on
a static read of the callers.
Guarantee: Delivery adds zero model calls; native delivery starts no
summarizer; `/eidnara-aug` remains the only ContextResearcher entry.
Check: `always` - per delivery invocation, each completed turn adds exactly
one provider request, and every other request belongs to a class the host
issues itself: Pi's own compaction requests (two per `session.compact()` in
`packages/e2e-tests/tests/pi-rust-delivery.test.ts:160`, `:196`) and at
most one OpenCode session-title request
(`packages/e2e-tests/tests/rust-native-delivery.test.ts:61-67`); the
fixture's summarizer start count stays zero; the only
`runContextResearcher` caller is the `/eidnara-aug` command path
(`packages/opencode-plugin/src/hooks/context/command-handler.ts:401`;
Pi's `packages/pi-plugin/src/commands/eidnara-aug.ts`). Falsifier: the
context hook invokes ContextResearcher.
Fault/timing angle: None.
Required faults and enabling state: A stored memory; several turns; one Pi
compaction.
Confidence: high - [evidence](evidence/kd-p11-model-free-delivery.md).
Existing check: `packages/e2e-tests/tests/pi-rust-delivery.test.ts:109`;
`packages/e2e-tests/tests/rust-native-delivery.test.ts:13`;
`packages/e2e-tests/tests/pi-smoke.test.ts:58`.
Impact: High. A per-turn model call adds cost and latency to every turn.
Open questions: None.

### kd-p12-bounded-delivery-published-once

Type: safety
Reachability: default-production - a project with a stored memory reaches
the m1 revision read and the project-memory epoch check on every native pass
(`crates/daemon/src/transform.rs:2898-2910`).
Status: active
Exercised: yes - #1071: the stored memory appears in m0 exactly once per
request across turns and one Pi compaction on Pi and over three turns on
OpenCode; historical, at `07ea883b5`: a memory seeded mid-session appears
once on the next pass, with #1068 for the daemon side (KD-E02). Since #1565
the same Pi test asserts that the mid-session memory is admitted and absent
from m0 on turn three and on turn four after the compaction, and KD-E05 is the
daemon-side record: a native m0 holds across that write, and the next HARD
shows what its own read selects. The budget clause rests on a static review of
`git diff 08de9051a..07ea883b5`: no PR of #1068 to #1071 adds or raises a
budget.
Guarantee: Adapters publish accepted daemon knowledge once per request,
including epoch-HARD updates.
Check: `always-or-unreached` - at accepted publication, the
`<project-memory>` block that the pass publishes appears once in the request's messages and each
memory line appears once inside that block; unreached for a pass with no
stored memory. The witnesses count each line over the whole request
(`packages/e2e-tests/tests/pi-rust-delivery.test.ts:167-169`), a tightening
that holds because their prompts echo no memory text; a user message that
quotes a memory line is not a second publication, and neither is the block that
ends the stored summary of a fold an earlier build wrote, a row of the host that
an additive pass keeps. Falsifier: reusing an old
m0 instead of the accepted HARD payload; two published blocks in one request.
Fault/timing angle: A memory created between passes.
Required faults and enabling state: An admitted verified memory; a second
memory seeded between turns; a Pi compaction.
Confidence: high -
[evidence](evidence/kd-p12-bounded-delivery-published-once.md). The
specification's "raise no existing budget" clause rests on the static review
of `git diff 08de9051a..07ea883b5` above, which is evidence about #1068 to
#1071 and is not a continuing oracle, so the guarantee does not carry it.
Existing check: `packages/e2e-tests/tests/pi-rust-delivery.test.ts:109`;
`packages/e2e-tests/tests/rust-native-delivery.test.ts:13`.
Impact: High. A duplicated block doubles memory tokens per request.
Open questions:
- The budget clause has no oracle: a check needs the owner to name the
  delivery budgets it bounds and their baseline values (needs human input).

### kd-p13-added-memory-told-once-beside-a-held-block

Type: safety
Reachability: explicit-config-only - only a pass under Eidnara fold authority
tells a memory (`crates/daemon/src/transform.rs#apply_once`), and that authority
needs a configured summarizer or `compaction.edits`; the switch
`crates/daemon/src/transform.rs#FOLDING_EPOCH_HOLD` is on in every build.
Status: active
Exercised: yes - `cargo nextest run -p daemon --lib` at the head of the change
that adds this record. A held Pi and OpenCode session is told a row once beside
its newest typed message, also with `compaction.edits` and no summaries, and with
the search hint off, and behind the search hint of its message where that has one.
A retirement and a correction of a told row, a SOFT, also over a last message
whose hint an earlier pass decided, a revert that takes that message away, a HARD of
another cause, a SOFT that ends as a HARD, a move to another project, memory
turned off and a reset of the session each leave no element of an earlier list in the request, and none
in the stored hints once the pass commits its own list. On a real kernel a typed
rule that capture stored reaches the other open session in one element and its
own session in none. Two real Pi processes run it end to end.
Guarantee: Under a held m0 each memory that a pass's read shows beyond m0's own
lines stands in at most one element of the request, and no request whose pass's
read no longer shows a told line as it was told holds the element that told it.
Check: `always-or-unreached` - on a folding pass of a primary `pi` or
`opencode-aisdk` session that holds m0, each `<project-memory-added>` element of
the request is that of a hint which the committed inventory lists in `told_in`,
or the commit of that pass recorded the inventory as oversized,
each digest of the inventory's told lines is among those the read shows
(`crates/daemon/src/canonical_memory.rs#shows_told`), and the committed stored
hints hold no element that the inventory does not list; unreached for a session
whose block no memory joined. Falsifier: an element that no inventory lists; a
HARD that composes the rows and serves the element on; a cut of the loaded hints
that leaves the stored ones.
Fault/timing angle: A memory that joins while a turn runs, a daemon restart behind
which the block is composed with it, and a fold that covers the message that told
it.
Required faults and enabling state: A held m0 of each native profile; rows that
another session stores, corrects and retires; more rows than one element and
than one block may be told; a row too long for an element; a row that quotes the
element's closing tag and one that the scan masks; a SOFT that extends coverage;
a revert; a reset; a second project; a daemon that lost what it served.
Confidence: high -
[evidence](evidence/kd-p13-added-memory-told-once-beside-a-held-block.md). The
list and the stored hints change in one transaction
(`crates/memory-store/src/lib.rs#commit_transform_by_route`), so no crash parts
them.
Existing check:
`crates/daemon/src/transform/memory_epoch.rs#a_held_pass_tells_an_added_memory_once_beside_the_newest_user_message`,
`crates/daemon/src/transform/memory_epoch.rs#a_withdrawn_or_corrected_added_memory_leaves_with_its_note_and_the_block_stays`,
`crates/daemon/src/transform/memory_epoch.rs#a_forgotten_note_leaves_the_stored_hint`,
`crates/daemon/src/transform/memory_epoch.rs#a_told_row_that_quotes_the_tag_or_holds_a_secret_is_told_and_withdrawn_like_any_other`,
`crates/daemon/src/memory_auto_delivery_tests.rs#a_typed_rule_reaches_the_other_open_session_in_a_note_and_its_own_session_in_none`
and `packages/e2e-tests/tests/pair-memory.test.ts`; the others stand in
[existing-checks.md](existing-checks.md).
Impact: High. A withdrawn rule that is served on is followed on, and a row told
twice doubles its tokens in every later request.
Open questions:
- The bounds of an element and of what elements add to one block are thresholds
  not yet adopted (`crates/daemon/src/transform.rs#MAX_NOTE_ROWS`,
  `crates/daemon/src/transform.rs#MAX_TOLD_LINES`).
- A pass that rows wait for is not promised: they stand in no request until a
  typed message can take them or m0 is rebuilt, and this record claims nothing of
  when that is.
- A user's own text that holds `<project-memory-added>` is not told apart from an
  element.
- The words of a withdrawn memory can stand in two other places of a request: a
  line of the session's own summary, and an earlier answer of `eidnara_search`.
  This record claims nothing of either.
- A memory that an element told is in no serving record of the use-outcome
  catalog until the session's next HARD.

## Relationship map

- Invalidated baselines and successors: FA-E01 by FA-N06 (the output clause
  survives) and then by #857's identity rows; FA-E02 by FA-N01 (the
  `eidnara_reduce` omission and the refusing fold commands survive); FA-E04
  by FA-N13 (range coverage and the missing-identity no-fire survive);
  FA-E05 by FA-N05 (the late `no_models` path survives for a stalled
  Eidnara session); FA-E10, FA-E11, and FA-E12 by FA-N01; FA-E13 by FA-N07
  and FA-N08; FA-E14 by FA-N07's status clause.
- Shared mechanism, fold authority rule: FA-N01, FA-N07, FA-N08, FA-E02,
  FA-E12, and FA-E13 read one rule, `enabled !== false` and a non-empty
  admitted chain, through the Rust `DaemonConfig::eidnara_folds`, the
  plugin's `isCompactionEnabled`, and the CLI's `foldAuthorityOf`; the shared
  fixture pins the loaders to each other.
- Shared mechanism, durable authority: FA-N02, FA-N03, FA-N04, FA-N05, and
  FA-N06 read and write the per-session authority row; FA-N05's gate is the
  point FA-E05 moved from, and FA-E06's route and firing lifetimes are the
  enabling state FA-N03's quiescent bind checks.
- Shared mechanism, accepted derived state: FA-N09 publishes the state that
  FA-N10 and FA-N11 join against; FA-E07 and FA-E08 are the empty and absent
  cases those joins keep.
- Shared mechanism, identity rows: FA-N12, FA-E09, FA-N13, and FA-E04 read
  the block identity rows; FA-N13's budget bounds the selection FA-N14 counts
  inside the record. The covered-system rows of #859 PR B share the identity
  rows' scan and receipt scheme (`ScanOwnedRows`) and their CAS-coupled
  delta, but carry no identity record of their own here; FA-N14 and FA-E03
  cover them.
- Shared mechanism, the durable-text guard: FA-E03 and WP-E10
  (`docs/properties/window-protocol/`) share `ensure_durable_text_bound`,
  which also scans the covered-system rows #859 PR B moved out of `meta`;
  FA-N14 bounds every `meta` field under 129 KiB, and under 385 KiB with the
  selected identities, which keeps the guard a recoverable refusal.
- Canonical records elsewhere: the window protocol's WP-E04 (the identity
  table), WP-P06 (the withdrawal record), WP-E10 (the guard), and the summary
  supersession part
  hold those obligations; this catalog links its shared obligations to them.
- Window protocol after #905 (#857), which removes window pruning: WP-P25 is
  invalidated and names WP-P06 as successor for the publication fence, and
  WP-P06 and WP-P16 describe the withdrawal record a window commits when it
  drops a selected mid, with identity rows kept
  (`docs/properties/window-protocol/catalog.md`). FA-N12 carries the
  identity-row retention that replaced the prune.
- Knowledge delivery (#1060): KD-E03's baseline omission is the composition
  of WP-P01's half-cap null window, FA-E01's output clause, and whole-array
  publication; KD-P06 replaces it and WP-P01's null-window clause carries the
  authority qualifier. FA-N05 and FA-N06 constrain fold work and native state
  independently of output shape, and KD-P11 extends FA-N05's no-summarizer
  clause end to end. KD-E01 (repeat identity) depends on revision-qualified
  retention (`crates/daemon/src/lib.rs:2583-2590`), and KD-E02 (memory HARD,
  invalidated) ended byte-stable replay on purpose; its successor KD-E05 keeps
  the m0 of a Pi or OpenCode session across an epoch while the pass's own read
  shows m0's lines, and so keeps m0's bytes. KD-P01, KD-P03, KD-P04, and FA-E02
  share Pi's boot latch; KD-P06 and KD-P09 read the per-project
  configuration (OQ-1). KD-P07 shares the shared client's fail-open with
  WP-P11 on OpenCode (OQ-2 option a).
