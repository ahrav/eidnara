OUTSIDE use: the two runners part on a short deadline: the scripted provider holds no request to one, the real build cuts the search, and the failure speaks of a count

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h448 (use, ergonomics; O4.4), host x86_64, default branch at `0c8b9e4804`, debug build, 31 December between 16:47 and 16:51 UTC, with no other run of mine going on this host (its load was not read then). A second class of fixture that both runners run and that only one passes (the first is `OUTSIDE-use-runners-part-on-a-puts-writer`).

**What I saw.** The base case with every `"deadline_ms": 1000` changed to another number that the contract allows (1 to 5,000), which the loader takes. On `ScriptedProvider::new()` every one passes. On a real build of the checkout:

```
every deadline   as the case is written (a count and a report)                 with the report alone expected, three runs
1 ms             fail at step 3: the answer holds 0 results, not 1              fail, fail, fail   (the report is unavailable)
2 ms             (not run)                                                      fail, fail, fail   (unavailable)
5 ms             fail at step 3: the answer holds 0 results, not 1              pass, fail, pass   (the failure: partial, gap deadline)
10 ms            (not run)                                                      pass, pass, pass
20 ms            pass                                                           (not run)
100 ms           pass                                                           (not run)
```

The words with the report alone expected, at 1 ms and at the one failure of 5 ms:

```
fail at step 3: the reports are [SourceReport { source: "memory", coverage: Unavailable }], not [SourceReport { source: "memory", coverage: Complete { freshness: Current } }]
fail at step 3: the reports are [SourceReport { source: "memory", coverage: Partial { gap: Deadline, freshness: Current } }], not [SourceReport { source: "memory", coverage: Complete { freshness: Current } }]
```

Two things for the person who wrote the number. A case with a deadline of 5 ms is green on the conformance crate's own lanes and passes on the real build two times of three: it is a flaky test that the quick lanes cannot show. And where the Find states a count, as nearly every Find of the tree does, the failure says `the answer holds 0 results, not 1` and nothing of the report: it reads as a search that found too little, where the answer itself said that it did not finish. The same words would meet an engineer whose lane ran on a loaded runner.

Records: `outside/h448/records/setup-words/` (the rows "every deadline …") and `records/deadline/` (the three runs), made by `outside/h448/setup-words.sh` and the probe.

**What the documents say.** Nothing tells an author which deadline to state. The tree's files state 1,000 ms 1,007 times and 5,000 ms 178 times (and 0 and 5,001 twice each, on purpose). The one sentence on the matter stands in a test: the joint lane sets every deadline to the contract's longest, "since the scripted provider holds no request to one" (`crates/daemon/tests/portable_build/shared_cases.rs`, the comment of the test).

**Where it stands.** `crates/portable-conformance/src/suite.rs`, `found`: the count is weighed ahead of the reports, and its return holds the count alone. `scripted.rs`: no deadline is weighed.

**What I would change.** Two small things, the first of which is in my prototype (`OUTSIDE-use-prototype`). (1) The reason of a missed count names the reports where they are missed too: `the answer holds 0 results, not 1, and the reports are [… Unavailable }], not [… Complete { freshness: Current } }]`. (2) One sentence on the page of `FindCall` or of `Case`: the scripted provider holds no request to its deadline, a real build does, and the tree's files state 1,000 ms.

**Limits.** One host, debug build; three runs of four deadlines and one run of four more. The numbers of milliseconds are this host's and say nothing of another; that a short deadline parts the runners is the finding, not where the line falls.
