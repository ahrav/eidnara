# kd-p13-added-memory-told-once-beside-a-held-block

## Discovery trigger

#1991 let a session that Eidnara folds keep its block across an epoch, behind a
switch that was off: a memory that another session stored would have reached such
a session at its next rebuild alone. #1993 turns the switch on and tells the
session of each memory that joined. Surface: daemon and store.

A reference by name holds at the current head.

## Evidence trail

- What joined is the difference of two lists: the memories of the block that the
  pass's own read composes, less the lines of m0's inventory
  (`crates/daemon/src/canonical_memory.rs#beyond`). The read is the pass's own,
  for its own project and its own reader, and it leaves out the statements that
  capture stored from the session's own messages
  (`crates/daemon/src/canonical_memory.rs#capture_session`), so none of those can
  be told. A file that the block names is no memory.
- The element rides the stored hint of the user's message. The pass that decides
  that hint appends the element and scans the whole text
  (`crates/daemon/src/transform.rs#apply_once`), as the commit scans it, so the
  deciding pass and the next one serve the same bytes. A hint is decided once for
  a message, and a deferred one takes no element, so a retried pass tells nothing
  twice.
- The commit of that pass lists what it told: the digests join the inventory's
  lines, with the count, the bytes and the id of the text block
  (`crates/daemon/src/canonical_memory.rs#tell`). The hold's check then reads the
  told lines as it reads the block's own.
- A pass serves the elements of the listed hints under the hold's conditions and
  cuts the element out of every other hint it loads
  (`crates/daemon/src/transform.rs#cut_added_memories`).
- A forget leaves the block's own lines in the inventory. The hints that were
  listed and are no more are read by session and rewritten in the same commit
  (`crates/daemon/src/transform.rs#forgotten_hints`), also where the message left
  the window. A hint in which a mask left no whole element is rewritten to the
  empty decision (`crates/daemon/src/memory_render.rs#without_added_memories`).
- A HARD freezes an inventory with no told line, so the same comparison rewrites
  the hints whose rows it composed into its block.

## Failure scenario

A user corrects a rule in one session. The other open session was told the old
words. An element that no list names is served on in every later request, and the
model follows the rule that the user took back.

## Timing windows and dependencies

- A memory that is stored while a turn runs is beyond the inventory at the next
  request of that turn, which ends with a tool's result and takes no element. It
  waits for the next typed message.
- Behind a daemon restart, or in a session that was closed and opened again, the
  daemon does not know whether it served the last message. A pass whose read
  holds a line that joined composes m0 anew with it.
- Between the read of a pass and its commit another pass of the session can
  commit. The compare-and-swap on the session's row then refuses this one, with
  its list and its hints, and it runs again.

## What a test must construct

A session of each native profile whose m0 is held; rows that join, are corrected
and are retired between passes; a SOFT that extends coverage over the message
that carries an element; a revert; a reset, which takes the inventory and leaves
the hints; a move to another project whose read shows each line of the old one,
so that the project alone tells the two apart; a read past each bound.

## Investigation log

### Q: Can the list tell every state of an element from every other?

- Sources examined: the tests that `existing-checks.md` lists for this record.
- Findings: Yes for the states constructed. An element is served where the
  inventory lists its block and the pass composes for that inventory's project;
  every other element is cut. A session that moved keeps its list until the HARD
  and serves none of it; a session whose inventory a reset took serves none
  either, and its next commit rewrites the hints that hold one. No mark of the
  block on the element was needed.
- Missing evidence: None.
- Conclusion: resolved with answer.

### Q: What becomes of an element in a hint outside the window behind a reset?

- Sources examined: `reset_session` in `crates/memory-store/src/lib.rs`, which
  clears the core and keeps the `user_hints` rows.
- Findings: No inventory lists the element any more, so no pass serves it. The
  first pass behind the reset composes m0 anew, reads the hints of the session and
  rewrites each that holds an element, also outside its window. A session whose
  harness folds from then on takes the additive path, which reads no hint: its
  rows keep the text and are served by nobody, until Eidnara folds it again.
- Missing evidence: None for the folding path.
- Conclusion: resolved with answer.
