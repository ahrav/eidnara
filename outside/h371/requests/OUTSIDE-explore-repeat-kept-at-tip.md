OUTSIDE explore: a line of a listed tool's result is kept again by five roads, counted at e39478d2bd

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h371 (explore, system), host x86_64 (`uname -m`), for the source's statement O3.3. This is the count at the tip
that my bet named first: the README's paragraph "Some things of a listed tool are still kept in this version" says in
words what follows here in files and bytes. It is no new defect; it is the measure of the part of O3.3 that is unmet by
the product's own account, and the base of the prototype in `OUTSIDE-explore-repeat-prototype.md`.

**The run.** Default branch at `e39478d2bd`, plus one test file, commit `4b28335dc0` of
`eid-outside/eid-1/outside-h371-system` (`crates/daemon/src/transient_repeat_tests.rs`). Debug build of the daemon's
library tests on this host (96 cores), in the tree's own in-process harness (`handler_with_store_and_kernel`, the
route bound with `keeping(listed(&["vault"]))`, so memory capture and source capture are on), with the tree's own
search `found_below` (every file's raw bytes, every cell of every SQLite file, deflated cells inflated) and a count of
my own over raw bytes.

    H371_LABEL=tip H371_OUT=$HOME/research/outside/records/roads.tip.txt \
      cargo test -p daemon --lib --locked -- transient_repeat_tests:: --nocapture --test-threads 2

One scripted turn in Pi's rows and the same in OpenCode's. The listed tool `vault` returns six made-up lines. Each of
five lines then comes back word for word by one road; the sixth stands in the result alone. A pass is made ahead of
each request, as a harness makes one; the answers are offered for memory (`memory.capture`); a fold fires at 40 later
exchanges and one more pass follows.

| road | what repeats the line |
|---|---|
| c | the first answer calls `bash` with `echo '<line>'`; the result of that call prints the line |
| a, later step | the next step of the same turn says "The vault says: <line>." |
| a, later call | that step calls `bash` with `echo '<line>' >> notes.txt` |
| b, f | a later step calls `read` (not listed) on a saved copy; its result prints the line |
| a, next turn | the answer to the person's next message says "The last line was: <line>." |

**What I saw, word for word** (`~/research/outside/records/roads.tip.txt`; paths shortened, `store.db` is
`data/eidnara/context/store.db`, `made_copies` is the tree's own copy of each publication that a fold retains):

    tip|pi|listed|only-in-result|raw_files=0|raw_hits=0|places=0|summarizer=false|
    tip|pi|listed|c:first-answers-call-echoed|raw_files=2|raw_hits=2|places=4|summarizer=true|store.db ; store.db:made_copies.payload inflated ; store.db:tags.source_bytes ; kernel/artifacts/objects/5c/..
    tip|pi|listed|a:later-step-says|raw_files=2|raw_hits=3|places=5|summarizer=true|store.db ; store.db:made_copies.payload inflated ; store.db:memory_capture_jobs.text ; store.db:tags.source_bytes ; kernel/artifacts/objects/ea/..
    tip|pi|listed|a:later-call-is-given|raw_files=0|raw_hits=0|places=1|summarizer=true|store.db:made_copies.payload inflated
    tip|pi|listed|b,f:unlisted-tool-prints|raw_files=2|raw_hits=2|places=4|summarizer=true|store.db ; store.db:made_copies.payload inflated ; store.db:tags.source_bytes ; kernel/artifacts/objects/0c/..
    tip|pi|listed|a:next-turn-says|raw_files=2|raw_hits=3|places=5|summarizer=true|store.db ; store.db:made_copies.payload inflated ; store.db:memory_capture_jobs.text ; store.db:tags.source_bytes ; kernel/artifacts/objects/30/..
    tip|pi|listed|control:unlisted-line|raw_files=2|raw_hits=2|places=4|summarizer=true|store.db ; ...
    tip|opencode|listed|only-in-result|raw_files=0|raw_hits=0|places=0|summarizer=false|
    tip|opencode|listed|c:first-answers-call-echoed|raw_files=3|raw_hits=8|places=5|summarizer=true|store.db ; store.db-wal ; store.db:made_copies.payload inflated ; store.db:tags.source_bytes ; kernel/artifacts/objects/5c/..
    tip|opencode|listed|a:later-step-says|raw_files=3|raw_hits=12|places=6|summarizer=true|store.db ; store.db-wal ; store.db:made_copies.payload inflated ; store.db:memory_capture_jobs.text ; store.db:tags.source_bytes ; kernel/artifacts/objects/ea/..
    tip|opencode|listed|a:later-call-is-given|raw_files=0|raw_hits=0|places=1|summarizer=true|store.db:made_copies.payload inflated
    tip|opencode|listed|b,f:unlisted-tool-prints|raw_files=3|raw_hits=6|places=5|summarizer=true|store.db ; store.db-wal ; store.db:made_copies.payload inflated ; store.db:tags.source_bytes ; kernel/artifacts/objects/0c/..
    tip|opencode|listed|a:next-turn-says|raw_files=3|raw_hits=6|places=6|summarizer=true|store.db ; store.db-wal ; store.db:made_copies.payload inflated ; store.db:memory_capture_jobs.text ; store.db:tags.source_bytes ; kernel/artifacts/objects/30/..

The counts. The line that stands in the result alone: 0 files, 0 places, in both harnesses, so the gate holds for the
result itself. Each of the five roads keeps its line in both harnesses: 5 of 5 in a request to the summarizer
(`summarizer=true`: a persistent prompt and, through the fold's publication, a summary's source), 4 of 5 in raw bytes
of 2 files (Pi) or 3 files (OpenCode, the write-ahead log too), 4 of 5 in `tags.source_bytes` (the session's stored
history) and in a published source object under `kernel/artifacts/objects/` (capture of sources), 2 of 5 in
`memory_capture_jobs.text` (the queue from which the harness's model reads memories). The later call's line stands in
the fold's publication alone, since a call's argument is kept by what the summarizer is shown of it. A line is 36 to
41 bytes; the raw hits are 2 to 3 a road in Pi (72 to 123 bytes) and 6 to 12 in OpenCode.

`a_repeat_of_a_listed_result_is_kept_nowhere` of the same file fails on this build, naming the five roads:

    "c:first-answers-call-echoed: 2 files, {...store.db, ...made_copies.payload inflated, ...tags.source_bytes, kernel/artifacts/objects/5c/e508e2..}, summarizer: true"
    "a:later-step-says: 2 files, {..., ...memory_capture_jobs.text, ...}, summarizer: true"
    "a:later-call-is-given: 0 files, {"data/eidnara/context/store.db:made_copies.payload inflated"}, summarizer: true"
    "b,f:unlisted-tool-prints: 2 files, {...}, summarizer: true"
    "a:next-turn-says: 2 files, {..., ...memory_capture_jobs.text, ...}, summarizer: true"

**For the statement.** O3.3 names persistent prompts, outputs, capture and summaries. In these five cases content of a
source that the person's configuration calls transient stands in each of them. The README says so ("is kept as any
text is, and it can go into a summary or a memory"), so no sentence of the documents is contradicted; the statement of
the source is not met.

**Where it stands in the code.** The gate knows a transient block by two things: the name of a result's tool
(`TransientTools::marks`, `crates/daemon/src/transient.rs`) and the place of the first answer
(`TransientAnswers::of`). The door is one line, `flat.transient = tools.marks(&flat.wire) ||
ingress.answers.hold(&msg.mid, index)` in `crates/daemon/src/wire.rs`. Nothing there looks at what a block says.

**Limits.** One run a cell here; the result table names the repeats of the run on the same build. The in-process harness with the tree's fake summarizer, not a real Pi or OpenCode; the rows are the
shapes that the tree's own transient tests use. The unlisted arm of the same run holds every line at every road, which
shows that the search sees each place; it cannot show each road apart, since the unlisted result itself holds all six
lines. No digest of a repeating block was searched for.

**What I would change.** The prototype and its price are in `OUTSIDE-explore-repeat-prototype.md` and
`OUTSIDE-explore-repeat-reach.md`.
