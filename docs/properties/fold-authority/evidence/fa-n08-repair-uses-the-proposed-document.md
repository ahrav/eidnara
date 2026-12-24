# fa-n08-repair-uses-the-proposed-document

<!-- line anchors: pinned -->

## Discovery trigger

Proposed record FA-N08 of #834 (D2, D2b; C1; user stories 1 to 3 and 8).
Ticket #854 implements it; PR #900 lands it on top of #899's disposition and
patch. Surface: cli.

Exercised status: yes - 21 command-level setup tests (the merged #900 holds
21; its description counts 18) and three doctor tests construct every
required fault and ran green in #900's and #904's `bun run check:repo` gates.

Setup keeps no snapshot and undoes nothing since; what stands below on the
snapshot, the rollback and `betweenWrites` describes the tree of #1329. `planWrites`
in `setup-opencode.ts` lists every file with its whole new text, in an order in which
somebody folds behind each write, and `writePlanned` in
`packages/cli/src/lib/file-plan.ts` writes each file once, only while it holds the
text that its plan was made from. It stops at the first that fails; setup then says
what is written and what is not, prints the read-back, and a second run finishes it.
The witnesses are "a file that somebody saves meanwhile stops the run, which undoes
nothing, and a second run finishes it" and the table "somebody folds behind each
write" in `setup-opencode-authority.test.ts`.

## Evidence trail

Package references were verified at `d7b330113`, the package tree of #859
PR C's head, and are cited in the tree of #1329, resolved by symbol; #1329
changes the decline rule below. Between #904 (`57a820bb6`) and `d7b330113` the package tree takes the
review changes merged through `main` (fold-authority warning delivery and
reconciliation); `d7b330113` itself changes only comments and generated TUI
source, and package contents are equal across the three #859 slices.

- Order in `runSetup` (`packages/cli/src/commands/setup-opencode.ts:521`):
  the picker runs first; `proposeEidnaraConfig` (`:325`) builds the text;
  `loadUserTierConfigText` validates it through the plugin's user-tier
  pipeline; `foldAuthorityOf` derives the authority (`:652-662`). An
  unresolved proposal or project tier stops setup before any prompt or host
  edit (`:667-677`). DCP consent (`:692-699`), conflict detection, and repair
  consent (`:711-743`) follow. The host target is the authority's patch
  (`EIDNARA_FOLDS_COMPACTION` and `NATIVE_FOLDS_COMPACTION`, `:301-302`;
  selection `:701-706`).
- Consent does not change the authority. A declined repair that includes a
  compaction conflict (`compactionAuto`, `compactionPrune`, or
  `noFoldAuthority`) sets `keepNativeCompaction`, writes no compaction key,
  and warns that OpenCode's compaction settings stay as they are. A declined
  repair with only DCP or oh-my-opencode conflicts leaves the flag false, so
  setup writes the authority's patch and warns that it still writes its
  compaction settings (`:733-741`, `:744`). `authority` is never reassigned
  after `:662`.
- Freshness: setup stops when the Eidnara file changed while a prompt was open
  (`:777-783`) and re-admits the project tier (`:784-793`).
- Writes: a snapshot precedes them (`:794-808`). Under Eidnara folds the
  Eidnara document is written first, under native folds the OpenCode file
  first, with `betweenWrites` between them (`:835-846`). A caught failure
  restores the snapshot and prints the read-back (`:867-885`).
- Re-detection and read-back: after the writes setup re-detects
  (`:886-896`, `reportRemainingConflicts` `:457-474`) and reports "Written,
  restart required" only when `reportReadBack` (`:950-971`, called at `:897-901`) finds the Eidnara
  file equal to the proposal and the OpenCode file holding the target values.
- Doctor: `resolveFoldAuthorityForDoctor`
  (`packages/cli/src/commands/doctor-opencode.ts:84-103`) maps a thrown load or
  an unresolved admission to `unresolved`; doctor then skips detection and
  fails the check (`:540`, `:557-560`). Under native folds a blocked
  disabling repair still runs the `auto = true` repair (`nativeEnablementOnly`,
  `:67-81`; `:578-593`) and re-detects (`:608-616`).

Witnesses (`packages/cli/src/commands/setup-opencode-authority.test.ts`,
#900): fresh native setup (`:142`), native dry run (`:279`), model setup
(`:293`), keep versus remove (`:358`), native repair keeping `prune` (`:349`),
edits during prompts (`:390`, `:404`), blocked host edits (`:524`, `:573`),
declined repairs (`:538`, `:548`), environment-forced `auto = false`
(`:561`), SIGKILLed child between the writes (`:611`, `:628`), thrown failure
between the writes (`:642`, `:669`). #1329 adds a declined fix that holds
only an oh-my-opencode conflict (`:454`). Doctor
(`packages/cli/src/commands/doctor-opencode.test.ts`): `:425`, `:464`,
`:507`.

Gate results of the runs cited, as recorded:

- #900 (base `6b3d08e81`, merged head `2effd440f`, merge `38b816f33`):
  `bun run check:repo`, smoke, comment markers pass.
- #904 (branch head `57a820bb6`): `bun run check:repo`, smoke, markers pass.

## Failure scenario

Setup derives the patch from the file on disk rather than the document it is
about to write, so choosing "remove every chain field" leaves
`compaction.auto = false`. Or a write that fails halfway is reported as done,
and the next OpenCode start runs with zero or two fold authorities.

## Timing windows and dependencies

The window between the two file writes. A thrown failure there rolls back; a
killed process cannot. The write order leaves an Eidnara-folds setup with the
new chain plus the old host setting (a `disable` conflict doctor reports) and
a native setup with `auto = true` plus the old chain.

## What a test must construct

Keep-chain and remove-all picker runs; a declined repair in both directions;
a declined fix with only an oh-my-opencode conflict;
an environment-forced `auto = false`; a thrown failure and a SIGKILL between
the writes; an unloadable proposal and project tier; a doctor run over an
unloadable configuration.

## Investigation log

### Q: Does the landed failure report match D2?

- Sources examined: D2 in #834; #900's "Deviation from the spec text";
  `setup-opencode.ts:867-885`; tests `setup-opencode-authority.test.ts:642`,
  `:669` (in the tree of #1329).
- Findings: D2 says a failure between the writes is reported as "written,
  restart required" with a read-back. Setup rolls back first, prints the
  read-back, and reports "rolled back" or a partial rollback; it prints
  "Written, restart required" only when both files match. #900 records this
  for the owner. The falsifier (a partial write reported as success) holds.
- Missing evidence: None. The maintainer ruled that nothing is undone.
- Conclusion: resolved with answer; a failed run says what is written and what is not.

### Q: Does #900's description of `betweenWrites` match the code?

- Sources examined: #900's description; `setup-opencode.ts:517-518`,
  `:835-846` (in the tree of #1329); `git log` of the branch.
- Findings: No. The description places the hook after the OpenCode write and
  before the Eidnara write. `e414db3e0` ("Keep a fold authority through
  setup's write window and its read-back"), merged with #900, orders the
  writes by authority, and the hook's doc comment says "regardless of write
  order". Tests `setup-opencode-authority.test.ts:611` and `:628` cover
  both orders.
- Missing evidence: None.
- Conclusion: resolved with answer; the code and tests are authoritative.
