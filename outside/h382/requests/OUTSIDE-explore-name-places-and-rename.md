OUTSIDE explore: the hashed name stands in three more places, and a row named anew keeps its rows under the old name

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h382 (explore, system), for the source's statement O3.3, host x86_64 (`uname -m`). Two probes behind `OUTSIDE-explore-name-hashed-from-answer.md` and `OUTSIDE-explore-name-prototype.md`, run after both were filed; they add places and one open point for a ticket, and change nothing in either. Both are tests that I ran and did not keep on the branch, since they print and assert nothing; their records are `runs/nextest-probe-places-tip.log` and `runs/nextest-probe-renamed.log` under `~/research/outside/`, and on the branch under `outside/h382/runs/`.

**1. The places, pass by pass, on the default branch's code** (`crates/daemon/src/transient.rs` and `codec/opencode.rs` as at `79d092b482`, which are those of `33bded449b`). One OpenCode session with `vault` listed: the user asks, the model calls `vault`, a row of the model without an id answers; then one, two and three further exchanges, each a pass. Every file and cell below the data home is searched for the 24 hex of the name. Word for word:

```
PROBE exchanges=0 committed=true decision="HARD" names=["opencode-hash-1515084b1ff0ee17ecbc8396"] found={"data/eidnara/context/store.db-wal: the name", "data/eidnara/context/store.db:block_identities.mid: the name", "data/eidnara/context/store.db:cache_state.meta: the name", "data/eidnara/context/store.db:tags.block_id: the name"}
PROBE exchanges=1 committed=true decision="SOFT+" names=["opencode-hash-1515084b1ff0ee17ecbc8396"] found={"data/eidnara/context/store.db-wal: the name", "data/eidnara/context/store.db:block_identities.mid: the name", "data/eidnara/context/store.db:tags.block_id: the name"}
```

and the same three places behind the second and third exchange. So the name stands from the first pass on, not only behind a fold, and behind the first pass also in the session's `cache_state.meta`. With the fold's retained publication of the first finding that is 5 places over my runs.

**2. A row named anew.** On the prototype (`443a7cbead`) I gave the answer's row the old kind of name as an id of its own for one pass (`opencode-hash-1515084b1ff0ee17ecbc8396`), which leaves the store as a build of the default branch leaves it, and then sent the same row without an id three times, which the prototype names `opencode-hash-1f2fd00d9143828de87058bb`. Word for word, the second pass:

```
PROBE pass 2 committed=true decision="SOFT+" names=["a1", "opencode-hash-1515084b1ff0ee17ecbc8396", "opencode-hash-1f2fd00d9143828de87058bb", "u1"] found={"data/eidnara/context/store.db-wal: the old name", "data/eidnara/context/store.db:block_identities.mid: the old name", "data/eidnara/context/store.db:pass_trace.first_divergence: the old name", "data/eidnara/context/store.db:pass_trace.last_divergence: the old name", "data/eidnara/context/store.db:tags.block_id: the old name"}
```

Behind the third and fourth pass (`committed=false`, the window is the same) the old name still stands in `block_identities.mid`, `tags.block_id`, `pass_trace.last_divergence` and the write-ahead log. So: (a) a name can also stand in `pass_trace.first_divergence` and `pass_trace.last_divergence`, which makes 7 places in all where a message's name is written; (b) the prototype takes nothing out of a store that an earlier build wrote: the row is a new message to the store, and the rows under the old name stay, at least for the three passes I ran. I ran no fold, no deletion of the session and no maintenance pass behind it.

**What this means for a ticket.** The cure of the name is two parts: how a row is named from now on (the prototype), and what becomes of a digest that a store already holds under an old name. The documents' rule for the list itself is that listing a tool removes nothing that was stored before; a ticket has to say whether the same holds here or whether the first pass of a build with the cure drops the rows of a name that its window no longer shows. I built neither.

**Limits.** In-process harness, debug build, one session, no real OpenCode. The second probe makes the old name by an id of the row's own and not by a build of the default branch, so it shows what the store does with a renamed row and not a real upgrade.
