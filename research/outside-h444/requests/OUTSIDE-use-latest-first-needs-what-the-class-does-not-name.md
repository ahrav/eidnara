OUTSIDE use: two providers written from one text answer one bounded Find with different pointers, and reading the latest hand-in first needs something that the class `reference` does not name

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h444 (use, usability; O3.2), host x86_64, the default branch's tip `0ca1ba89e8`. The chair: the developer of a second provider that serves `host_references`.

**The sentences that I had in hand.** (a) The crate's page, on `Provider::open` (`crates/portable-conformance/src/provider.rs`, lines 83 to 88): "`scan_bound` is the most rows of a binding's memory, or under version 2 of each source's and of the binding's own references, one Find counts ... The contract leaves scan order to the provider. The release's bounded-scan cases require the latest write first, as version 2's bounded cases do, and a correction to count as a write". The README says the same of the cases (line 1338: "the cases with a scan bound hold a provider to the latest write first"). (b) The contract (line 880): "The bound holds for a `reference` source as for `memory`, and counts the references that stand for the binding's principal in its workspace." (c) The class (lines 1629 to 1632): "Of a `reference` source a provider keeps, for each reference, the key, the revision, the order and the fields as the host handed them in, and the workspace and the principal they were handed in for."

**What I did.** Going by (a), I read the pointers latest hand-in first. To do so my store has to keep, for each pointer, where it stands among the store's writes: a count (`"seq":2` in `runs/walk-base.store.json`). That is a seventh thing beside the six that (c) names; a time of the hand-in would be another. Sentence (c) does not say "and nothing else" of a standing pointer, as the next sentence says of a retired one, so I kept it and wrote the question down. Then, with my first run done, I read how the crate's own scripted provider does it: it keeps the order and the standing key, revision and fields and no more (`scripted.rs`, lines 136 to 144; its unit test `a_retired_reference_leaves_its_order_and_no_receipt` holds the map to that), and it reads the pointers by their key (`standing.sort_by(|one, other| one.key.cmp(&other.key))`, line 625). So the two readings part, and I asked both providers the same bounded Find through `run_dir`, by two case files of my own that differ in the expectation alone (`research/outside-h444/probes/p3a`, `p3b`; `scan_bound` 2; `doc-1`, `doc-2`, `doc-3` handed in in that order, each with the field `delta`; one Find of `delta`):

```
$ ./probe.sh p3a   (expects doc-2 and doc-3: the two handed in last)
p3a  second    pass
p3a  scripted  fail  step 5: the references are {("doc-1", 7), ("doc-2", 7)}, not {("doc-2", 7), ("doc-3", 7)}
$ ./probe.sh p3b   (expects doc-1 and doc-2: the two least keys)
p3b  second    fail  step 5: the references are {("doc-2", 7), ("doc-3", 7)}, not {("doc-1", 7), ("doc-2", 7)}
p3b  scripted  pass
```

Both answers report `partial` with `scan_bound` and `stale`, and both providers pass the published bounded case of the source: `reference-under-a-scan-bound.json` expects `"count": 2` at its bounded step and no pair. My provider passes it reading latest first, least key first (`SECOND_MUT=refscankey`) and oldest first (`refscanoldest`): 62 pass, 6 fail, 15 not served each, the six failures those of the unchanged provider, 0 of 10 reference files failed, two runs (`variants-final-a.tsv`).

**What follows.**

1. The page's clause "as version 2's bounded cases do" does not hold of the pointer source's bounded case: no order is required there, and the crate's own provider passes it with another one. A second implementer who goes by the page builds the order that needs the extra count.
2. Whether a provider may keep that count, or a time, a host session or a `write_id`, beside a standing pointer is not stated. My variant `refkeeptime` keeps the time of the hand-in, its host session and its `write_id` and passes all 83 files; the retention walk of my first finding marks the session "kept; no sentence". For O3.2 ("identifiers and permitted metadata alone") this is the line between a provider's bookkeeping and metadata that the host never permitted, and the real build of #2434 will have to draw it.
3. For the host the difference is which pointers can ever be found. With more standing pointers of one principal in one workspace than the provider's bound, least key first never reads the pointers of the greater keys, however new, and latest first never reads the old ones. The caller's action for `scan_bound` (line 1217) says: "A record that lies past the bound is returned by no such resend ...; a Read of its key is under no scan bound." For this source that way out does not exist: "No capability lists `read` for `host_references`, so a Read of it answers `denied`" (line 668). A host is told `partial` and has no act, short of retiring pointers, that brings one from past the bound, and it cannot tell which of its pointers lie there: a `refer` of the key, sent again equal, answers `written` and so says that the pointer stands, and says nothing of whether a Find reads it. (The scan bound of a build of release 1 is 131,072 records unless its launch sets another, line 1690; the question is one of a host with more standing pointers for one principal in one workspace than that, or of a provider with a smaller bound.)

**What I would change.** In the page's sentence, say which bounded cases require the latest write first (those of `memory`), and that the pointer source's requires none. In the class's paragraph, say whether a provider may keep anything of its own beside a standing pointer (a place among the writes, a time) and, if not, that a scan by hand-in is closed to it. In the row of `scan_bound`, add the sentence for a `reference` source: no Read reaches a pointer past the bound, and what a host does then (hold fewer standing pointers for a principal than the bound, which it cannot read from any answer; or the provider names its order).

**The limits.** Two providers, neither a real build. The probes are deterministic on both; each was run once at the commit of my branch. That the scripted provider reads by key is what its source says and what `p3b` shows; it is the crate's own choice and breaks no sentence of the contract.
