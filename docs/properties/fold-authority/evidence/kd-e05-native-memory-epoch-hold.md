# kd-e05-native-memory-epoch-hold

<!-- line anchors: pinned -->

## Discovery trigger

The maintainer's ruling on E3 PR B, round 1 (decision 1 and its B1 table),
splits the proof from the delivery and asks that the catalog restate KD-E02
with its successor in the change whose behavior it states; the ruling on B1's
round 1 records each line as it is shown. #1565 keeps a native m0 across a
project-memory epoch; the change that adds this record proves that hold from
the pass's own read by the digest of each line, with no second kernel read
and no kernel-history stamp. Surface: daemon and store.

Every line reference below is verified at the head of the change that adds
this record. A reference by name holds at the current head.

## Evidence trail

- The additive HARD freezes the `m0-inventory` unit beside m0 and m1
  (`crates/daemon/src/transform.rs#apply_additive_only`, which adds
  `crates/daemon/src/transform.rs#m0_inventory_unit`).
  The unit holds the project, the oversized mark and the digest of each line
  the block renders for a stored object
  (`crates/daemon/src/canonical_memory.rs:40`), and since #1993 that of each
  line on a changed rule of the session's own
  (`crates/daemon/src/canonical_memory.rs#telling`), so no path or text
  stands in it for the store's redaction to rewrite. Two lists of ids stand
  there as well: the object ids of the session's own statements, and since #1993
  the ids of the text blocks whose hints told a memory. The store scans the
  whole unit; a block id that a mask changed would match no hint, so its element
  would be served no more, and the text would stay in the stored hint. No id that
  the scan rewrites is known. An inventory an earlier
  build stored has no `lines`, so `m0_inventory`
  (`crates/daemon/src/transform.rs#m0_inventory`) reads none.
- A line's digest is the first eight bytes of SHA-256 over a domain tag and
  the length-framed category, object id and text; a `NAMED_FILES` line's is
  its path under a tag of its own (`canonical_memory.rs:66-92`). The text
  is the line as the read hands it to the trim, with every lead, contest,
  quoted report, replacement and day in it and the mark of a record kept for
  one principal (`crates/daemon/src/canonical_memory.rs#PRINCIPAL_MARK`, since
  #2277), less each trailing ` [<minute>]` of a user statement
  (`proven_content`, `:99`), since #2277 behind that mark as well
  (`crates/daemon/src/canonical_memory.rs#proven_content`;
  `named_files::is_recorded_minute`, `crates/daemon/src/named_files.rs:1053`).
- `injectable_snapshot_with` records the digest of each line it hands the
  trim (`canonical_memory.rs:1454-1455`), and `read_at_tip` adds the path of
  each other file `named_files::delivered` finds among the 32 it checks
  (`canonical_memory.rs:665`; `named_files.rs:981`).
  `CanonicalMemorySnapshot::shows` (`canonical_memory.rs:278`) requires each
  digest of the inventory among them.
- `read_at_tip` captures its tip with the kernel incarnation
  (`canonical_memory.rs:603`), uses that commit for every component read,
  and requires the same incarnation after the block-order marks, its last
  kernel query (`:654`, `:667`). A mismatch withholds the read.
- `apply_additive_only` checks the hold on every native pass with an
  available read after a `Canonical` freeze and a listed inventory
  (`crates/daemon/src/transform.rs#memory_epoch_hold`). An m0 with no readable
  inventory rebuilds on every profile, and a native m0 that holds kernel memory
  rebuilds under a withheld read
  (`crates/daemon/src/transform.rs#apply_additive_only`). `apply_once` checks it
  on every folding pass of a primary `pi` or `opencode-aisdk` session under the
  same conditions.

## Failure scenario

A hold the read does not prove keeps text the user retired or hid, or a line
a kernel restore changed. A HARD the read does not need rewrites the prompt
from its first row while signed thinking is in flight, and a provider that
binds signed thinking to its prefix rejects the request.

## Timing windows and dependencies

- A restore that completes between the component reads of one read changes
  the incarnation, and the read is withheld.
- A restore or a daemon restart between passes reaches the next pass through
  that pass's read. The digests depend on no open or restore generation, so
  a reopen of the same kernel holds m0.
- Another session's file use moves a listed line's count, day and record;
  the path stays eligible, and m0 holds with the line it was composed with.
- A file list that fills or empties dates the user's statements or takes the
  minute off again; the minute is outside the digest, so the minute alone
  leaves m0 held.

## What a test must construct

A native session over a real kernel whose m0 holds a verified memory row or
a capture statement; a later write, a retirement, a hide, a correction and a
contest; kernel backups that keep a statement's id and revision with other
text, lead or lineage, and one with the same statement; a daemon restart that
reopens the kernel; other sessions' records of project files, nine of them,
and two paths the redactor rewrites side by side; a restore at each of two
deterministic cuts inside one read.

## Investigation log

### Q: Does a daemon restart still force a HARD?

- Sources examined: `a_daemon_restart_keeps_native_pi_m0_while_the_reopened_kernel_shows_its_facts`
  (`crates/daemon/src/pi_native_serving_tests.rs:1600`).
- Findings: No. The pass after a restart is `SOFT+` with every row as
  before. At `970271c1a` the same test takes the HARD, because the history
  stamp of the reopened kernel differs.
- Missing evidence: None.
- Conclusion: resolved with answer.

### Q: Which changes to a held line rebuild m0?

- Sources examined: `a_restore_that_changes_a_statements_text_or_lead_mark_alone_rebuilds_native_pi_m0`
  (`pi_native_serving_tests.rs:1866`);
  `a_restore_that_changes_only_a_quoted_reports_text_rebuilds_native_pi_m0_once`
  (`:2009`);
  `a_read_shows_each_line_it_hands_the_trim_by_its_digest`
  (`crates/daemon/src/canonical_memory.rs:3786`).
- Findings: At the pass, a restore that changes the line's text, its lead,
  its lineage where that takes the lead mark off, or its quoted report's text
  takes the HARD; a restore of the same statement or report holds. The read's
  test shows that a change of the line's category or id alone leaves it
  unshown, and that a statement with or without its recorded minute holds.
- Missing evidence: a pass that changes a line's category or id alone.
- Conclusion: resolved with answer.

### Q: Which file lines does the hold prove?

- Sources examined: `pi_native_serving_tests.rs:1692`, `:1808`, `:2110`,
  `:1778`; `named_files::delivered`.
- Findings: A file is proven by its path while its records are eligible,
  whatever its place among the eight lines. A newer use on another day, a
  ninth file and a file at rank 32 of the paths the read checks hold; a
  removed file and a file at rank 33 take the HARD. The digests pass the
  store's redaction as written.
- Missing evidence: a named-file record hidden or of another sensitivity, at
  the hold.
- Conclusion: resolved with answer for the constructed cases.
