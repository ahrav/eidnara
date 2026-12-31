OUTSIDE explore: a position of one workspace: a chain over the commits that change the workspace's own records stays equal while others write and the daemon restarts, says `diverged` for the workspace that was written another way, and raises no alarm for its neighbour

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h458 (explore, fields; statement O2.1). This is the second step of the idea in `OUTSIDE-explore-position-needs-history` and answers the two faults that the prototype's store-wide position has (`OUTSIDE-explore-position-prototype`, point 1): it counts every workspace's commits, so one workspace's reader sees that another wrote; and behind a put-back copy it says `diverged` to every workspace of the store, also to one whose memory is what it was.

**The idea, from two fields.** A log broker keeps a position for each partition, not one for the cluster: each partition has its own offsets and its own leader epoch, and a consumer of one partition learns nothing from another's. A file server gives each file a change attribute, and a client that holds an equal one knows that its cached copy stands, without a read (HTTP's validator, the ETag, is the same thing). Here the store is the cluster and a workspace is the partition: the position of a workspace is the count of the commits that changed one of its own records and a chain over those commits alone.

**What is built.** First two commands of the standalone reader on my branch (`crates/kernel/examples/store_position.rs`, read-only, no schema change), and since then the same idea in the prototype of the product (the section "Built into the prototype since" below): `scoped <kernel.sqlite> <scope id>...` and `scoped-check <kernel.sqlite> <store> <count> <chain> <scope id>...`. The commits are those that hold a change event of a decision under one of the scopes:

```sql
SELECT DISTINCT c.commit_seq,c.transaction_id FROM decisions d
  JOIN change_event e ON e.object_id=d.object_id
  JOIN commit_log c ON c.commit_seq=e.commit_seq
  WHERE d.scope_id IN (?…) ORDER BY c.commit_seq
```

The chain starts from a tagged SHA-256 of the incarnation id and the scope ids, and each step takes the commit's place among the workspace's own commits (1, 2, 3 …) and its transaction id. The store's commit sequence is no part of it, so a commit of another workspace or of the daemon changes neither the count nor the chain. A workspace's scope id is the one the gateway derives, `project:` and the SHA-256 of its root (`shared_scope`, `crates/portable-gateway/src/identity.rs:61`).

**The runs** (prototype's debug build on the data root `$S/k`; headings SC, SC1, SC2, SC3 of `outside-h458-fields/runs.log`). The store that the two hosts know: the workspace `ws-h` at state B (9 commits of its own), the mapped workspace `alpha` with its lamp corrected to "twenty seconds" (3 of its own).

```
the host of ws-h keeps:  {"store":"fdaac6ec79c5a4ee38f7b0d15ac660da","count":9,"chain":"008089370cdd41f0991725ead6dddb48ae1d1e7404ea1cb8b6748e97e990bcbc"}
the host of alpha keeps: {"store":"fdaac6ec79c5a4ee38f7b0d15ac660da","count":3,"chain":"867873f2687b0b0ddde5a75c794af60df23de60f22b6ad01c45768a85afb945a"}
host keeps (the store's own position): {"store":"fdaac6ec…","seq":22,"tx":"128b7875…","chain":"7a1d4068…"}
```

SC1, a `host restart` and a memory written into `alpha`, nothing of `ws-h` written: the store's own position went from 22 to 26; the position of `ws-h` is byte-equal to the kept one, and the check says `continues`:

```
$ store_position scoped <kernel.sqlite> project:565b4525…   (ws-h)
{"store":"fdaac6ec79c5a4ee38f7b0d15ac660da","count":9,"chain":"008089370cdd41f0991725ead6dddb48ae1d1e7404ea1cb8b6748e97e990bcbc"}
{"scoped":"continues"}
```

SC2, the copy put back and the lamp of `alpha` corrected another way ("thirty seconds"), then one more memory in `alpha`; nothing of `ws-h` differs from what its host knew:

```
$ store_position scoped <kernel.sqlite> project:4cbca8da…   (alpha)
{"store":"fdaac6ec79c5a4ee38f7b0d15ac660da","count":4,"chain":"1c81cc32d9bb464c1113a9275cf7ac428a5d7d686b24cf7e69ca092358322b99"}
$ store_position scoped-check <kernel.sqlite> fdaac6ec… 3 867873f2… project:4cbca8da…   (alpha)
{"scoped":"diverged"}
$ store_position scoped <kernel.sqlite> project:565b4525…   (ws-h)
{"store":"fdaac6ec79c5a4ee38f7b0d15ac660da","count":9,"chain":"008089370cdd41f0991725ead6dddb48ae1d1e7404ea1cb8b6748e97e990bcbc"}
$ store_position scoped-check <kernel.sqlite> fdaac6ec… 9 00808937… project:565b4525…   (ws-h)
{"scoped":"continues"}
-- the store's own position (every workspace's commits) against the one kept at the same moment
{"id_position":"continues","id_position_tx":"diverged","chain":"diverged"}
  pairs: 7 as kept, 0 told (changed or missing), 0 answered content with another text        (the seven pairs of ws-h)
  pairs: 1 as kept, 0 told (changed or missing), 1 answered content with another text        (the two pairs of alpha)
```

| Check, behind SC2 | For `alpha`'s host (1 of 2 kept pairs names another text) | For `ws-h`'s host (7 of 7 kept pairs as kept) |
| --- | --- | --- |
| store's id and position (h454's proposal) | `continues`: wrong | `continues`: right by chance |
| the store's chain (the prototype) | `diverged`: right | `diverged`: an alarm for nothing |
| the workspace's chain | `diverged`: right | `continues`, and equal to the kept one: right |

**What the equal case buys.** A host whose kept count and chain equal the ones it is given knows that no record of its workspace was written since: it need not read its pairs again, and it need not ask the provider anything. Only where they differ does it ask what the kept position is to the store. With the store's own position the two are never equal behind a restart (two commits a restart, see `OUTSIDE-explore-position-cost`).

**What it costs** (release build of the reader; a release root `$S/kq` filled with the seeding statement: 10 memories in `ws-small`, 10,000 in `ws-big`, 10,174 commits; the whole process, seven runs each, three times):

```
empty process (usage error)            min=2257 median=2564 max=2760 (microseconds, whole process)
position, 10,174 commits               min=9293 median=9840 max=9992 (microseconds, whole process)
scoped ws-small, 10 of its commits     min=3848 median=4013 max=4327 (microseconds, whole process)
scoped ws-big, 10,000 of its commits   min=19164 median=19795 max=20125 (microseconds, whole process)
```

The three runs' medians: 2.72, 2.56, 2.58 ms for the empty process; 9.85, 9.84, 9.71 ms for the store's chain; 4.10, 4.01, 3.93 ms for the small workspace; 19.82, 19.80, 19.81 ms for the large one. Less the empty process: about 1.4 ms for a workspace of 10 commits in a store of 10,174 (the connection and the statement), and 17.2 ms for one of 10,000, 1.7 µs a commit of its own. So the cost follows the workspace, not the store; read whole at every Bind it would be 7 Binds for a workspace of 10,000 records, so a product keeps it forward for each bound scope as the prototype keeps the store's.

**For O2.1.** This is the form in which the statement can be checked by the host it is made to: "the project that I bind under my workspace, principal and session has kept its identity and its memories" is `continues` on the workspace's own chain, it is not disturbed by a neighbour, and it tells the host nothing of a neighbour. Against the present build it changes nothing: SC2's `alpha` is one more case in which the statement was not met (1 kept pair, `content`, another text).

**Which acts move it (SC3).** Acts on `alpha`, with the count and the chain's first characters of both workspaces and the store's commit sequence behind each:

| Act on `alpha` | `alpha` | `ws-h` | Store |
| --- | --- | --- | --- |
| as SC2 left it | 4, `1c81cc32` | 9, `00808937` | 24 |
| a retirement by the seeding statement | 5, `1892fdb5` | 9, `00808937` | 25 |
| `workspace erase-record` of one memory (`"state":"done"`) | 6, `a29541f9` | 9, `00808937` | 29 |
| `workspace archive` (`"state":"archived"`) | 6, `a29541f9` | 9, `00808937` | 31 |
| `workspace restore` (`"state":"open"`) | 6, `a29541f9` | 9, `00808937` | 33 |
| `workspace delete-memory` (`"state":"done"`) | 7, `134294e4` | 9, `00808937` | 38 |

A retirement, an erase and a delete move the position of the workspace they act on; none of the six acts moves the neighbour's, while the store's sequence went from 24 to 38. An archive and its end do not move the workspace's position: they change what a binding is served and no decision, so the reader's rule (commits that hold a change event of a decision) does not see them. A product's rule would count the archive's commits of the project as well.

**Built into the prototype since** (commit `83087123e5` of the branch; debug build sha256 `717d57e3…d856a5`; headings Q, Q1, Q2 of the log). `Preview::project_position` and `kept_project_position` in `crates/kernel/src/position.rs` take the project's scopes from `scope_term` (every scope with the project's exact term, as `count_project_decisions` does) and keep each project's farthest value in memory; `kernel.project.show` answers `own` and takes `kept_own`; the gateway's bound line names `own_count` and `own_chain`; `workspace show` prints them and takes `--kept-own`. The reader's new command `project` computes the same formula with one statement and no kept value, and agreed with the product at each read below.

```
Q1  ws-h before: {…"outcome":"bound",…,"position":25,"chain":"c10b57c2…","own_count":9,"own_chain":"42a176c0f9dad4db176a7005d6baba553024a42af297520cd89f84c08f00e81e"}
    behind a restart and a memory written into alpha:
    ws-h:        {…"outcome":"bound",…,"position":28,"chain":"c6720d18…","own_count":9,"own_chain":"42a176c0f9dad4db176a7005d6baba553024a42af297520cd89f84c08f00e81e"}
    $ host workspace show --workspace ws-h --kept-own fdaac6ec…:9:42a176c0…      → …,"kept_own":"continues"}
    alpha, kept at 3: own_count 4, "kept_own":"continues"
Q2  copy MA put back, the lamp of alpha corrected another way, the gull again:
    alpha: {…,"position":24,…,"own_count":4,"own_chain":"db7bffc8…"}   --kept-own fdaac6ec…:3:6da52604… → "kept_own":"diverged"
           pairs: 1 as kept, 0 told (changed or missing), 1 answered content with another text
    ws-h:  {…,"position":24,…,"own_count":9,"own_chain":"42a176c0…"}   --kept-own fdaac6ec…:9:42a176c0… → "kept_own":"continues"
           pairs: 7 as kept, 0 told (changed or missing), 0 answered content with another text
```

What a Bind pays with both positions on its line (release builds, the tip's `82586aac…` and the branch's `833a6362…c9c5df`, which precedes one type alias of the final source; thirty Binds a set, three sets, the two builds turn by turn on one root):

| Root | Workspace bound | Tip, set medians (ms) | Prototype, set medians (ms) | Prototype, first Bind behind a start (ms) |
| --- | --- | --- | --- | --- |
| 16 commits | 1 memory | 2.55, 2.47, 2.59 | 2.76, 2.71, 2.81 | 3.5 |
| 100,016 commits | 1 memory | 2.60, 2.57, 2.52 | 2.78, 2.76, 2.75 | 35.4 |
| 10,180 commits | 10 memories of 10,010 | 2.53, 2.56, 2.48 | 2.81, 2.75, 2.77 | 6.7 |
| 10,184 commits | 10,000 memories of 10,010 | 2.59, 2.55, 2.56 | 2.85, 2.77, 2.74 | 18.2 |

A Bind pays 0.20 to 0.25 ms (8% to 10%; the tip's set medians lie within 5% of each other on one root), whatever the store's and the workspace's size; the first Bind behind a daemon's start pays the walks, 18 ms for a workspace of 10,000 records. A seventh test of `crates/kernel/tests/kernel_store_position.rs` holds the project's position to a chain that the test computes over the commits it made for the project, with a neighbour's commit, a commit of no project, and a copy written another way.

**Limits.** Decisions alone, found by `decisions.object_id`: an archive is outside it, as SC3 shows, and I did not examine a retirement by the reviewer, a merge or a fold. In the form of commit `83087123e5` the position was the project's, with the records kept for each of its principals, so inside one workspace a principal's host saw that another principal's own record was written: in Q4 a memory kept for `bob` alone moved `alice`'s bound line from `own_count` 9 to 10, while her Find of its word answered `complete` with no result. The branch's last commit of the prototype counts for a reader only the scopes that it is served, the project's own and its principal's (`READER_SCOPES_SQL` in `crates/kernel/src/position.rs`; the route's scope carries the principal's `entity` term): in Q5, on the same store, `alice`'s bound line reads `own_count` 9 with the chain from before Q4 and `bob`'s reads 10, `workspace show` takes `--principal` to give an operator either, and the seventh test holds it. The Bind figures above are of the earlier form; the later one, measured once on three roots (sha256 `6b6a0c52…cbd23c`, `measure-reader.out`), took 2.77 to 2.83 ms against the tip's 2.48 to 2.60 ms in the same rounds, 0.20 to 0.33 ms more, with first Binds behind a start of 6.7, 18.3 and 35.1 ms. A binding that reaches several workspaces has several positions; the bound line names that of Bind's own workspace. The wire document and the contract are unchanged, and the 16 tests named in `OUTSIDE-explore-position-prototype` fail (14 of `workspace_lifecycle`, 2 of `portable_gateway`). One store, one host, seeding statements, one run a row.
