OUTSIDE use: the file that `workspace export` writes is described in no published document: its form, its first and last line and the check of its digest stand in a source comment alone

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h439 (use, ergonomics), host x86_64 by `uname -m`, for the source's statement O3.1. Release build of the default branch at 92e7843059a468ee462ce5c7177fbfa0b19b807f, installed by the README's Install block. The file is the one place where an operator reads what the store holds of a memory's provenance (the `lineage`, the `source_kind`, the digests of `own` and `author`, which text replaced which, and each line's `state`), and the README tells the operator to "carry the file" to another data root (line 1819). A small finding: the documents' gap, with the check that closes it for a reader.

**What I saw (`outside/h439/x/*.mem`, `out/export-digest.log`).** Each of the twelve files that the seat's exports wrote begins `{"form":"eidnara-workspace-memory","version":1}`, holds one JSON line for each revision, and ends with a line such as `{"lines":4,"sha256":"d1193694f48130aacbf14f2f593c788ce79e3d08091953efaf6bcaeed2d75721"}`. The operator's line on standard output says `"records":2,"revisions":4`; the word `lines` and the digest are in the file alone.

**What the documents give.** In the README at the tip, `grep -c` finds `eidnara-workspace-memory` 0 times and `"lines"` 0 times; its section "Handing one workspace's memory to another data root" (lines 1813 to 1829) says what the file carries and leaves out, in words, and does not say that the file is JSON lines, what its first and last line are, or how to check it. `docs/portable-contract.md`: 0 and 0. `docs/host-wire-protocol.md`, Section 7.23, states the rows of the daemon's answer and does not hold the word `file`. The form stands in the comment at the head of `crates/portable-gateway/src/memory_file.rs`: "The first line names the form and its version, the last holds the number of revisions and a digest", and at `written`: "The digest in its last line is the SHA-256 over the bytes of every line before that one, each with its line feed."

**The check, by trial.** `head -n -1 FILE | sha256sum` gives the digest of the last line: 4 of 4 files tried (`w-arch.mem`, `w-exp.mem`, `w-corr.mem`, `w-own.mem`), with `lines` equal to the number of revisions that the operator's line printed.

**For O3.1.** For the statement, the provenance is in the file: each line carries its `lineage` and `source_kind`, a correction carries `replaces`, and a record kept for one person carries `own` and `author` as digests. What is missing is the reader's side: a person who carries the file cannot tell from a published sentence whether it arrived whole, and one member's meaning is misleading without the comment: `"state":"live"` stands also on a rejected approach past its expiry (`OUTSIDE-use-an-expired-approach-is-counted-exported-and-read.md`).

**What I would change.** Three README sentences in that section: that the file is JSON lines, one for each revision between a first line that names the form and a last line with the number of revisions and a digest; the shell line that checks it; and that a reader of another version refuses the file. The ticket that brings the reading command (#2304, in work) is the natural place.

**Limits.** One build; twelve files of at most 4 revisions each; the reading command is not in this build, so no file was read back.
