OUTSIDE use: in an open session a `git checkout` rewrites the head of the request, so the conversation behind it reaches the provider as new at every branch switch; no document says so

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h206 (use, usability), bet "That rule was for the other branch": a mark that follows the work tree's files and flips at a checkout, and what the flip costs a session that is open. Build `0cc9d3251c` of the default branch, installed by the README's steps on this host (x86_64), Pi 1.10.0, OpenCode 1.19.6, a scripted model behind my proxy, a made-up repository `tidewater` (one copy a harness). Evidence: `research-outside/h206-other-branch/runs/t13-pi-block-changes-under-open-session.txt` and `t13-oc-block-under-open-session.txt` on `eid-outside/eid-1/outside-h206-usability`.

**The run.** One session stays open; between two of its turns I run `git checkout` in a shell, as a person does to look at another branch. For each turn I take the `<project-memory>` block of the request at my proxy and hash it, and I read the daemon's own log.

Pi, opened on `quibble-lint` with a clean tree (requests 171 to 177):

| Turn | Before it | Block | The daemon's log |
|---|---|---|---|
| 1 | | sha256 `9c81c80aaed75d97`, 20 lines, 2,467 bytes | |
| 2 | `git checkout ledger-v2` | `575cbeef77f804d4`, 17 lines, 2,231 bytes | `first_divergence session=01a2bdbe-… {"index":0,"block_id_old":"eidnara_m0#0","block_id_new":"eidnara_m0#0","kind":"content_changed","approx_token_depth":0}` |
| 3 | `git checkout quibble-lint` | `9c81c80aaed75d97` again | the same line again |
| 4 | nothing | `9c81c80aaed75d97` | none |

What moved are the file lines, not the rules: on `quibble-lint` the block opens with `<CHANGED_DOCS …>` / `docs/FLAGS.md (changed 2026-12-28)` and the `NAMED_FILES` lines `tools/quibble.toml (… last changed 2026-12-28T17:00Z)` and `docs/FLAGS.md (… last changed 2026-12-28T16:57Z)`; on `ledger-v2` it has no `CHANGED_DOCS` and the lines `docs/FLAGS.md (… 2026-12-20T10:00Z)` and `src/ledger/v2/schema.sql (… 2026-12-20T10:00Z)`. The seven rules are the same in all four. A first session of the same kind (requests 161 to 169) gave the same: two turns with no checkout between them share one hash, each checkout brings another.

OpenCode, opened on `main` (requests 180 to 186): turns 1 and 2 `559f75466244b961` (14 lines); behind `git checkout ledger-v2` `5548e431d0513142` (11 lines: the `CHANGED_DOCS` element is gone); behind `git checkout main` `559f75466244b961` again; and the daemon logged the same `first_divergence … "index":0 … "approx_token_depth":0` at each of the two.

Count: 6 checkouts under three open sessions, 6 of 6 next requests diverged at token depth 0; 4 pairs of turns with no checkout between, 0 of 4 diverged.

**What it means.** In both harnesses the block stands in the first message of the conversation (byte 37 of the messages, behind an empty `<session-history>` element, in Pi's request 177 and OpenCode's request 186), and everything typed and answered since stands behind it. A provider's prompt cache holds a request up to its first changed byte. So after each checkout the whole conversation of the open session is written to the cache again and billed as new input, once on the way out and once on the way back. The README names this cost for one cause: "the block is built anew for the next request after another session has added to it, and the provider's cache of the conversation is written once more then". It says of the other case that "an open session keeps its block while every line in it still stands". A checkout is neither in the document: the rules all stand, and the block changes all the same, because its file lines are read from the work tree at every request. With a line-end attribute in the repository the file's minute moves at every switch (my finding on the file times), so there even a round trip to the same branch does not come back to the same bytes.

**What I did not measure or read.** The remote holds branches named `eid/eid-1/1471-one-block-standing` and `eid/eid-1/2072-updated-while-open`; by their names they may touch when a block is rebuilt, and I did not read them, since they are tickets in work. My model is a script and has no cache, so I have the changed bytes and the daemon's `approx_token_depth: 0`, and no bill. The size of the cost is the session's length: at the 3,000 tokens of my sessions it is nothing, at a folded session's tens of thousands it is a full write of them at each switch. One run a harness.

**What I would change.** Either hold the file lines for the life of a session, as the rules are held (a session that began on one branch then keeps a file line of that branch, which is no worse than keeping its rules), or put the two file elements behind the cached part of the request. Neither takes an element away (`docs/DECISIONS.md`, D19, keeps `CHANGED_DOCS` on for a measured gain). In either case one sentence in the README where it speaks of the cache: a checkout that changes a listed file or document changes the block.
