OUTSIDE explore: a row's name is hashed from the answer it withholds

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h382 (explore, system), for the source's statement O3.3. Host x86_64 (`uname -m`). Default branch at `33bded449b`; the tests stand on `eid-outside/eid-1/outside-h382-system` at `79d092b482` (`crates/daemon/src/outside_h382_tests.rs`), in the daemon's own in-process harness, debug build.

**What I saw.** A row of OpenCode that holds no id of its own is named by the decoder: `opencode-hash-` and 24 hex characters of a SHA-256 over the whole row but for the results of listed tools (`message_key`, `crates/daemon/src/codec/opencode.rs:154-166`, which calls `TransientTools::without_results`). The name becomes the message's `mid` and so a key of the session's rows. The tree already holds that no part of the name comes of a transient result (`a_message_without_an_id_is_named_by_nothing_of_a_transient_result`, `crates/daemon/src/transient_tests.rs:1705`). The row that answers such a result is withheld whole, text, reasoning and call arguments, and its name is still hashed over all of them. So the store keeps 96 bits of a digest of a transient answer, as a key.

**The run.**

```
cargo nextest run --profile ci -p daemon --lib --locked outside_h382
```

on `79d092b482`, word for word:

```
FAIL [   0.186s] (1/3) daemon tests::outside_h382_tests::a_message_without_an_id_is_named_by_nothing_of_a_transient_answer
    assertion `left == right` failed: the key of a withheld answer's row is a function of what the answer says
      left: "opencode-hash-1515084b1ff0ee17ecbc8396"
     right: "opencode-hash-b98e3de5d6766a218b9d3125"
PASS [   2.172s] (2/3) daemon tests::outside_h382_tests::the_id_of_an_unnamed_call_of_an_answer_stands_nowhere_below_the_data_home
FAIL [   2.372s] (3/3) daemon tests::outside_h382_tests::the_name_of_an_unnamed_answer_stands_nowhere_below_the_data_home
    assertion `left == right` failed: without an id
      left: {"data/eidnara/context/store.db-wal: the hash in the id opencode-hash-30989f86406644d5beeba51a", "data/eidnara/context/store.db:block_identities.mid: the hash in the id opencode-hash-30989f86406644d5beeba51a", "data/eidnara/context/store.db:made_copies.payload inflated: the hash in the id opencode-hash-30989f86406644d5beeba51a", "data/eidnara/context/store.db:tags.block_id: the hash in the id opencode-hash-30989f86406644d5beeba51a"}
     right: {}
Summary [   2.388s] 3 tests run: 1 passed, 2 failed, 4883 skipped
```

The first test plays one window twice with `vault` listed: the user asks, the model calls `vault`, and a second assistant row without an id answers with "amber maps" in one run and "silver map" in the other (equal lengths). In both runs the answer's one block keeps the fixed word in the place of its digest (the test asserts it first, and that assertion passes), so the daemon does hold the row for a transient answer; the two rows get two names. The third test plays the same window through a turn, forty exchanges, a fold and one more pass with every consent on, and searches every file and every cell below the data home: the hash stands in 4 places (the store's `block_identities.mid`, `tags.block_id`, the fold's retained publication, which the tree's rig copies as `made_copies.payload`, and the write-ahead log). The same row with an id of its own leaves 0 places for the answer's text, its SHA-256 and the name (the control inside the test passes). The text of the answer itself stands in 0 places in both.

**The second id that is made of content, measured and clean.** A call part without a call id gets `synth-tool-<ordinal>-<part>-<tool>-` and 12 hex of a hash of its arguments (`synth_tool_id`, `crates/daemon/src/codec/json.rs:72`, called at `codec/opencode.rs:640` and `codec/pi.rs:1110`). For a call of a transient answer that is a digest of withheld arguments. The second test plays it in OpenCode through the same turn, fold and pass: the id is served once, and the hash, the arguments and their SHA-256 stand in 0 places below the data home and in 0 requests to the summarizer. I did not play Pi's form of it, and no run of mine made a log line that prints a block id or a call id (the lines at `transform.rs:8733` and `13608` do).

**For the statement and against it.** Against: one case in which a digest of transient-only content stands in a persistent place. The sentences that the run contradicts: README, Configuration, "Eidnara writes no text and no digest of such a tool's result, or of the model's first answer to a request that carried it: not into the session's stored history, a summary, a captured source, a memory, a log or a temporary file"; `docs/host-wire-protocol.md`, "The daemon neither writes nor summarizes that content, and writes no digest of it"; `docs/portable-contract.md`, "The daemon writes neither the content of a transient answer, including reasoning and call arguments, nor a digest of that content under the data root"; `assets/eidnara.schema.json`, `retention.transient_tools`, "No text and no digest of such a result, or of the model's first answer to a request that carried it, is stored". For: the synthesized call id is not kept.

**Limits.** The case needs an assistant row of OpenCode that carries neither `info.id` nor `id`. OpenCode's own messages carry `info.id`, so a plain OpenCode session does not reach it; I did not run a real OpenCode. The documents know such rows (README, "A plugin that gives its text no id or one of its own ... is not noticed"; the tree's own test for the result). Pi refuses a row without an id (`classify_row`, `codec/pi.rs:311`). The digest is 96 bits over the canonical row, so one who holds the store and can guess the row whole can confirm the guess; it gives back no text.

**What I would change.** Name a row without an id from what an answer would leave of it: in `message_key`, on a route that lists any tool, hash an assistant row behind the same cut that `TransientAnswers::cut_from` makes of an answer's row (its tool parts without their arguments, and nothing that the model said), beside the cut of results that stands there. The name is then a function of nothing that the rule withholds, for a result and for an answer alike, and the first and third tests pass. The price: two assistant rows without ids that differ in nothing but what the model said get one name. A prototype of this follows on the branch; this request is filed at once, and the result note names the commit.

**How it was found.** By the seat's census of the readers of a window's content (the bet): a helper traced the codec's readers and named `message_key` as the one that hashes a row whole; I had met it reading `TransientTools::without_results`. The census table is filed as its own request.
