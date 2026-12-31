# own-references-govern-egress-and-no-other-holders

## Discovery trigger

[#2163](https://github.com/ahrav/eidnara/issues/2163): the Kernel folded an
ingest's class with every stored class of the digest and wrote the result onto
every row of it, whoever held it. So one project's `secret` hid another's own
record of the same bytes, with no word to either.

The definition that the guarantee rests on:

A holder is the value of the `project` term under which a reference was ingested.

## Evidence trail

- `crates/kernel/src/cas/ingest.rs#fold_classes` folds the declared class with the
  stored classes of the holder's rows of the digest, live and ended, and of the
  rows whose holder is not readable. What it owes is owed to the holder's rows
  alone. A stored class that is no text, as damage leaves one, is the strictest to
  the row's holder and nothing to another. An ingest that names no holder counts every row as its own, so it folds
  and writes the whole digest. For a row that the same batch wrote it takes the
  holder that the writer named, since the store reads none until the row's
  descriptor stands.
- `crates/kernel/src/cas/ingest.rs#fold_described_evidence` folds each row that a
  commit's descriptors name, once all of them stand. A release up to
  `2026.12.28.4` could be cut short between a row and its descriptor.
- `crates/kernel/src/admission.rs#fold_given` has the serving view ask the
  class of the record's own project beside that of a cited row which is not the
  project's. An earlier build let a record cite another project's evidence, and
  evidence with no readable holder is cited still. Such a citation is governed by
  the cited row's own class as well, whoever tightens it.
- `crates/kernel/src/evidence_holder.rs#holder_in` reads the holder from the
  operation key of the row's commit, and for the source publisher from the scope
  of the row's descriptor. The value is the project's alone: a principal's term
  is not read.
- A replay whose bytes stand under another digest than this build gives them has
  found a secret in what is stored. `fold_classes` then owes `secret` to every
  row of the digest, beside the provider permission each has.
- `crates/kernel/src/cas/read.rs#egress_facts_tx` folds the live rows that the
  asking project counts. A row of its own has the class of its ended ones. Where
  the answer rests on a row with no readable holder, the project's ended rows are
  read too, since no ingest of the project wrote onto that one.
- `crates/kernel/src/cas/ingest.rs#class_given_by` reads what a project gave the bytes, for the
  reader and the view, for a new row that cites evidence
  (`crates/kernel/src/slice/write.rs#cited_class`), for an admission by an
  observation (`crates/kernel/src/admission.rs#validate_trigger`), and for the
  bytes that an approval's chain cites
  (`crates/kernel/src/admission.rs#chain_cites_normal`).
- `crates/kernel/src/cas/forget.rs#forget_artifact_address` overwrites the
  digest of retired evidence behind an erase of the record it was published from.
  Such a row names the bytes no more and is no reference to them.

## Failure scenario

A fold by digest: a second project ingests a file of a shared dependency as
`secret`, and the first project's own record of that file is served no more. A
fold by holder over live rows alone: a project retires its `secret` reference,
ingests the bytes as `normal`, and a provider receives them.

## Timing windows and dependencies

The fold, its write and the new row are of one transaction under the store's
writer, so no reader sees the row ahead of its class. The rows of one batch are
written ahead of the descriptors that name their holders, in one commit.

## What a test must construct

Two holders with references to one digest under different classes, in both orders,
each asked through its own project; a third reference that names no holder, ahead
of both. For the ended reference: retire, delete or expire the stricter one, then
ingest a laxer one. For the crossing class: rows of two holders and of none on the
digest of a payload that an earlier build stored with a secret in it, and the
replay of one of their ingests. Expected classes are written from the policy; the
class that the fold returns is no oracle.

## Investigation log

### Q: Can a row with no readable holder carry one holder's class into another's fold?

- Sources examined: `crates/kernel/src/cas/ingest.rs#fold_classes`,
  `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs#o9_one_reference_with_no_holder_governs_both`.
- Findings: a holder's ingest never writes such a row. An ingest that names no
  holder folds every row, so behind a stricter reference it takes that class and
  writes it onto every holder's rows. The claim materializer makes such an
  ingest for a record whose scope names no single project
  (`crates/daemon/src/harness_sources.rs#check_scope_once`). The routes take a
  record's scope from the request's binding, so no route is known to write
  such a record.
- Missing evidence: none.
- Conclusion: resolved with answer: yes, where an ingest that names no holder
  comes behind a stricter reference; otherwise no.

### Q: Does a class outlive the erase of the record whose text it was given to?

- Sources examined: `crates/kernel/src/cas/forget.rs#forget_artifact_address`,
  `crates/daemon/tests/workspace_lifecycle/claims.rs#an_erase_takes_the_class_of_a_records_own_text_where_no_other_evidence_has_it`.
- Findings: where another reference of the holder had the bytes, it carries the
  class. Where none had, the overwritten row is the only one, and the holder's
  next reference has the class it declares.
- Missing evidence: none.
- Conclusion: resolved with answer.
