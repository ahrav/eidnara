# Kernel egress: fault and enabling-state map

Base: the #2163 branch at `c838345745`. One record,
`own-references-govern-egress-and-no-other-holders`.

## Fault classes and availability

| Fault class | Availability | Seam |
| --- | --- | --- |
| The order of two holders' references | available, in process | `KernelStore::ingest_artifact_held_by` with two `ProjectScope` values, each asked through its own; on the routes, two project roots on one data root. |
| A reference that names no holder | available, in process | `KernelStore::ingest_artifact`; a publication whose scope names a set of projects or none. |
| An ended reference | available, in process | A retirement, `KernelStore::delete_artifact`, and `KernelStore::expire_harness_captures` with a stated time; an erase on the routes. |
| A restart | available, in process | The store is dropped and opened again on the same root. |
| Rows of one batch ahead of their descriptors | available, in process | `KernelStore::ingest_exact_artifacts_held_with`. |
| What an earlier build or release stored | constructed in tests alone | A second SQLite connection writes an earlier fold's class or a citation of another project's row; `committed_by_the_build_before` in `crates/kernel/tests/kernel_cas.rs` puts an earlier scanner's bytes under a committed row; the publisher's two commits are cut between them by `crates/daemon/src/harness_sources.rs#set_before_descriptor_commit_for_test`. No route reaches these states at this head. |
| Damage to a stored row | laid by hand alone | A second connection writes a class that is no text, or a commit sequence on which a row's two copies differ. |
| A refused or interrupted write inside the fold's transaction | available, in process, at the commit and at a descriptor's insert; at the fold's own statement in unit tests alone | With a holder named, `crates/kernel/tests/kernel_evidence_holder.rs#a_held_batch_names_a_full_device_under_each_of_its_commits` fails the log's writes under each commit of a held batch, the batch's own among them, and `crates/daemon/tests/evidence_holder.rs#refused_commit` has a trigger refuse an insert that names the evidence inside a held publication's commit. The trigger ahead of the `classify` statement stands in the unit tests of `crates/kernel/src/cas/ingest.rs` alone, over the store's writer, which no test outside the crate reaches, and those ingests name no holder; `KernelStore::ingest_artifact_with_fault_for_test` names none either. |
| Two ingests at once | not constructed | The store hands out one writer, so two folds run one behind the other; no check starts two holders' ingests together. |
| A lost message, a clock | not applicable | The fold sends nothing and reads no clock; an expiry takes its time as an argument. |

## Required faults of the record

| Required fault or enabling state | Constructed by |
| --- | --- |
| Two holders with live references to one digest under different classes, in both orders | `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs#o9_matrix_split_over_two_holders`; `crates/daemon/tests/portable_gateway/bytes_in_common.rs#another_holders_reference_changes_no_answer_and_writes_no_change` |
| A reference that names no holder beside them | `crates/kernel/tests/kernel_proofs/obligations/o9_egress.rs#o9_one_reference_with_no_holder_governs_both` |
| A retired, a deleted and an expired stricter reference | `crates/kernel/tests/kernel_cas.rs#a_holder_cannot_lower_its_own_class` |
| A payload that an earlier build stored and in which this build finds a secret | `crates/kernel/tests/kernel_cas.rs#only_a_secret_found_in_stored_bytes_crosses_holders` |
| A row that an earlier build's fold left stricter than its holder declared | `crates/kernel/tests/kernel_cas.rs#old_rows_govern_their_own_workspaces_new_references` |
| A publication that an earlier release cut short between its two commits | `crates/daemon/tests/evidence_holder.rs#a_row_cut_short_takes_its_projects_class_with_its_descriptor` |
| A record that cites a row which is not its project's | `crates/daemon/tests/kernel_routes/class_by_holder.rs#a_record_that_rests_on_another_projects_evidence_follows_its_class` |

## Coverage checks to add

No marker is owed: the record is `always`, and a named test constructs each
required state. Four enabling states stand that no check constructs. Each is a
set of preconditions and not the violation, so a check of it passes on a correct
build:

1. Two holders of one digest, and one holder's tightening refused inside its
   commit: both holders' classes and answers stand as before. The two tests
   that refuse a held write (the row of a refused write, above) read that
   nothing was committed and that the write is stored when it is sent again;
   neither has a second holder or a row to tighten, and neither reads a class.
2. Two holders' ingests of one digest started together on one store: each
   holder's rows carry its own strictest class, whichever writer comes first.
3. A row stored under a scope that names a set of projects, beside a stricter
   reference of one of them to the cited bytes: the class it is stored at.
4. An ingest that names no holder, at a lax class, behind one holder's
   stricter reference and another's laxer one, in the Kernel and through a
   publisher under a scope of two projects: the second holder's rows, answers
   and `classify` changes.

## Leverage, by the cheapest valid oracle

1. `o9_matrix_split_over_two_holders` is the cheapest: one store in process,
   and its expected classes are written from the policy, apart from the fold.
2. `another_holders_reference_changes_no_answer_and_writes_no_change` of
   `kernel_cas.rs` reads the change log, which no verdict shows; the holder's
   own stricter reference is its control.
3. The checks over states laid by hand are cheap, and their oracle holds as
   far as the laid row equals what an earlier build left.
4. The gateway's comparison in `bytes_in_common.rs` costs the most. Its
   control is a data root that never held the other's bytes, and the test
   holds that control to a written table.
