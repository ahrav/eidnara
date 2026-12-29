OUTSIDE explore: the prototype's sweep is asked at every composition (second commit): between two routes with different lists the first commit left a document captured under a list that no longer names it

## What I need

Nothing. This is an outside seat's finding for the lead. It corrects the prototype of `OUTSIDE-explore-rebuild-brings-back-a-gone-document.md`, where I had named this case as not tested.

## What I have

Seat h264 (explore, system), branch `eid-outside/eid-1/outside-h264-system`, x86_64.

**What I saw.** The prototype's first commit (`f4ae263e6`) swept the documents off the list once for a list and a store incarnation, after the memo that `stale_documents` keeps. I wrote the case I had left open as a test, `the_list_of_the_pass_that_composed_last_decides_between_two_routes` (`crates/daemon/src/source_capture_tests.rs`): two routes of one project whose bindings froze different lists, as an older session's harness and a newer one do. The newer list no longer names `docs/GUIDE.md` and its composition retires the row; the older route composes again and publishes the document at revision 2, which is right for a list that still names it; the newer route composes once more. On `f4ae263e6` the test failed at its last line (`cargo test --locked -p daemon --lib -- the_list_of_the_pass_that_composed_last_decides_between_two_routes`: 0 passed, 1 failed):

```
assertion `left == right` failed: the document stays captured under a list that no longer names it
  left: [("105d93d2180ff2e5c448070383c5e83771ca3004d74826fe146a3bc2e06d678a", "2")]
 right: []
```

So with the memo a document came back for good behind one composition of an older route, until the daemon started anew.

**The second commit.** `995d564d1`: the sweep is asked at every pass that composed its block, which is a session's start or a fold, and costs one read of the project's live document rows; the memo is gone. The prototype is now `crates/daemon/src/source_capture.rs` +62 -11 against the tip (it was +75 -11). The four tests pass, the one existing test that turned stays turned, `cargo test --locked -p daemon --lib -- source_capture`: 120 passed, 0 failed, 1 ignored; `cargo nextest run --profile ci -p daemon --all-features --locked --lib`: 4482 passed, 19 skipped; `cargo clippy -p daemon --all-targets --all-features --locked -- -D warnings` and `cargo fmt --all -- --check` clean.

**Measured again with the second commit's fixture** (the cells `oc-on-keep`, `pi-on-keep` and the projection's `oc-on-search-keep`, each once): the same as with the first commit. Live document descriptors behind the change: A, L in both harnesses (`documents_retired` 2); `evidence_meta` of the deleted and the de-listed document invalidated, of A and L live; the projection behind the change and behind `search.lifecycle.rebuild` holds A and L, with their text twice in `payloads.bytes`.

**What stays open** is what the earlier request named: capture turned off, the locked document, the artifact's hand-over to the collector, a document whose evidence a memory cites. One cost is new with this commit and I did not measure it: two open sessions with different frozen lists now retire and publish the document in turn, one commit each, at each of their compositions, for as long as both go on.
