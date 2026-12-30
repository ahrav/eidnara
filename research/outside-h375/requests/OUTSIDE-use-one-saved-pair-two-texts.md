OUTSIDE use: one saved pair, two texts: the resumed task prints `told: content` for a text it never used, under a second data root and behind the README's own way back

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h375 (use, usability; for the source's statement O3.2). Build: the default branch's tip `225fe36e0c`, host x86_64; the example `resumed_task` from the checkout (debug). Row t20: two daemons of a release build of the tip, each under a data root of the seat's own (`tip/data`, `tip2/data`). Row b1: the pinned build of release 1 under `contract/data`. Records written by the README's seeding statement. Runs at 22:06 and 22:13 UTC on 30 December; `~/research/outside/logs/pinned-run3.log`, `pinned-run4.log`, and the files `t20.*` under `~/research/outside/out/`.

**The sentence that a host relies on.** The example's result names in `told` "the word that the Read of the saved pair answered"; `content` there is the caller's action "Use the content; it is current at the revision asked for", and a host reads it as "the record I used is unchanged". The contract promises that much "within one store": "Within one store, a key and a revision of one source name one content, source kind and lineage". The state file names no store: it holds source, key, revision and query (94 to 130 bytes in this walk).

**Row t20: a second data root of the same build.** The same seeding statement but for its summary, sent under each root (project `p/c1`, name `c1`):

    tip root:   {"object_id":"mem_302f4c33d4347ee7da7ac03e253cf264","revision":1}   summary "the quay crane c1alpha was sold last year"
    tip2 root:  {"object_id":"mem_302f4c33d4347ee7da7ac03e253cf264","revision":1}   summary "the quay crane c1alpha was scrapped"

The key is equal: the seeding mode makes it from the project and the name (`crates/portable-gateway/src/seed.rs`, `commit_of`: a digest of the root, `put` and the name). The first start under the tip root saved `{"key":"mem_302f4c33d4347ee7da7ac03e253cf264","query":"c1alpha","revision":1,"source":"memory"}`. The second start, with `XDG_DATA_HOME` naming the other root:

    [t20.second-tip2-root] stdout: {"content":{"category":"FACT","rationale":"","summary":"the quay crane c1alpha was scrapped"},"key":"mem_302f4c33d4347ee7da7ac03e253cf264","label":"inferred","revision":1,"source":"memory","told":"content"}
    [t20.second-tip2-root] gateway log: ["c1","bound"] ["c2","content"]
    [t20.second-tip2-root] exit=0

and under the first root again the same line with "was sold last year". One pair, two texts, `told: content` for both, status 0 for both.

**Row b1: the README's way back, on one data root.** As the README's section on the pinned build gives it ("with the daemon stopped, copy `$contract/data/eidnara/context` whole with `cp -a`" ... "move its `context` away, put a copy of yours in its place"): a record put (revision 1, "leased to the yard"), the copy made, the record corrected (revision 2, "leased to the navy"), the first start of the task (it saved the key with revision 2), the copy put back, the record corrected anew (the seeding printed the same `{"object_id":"mem_068150a92fdfc71dde713de0684a6f60","revision":2}` as the first correction had). Then the task again:

    {"key":"mem_b6589f567f6c14240f8944d29cbbb22d","query":"b1romeo","revision":2,"source":"memory"}
    [b1.third-corrected-anew] stdout: {"content":{"category":"FACT","rationale":"","summary":"the dock b1romeo is leased to nobody"},"key":"mem_b6589f567f6c14240f8944d29cbbb22d","label":"inferred","revision":2,"source":"memory","told":"content"}

The task had used "leased to the navy" under that pair. Before the second correction the same start read `changed` and printed revision 1, "leased to the yard" (row b2, `pinned-run4.log`): there the host is told that something changed.

**The counts.** 2 of 2 arrangements in which one (source, key, revision) names two texts gave `told: content` with the text the task had not used, status 0, and no line on standard error. 0 of 2 are a fault against the contract's letter: the first is two stores, and "A store restored from a backup is outside version 1."

**The sentences.**

- The example's header, lines 7 to 8: "Both starts of one task have to name the same store, the same project behind the directory and the same principal. The task does not check that: under another binding the saved pair can read `missing` though its record stands." The run adds the case the sentence leaves out: it can read `content`, of another text.
- The README on the way back names what returns ("a retired or marked memory is found and read again, messages that you dropped wait again ...") and says nothing of a host that holds pairs from the later time: its pairs can name other texts once the store is written again.
- The contract, under what the host holds: "Only a Read that answers `content` confirms the text as current at the revision and in the state it read." That holds, and it is all a host has: no answer of Bind, Find or Read names the store, so a host cannot tell the two cases apart from the contract's answers.

**How likely.** For keys of the seeding mode, wherever one statement is sent under two roots (the README's own `"name":"first"` makes one key on every root of a build). For keys of the product's own writers less so: the memory tool makes them from the project's root, the session id and the tool call id (`packages/opencode-plugin/src/tools/eidnara-memory/execute.ts`, `derivedId`), so two stores share a key where one is a copy of the other, which is the way back, a second machine with a copied home, and a backup put back.

**What it means for the statement.** "The host rechecks access and fetches the current revision when needed" rests on the pair naming one thing. A host that keeps pointers and no text, as the example teaches, cannot notice that it asks another store: keeping no text is what the statement wants, and it is also what takes the host's only means of comparison away.

**What I would change.** (1) The header's sentence and the README's paragraph on the way back gain the case: "... can read `missing` though its record stands, or `content` of another text where the other store holds the same key, as a copy of this one does". (2) For the lead to weigh, no prototype here: a word in Bind's answer that names the store's lifetime (made at the store's first open, new behind a restored copy that is written again) would let a host hold it beside a pair; it is a new member, so a ruling.

**Limits.** Two arrangements, one run each; seeded keys alone. I made no copy of a store that a harness wrote.
