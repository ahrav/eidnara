# disposition-on-an-authority-bearer-demotes-dependents-in-the-same-commit

Catalog record: [catalog.md](../catalog.md#disposition-on-an-authority-bearer-demotes-dependents-in-the-same-commit).
Authored at `3a3b916b7`, 2026-10-25; references re-verified at the PR A
tip of #1160 (code commit `6c4d445e3`), with PR A changes noted inline.

## Discovery trigger

Wildcard lens, hunting outside the plan's frame. Index D3 says authority
never derives from model confidence; the plan says the report "adds data,
not authority". Neither names the inverse: a model-class caller
withdrawing authority. At discovery the route accepted any live admitted
decision as a subject from any caller, and an `adr_accepted` approval is
one. [#1500](https://github.com/ahrav/eidnara/issues/1500) has since ruled
on it (investigation log).

## Evidence trail

- Route reachability: `disposition_request` requires kind `decision`,
  live, in scope, with a prior admission, and since #1500 refuses a
  reporter whose resolved taint is not `user_inferred` on a decision
  admitted as explicit user text or resting on an approval, unless the
  receipt of an earlier commit answers the request
  (`crates/daemon/src/kernel_routes/commit.rs:875-884`;
  `refuse_rewriting_user_authority`, `commit.rs:659-672`; the preview's
  receipt lookup, `commit.rs:1062-1064`). Route test
  `kernel_routes.rs:5578` quarantines `approval-1` (seeded by `seed_approval`,
  `kernel_routes.rs:4420-4451`, an `adr_accepted` decision admitted under
  `ExplicitUser`/`UserExplicit`) through the route under `source_kind:
  "user"` and the commit is `available` (`kernel_routes.rs:5833-5834`).
- `record_admission_inner` wraps the write in `with_authority_cascade`
  (`crates/kernel/src/admission.rs:1182-1197`); the bearer list is
  `[subject]` when `subject_grants_authority(subject)` (`:1213-1215`);
  after the write, `demote_dependents_if_authority_lost(bearer, reason)`
  runs (`:1220-1222`).
- `subject_grants_authority` is `subject_is_accepted_decision &&
  chain_rows_valid(subject)`
  (`crates/kernel/src/admission.rs#subject_grants_authority`).
- `demote_dependents_if_authority_lost` returns `(0, 0)` while
  `chain_rows_valid(subject)` still holds, else runs
  `demote_authority_dependents`
  (`crates/kernel/src/admission.rs#demote_dependents_if_authority_lost`).
- Since #2606 both gates ask `chain_rows_valid`, the stored rows alone;
  `validate_approval` asks it and then for the class that the approval's
  project gave the cited bytes, which starts no cascade.
- `chain_rows_valid` walks `authority_chain_cte` and requires
  `approval_qualifies_predicate` on each member, whose `approval_row_
  fields` demand `disposition='active'`, `effective_maturity IN
  ('approved','enforced')` (`:951-964`). A disposition that writes
  `disposition != active` and `effective_maturity = candidate` (see
  `disposition-never-raises-maturity-and-withdraws-effective-support`)
  fails both.
- `demote_authority_dependents` walks the frontier, writes one
  `ApprovalRevoked` per dependent via `demote_one_dependent`, and defers
  past `MAX_AUTHORITY_DEMOTIONS = 4_096` (`:775-778`, `:1595-1634`). The
  doc at `:1588-1594` says a deferred dependent "already grants nothing"
  because validity is read from the chain.
- `ApprovalRevoked` lowers `effective_maturity` to `min(prior.effective,
  automatic_ceiling)` (`remaining_support`, `:1768-1772`; evaluator
  `:401-411`).
- Kernel test `quarantining_an_approval_demotes_its_dependents_and_ends_
  its_authority` (`kernel_admission.rs:1503`) asserts the dependent's
  latest row is `explicit_labeled` after the quarantine (`:1536-1544`).

## Failure scenario

A model-filed `mark_disputed` against a user's approval object: the
approval's own row becomes `Disputed`/`candidate`; every decision whose
latest row cites it, up to `MAX_AUTHORITY_DEMOTIONS` in one commit,
receives an `approval_revoked` row with effective maturity at or below
its automatic ceiling, so the standing the approval granted leaves
`auto_inject` in the same commit; dependents beyond the cap keep their
rows until repair. The write is admitted because
the route copies the approval's own `ExplicitUser` classes (see
`disposition-admission-copies-the-subjects-prior-classes`), so no class
gate refuses it. Reversal needs a relaxation with a valid approval, which
a plugin cannot supply. Since #1500 the route refuses this request from a
reporter of a model's class before any write (evidence trail), so current
code reaches the scenario under the source kind `user` alone.

## Timing windows and dependencies

The cascade runs inside the invalidating transaction and holds the single
writer for its duration. A preview of the same operation shows only the
approval's own verdict; the dependents' projected visibility is not part
of the preview (`PreviewRun` reads served rows for the targets only,
`commit.rs:992-1003`).

## What a test must construct

- `seed_approval` in scope; a dependent decision promoted to `Verified` by
  `Verify` citing it (`kernel_routes.rs:4842-4847` shows the shape).
- `kernel.commit` `mark_disputed` on the approval under `source_kind:
  "user"`; under `"assistant"` the same request is refused with
  `admission_policy` and writes nothing.
- Read the dependent's latest row: `event_kind = approval_revoked`,
  `commit_seq` equal to the dispute's, `effective_maturity = candidate`.
- Read `kernel.read` on `auto_inject` before and after.
- Coverage markers `disposition_on_authority_bearer` and
  `disposition_cascade_demoted_dependents`, witnessed in one commit.

`a_dispute_on_an_authority_bearer_copies_its_reason_onto_demoted_dependents`
(`crates/daemon/tests/kernel_routes.rs#a_dispute_on_an_authority_bearer_copies_its_reason_onto_demoted_dependents`) constructs the first three
items: a seeded approval, a dependent verified by `Verify` citing it
through the store API, and a route dispute with evidence. It asserts the
dispute refused without a write under `source_kind: "assistant"`, and an
event on the dependent that names the approval refused the same way; files
the dispute under `"user"`; reads the dependent's `approval_revoked` row at
the dispute's `commit_seq`, with the dispute's reason; and behind the
cascade asserts a model's event on the dependent still refused. It does not
read the dependent's `effective_maturity` after the demotion, and does not
read `kernel.read`.

## Investigation log

### Q: Is a plugin-filed dispute of an approval, and its cascade, intended behavior under "the report adds data, not authority"?

- Sources examined: [#1500](https://github.com/ahrav/eidnara/issues/1500);
  `disposition_request`
  (`crates/daemon/src/kernel_routes/commit.rs:861-908`) and
  `refuse_rewriting_user_authority` (`commit.rs:659-672`); the route header
  (`commit.rs:50-53`, `commit.rs:60-63`); `docs/host-wire-protocol.md:2858-2863`; route test
  `kernel_routes.rs:6294`; and
  `a_models_disposition_is_refused_on_a_user_statement_and_on_the_record_that_approves_it`
  with `a_disposition_is_applied_for_the_user_and_for_a_model_on_an_agents_note`
  in `crates/daemon/src/memory_auto_delivery_tests.rs`.
- Findings: #1500 rules that a caller of a model's class withdraws no
  authority the user granted. The route refuses a disposition from a
  reporter whose resolved taint is not `user_inferred` on a decision
  admitted as explicit user text or resting on an approval, for each of the
  five events, as a preview and as a commit, and writes nothing, unless the
  Kernel answers the request from the receipt of an earlier commit. Under
  `user` the dispute and its cascade are the behavior the route header
  documents. The route test shows both: the dispute refused under
  `assistant`, then applied under `user` with the cascade. The source kind
  is the caller's own word, so the refusal binds a caller that sends its
  true kind (`commit-actor-cause-and-source-kind-are-caller-asserted`).
- Missing evidence: none for the ruling. Whether the preview shows the
  cascade is the question below (G2).
- Conclusion: resolved with answer: by #1500 a dispute of an approval, and
  its cascade, is the user's to file; the route refuses it from a model's
  class.

### Q: How is a deferred dependent's served visibility repaired?

- Sources examined: `admission.rs:1588-1594`, `:1595-1634`.
- Findings: validity is already withdrawn through the chain read; the
  served row is not rewritten; the comment names chunked repair as
  remaining work. No repair job was found in this pass.
- Missing evidence: a maintenance path that resumes deferred demotions.
- Conclusion: partial; the gap is documented in code and out of this
  catalog's surface.

### Q: Does the preview show the cascade a dispute on an approval causes (G2)?

- Sources examined: `PreviewRun::disposition`
  (`crates/daemon/src/kernel_routes/commit.rs:1007-1046`), `changes_to`
  (`commit.rs:544-549`), the route module header (`commit.rs:60-63`), the command
  usage (`packages/opencode-plugin/src/shared/memory-mark-command.ts:72`)
  and its test (`memory-mark-command.test.ts:295`), and PR A's
  `a_dispute_on_an_authority_bearer_copies_its_reason_onto_demoted_dependents`
  (`crates/daemon/tests/kernel_routes.rs#a_dispute_on_an_authority_bearer_copies_its_reason_onto_demoted_dependents`).
- Findings: the preview computes `current` and `projected` for the
  subject only and sets `visibility_changes` from that pair; dependents the
  commit demotes in the same `commit_seq` (asserted by the PR A route test)
  are not in the preview. OQ4-10 resolved to document the limit: the
  header says "the preview reports the subject's visibility only" and the
  usage says "The preview reports the named memory's visibility only; a
  dispute on an approval also demotes the memories that rest on it in the
  same commit."
- Missing evidence: none.
- Conclusion: resolved with answer: documented limit; the preview does
  not report the cascade.
