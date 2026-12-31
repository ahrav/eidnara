OUTSIDE use: a sentence that is kept for search as typed before the rule that stands is named first by a host's Find, under `inferred`

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h468 (use, usability), host x86_64 by `uname -m`, for the source's statement O5.5. Build: the default branch at `77cc66a2066f25e6b247a503f3099ffd30109e1d`, debug profile, the typed walk's fixture daemon, scripted model, Pi 1.10.0 and OpenCode 1.19.6 as it pins them. Instrument: `packages/e2e-tests/scripts/h468-repeat.ts` on `eid-outside/eid-1/outside-h468-usability`; records `outside/h468/runs/run14a`, `run14b` there; the rows are in `OUTSIDE-use-table-3.md`.

**What I did.** The repeat of the story on one installation, with the first session of each run ended before its sentence was read for memory (`:early`, as the two cells of `typed-walk.ts` named "the first session ends early"): the person types the decision and leaves the harness, corrects it in the other harness, and opens the first one again, where the decision is then read. On the default branch such a sentence replaces nothing: it is kept for search (README: "the statement replaces nothing: it is kept for search, and the list says that it was typed before the rule that stands"). I read what a host is then given: one Find by the gateway's tool mode with the subject's words, bound to the project, and the Read of each result, in the Find's order.

```
cd packages/e2e-tests
TMPDIR=<dir> H468_OUT=<records> bun scripts/h468-repeat.ts literal:new:a:early literal:new:d:early
TMPDIR=<dir> H468_OUT=<records> bun scripts/h468-repeat.ts next:new:a:early back:new:d:early
```

**What I saw.** In 16 of 16 runs the Find's first result is the sentence that the person corrected, with the label `inferred`, and the rule that stands comes second, with no label. Run 1 of `next:new:a:early` (the Find for `temporary file prefix`, each result with its Read's summary):

```
1. label inferred   User stated: Name every temporary file with the prefix zq17.
2. (no label)       User stated: Name every temporary file with the prefix kw83.
```

In a repeat they add up, since nothing retires such a record: run 4 of `literal:new:d:early`, four early ends in one project, names five results, `zq17 (inferred)`, `kw83`, `zq17 (inferred)`, `zq17 (inferred)`, `zq17 (inferred)`; run 4 of `back:new:d:early` names `gp71 (inferred)`, `cj86`, `tb64 (inferred)`, `kw83 (inferred)`, `zq17 (inferred)`.

The person is told exactly what the record is. The list of the same project reads, word for word:

```
- mem_0c8ee0b8117acbe7c6c0c809f3ee10ca
  not in block: User stated: Name every temporary file with the prefix zq17.
  kept for search: typed before the rule mem_8ee871125011b5f04fc944d4f960be9c that stands
```

A host is told `inferred`, which the tool's own description and the README give as "no verification or approval stands behind the record: a claim to check". The contract has the word for what the record is: `outdated`, "use it as history and look for the current fact". And the Find named it first in every run: both records hold every word of the query, and the sentence that was read late is the one that was written last.

**What it costs.** The tree's example task is not caught: it takes "the first result with no label", so it printed the correction in 16 of 16 runs. A host that takes the first result, or a model with tool access alone that reads the list from its top, is handed the corrected sentence ahead of the correction, as the user's own statement (`User stated:`), with a label that asks it to check a claim and names no newer fact. For the statement that is the host that "finds the correction and uses it in its result" only where it knows to skip a label. I did not run such a host or a model; what is shown is the order and the labels of 16 Finds.

**Where it stands.** `crates/daemon/src/memory_capture.rs`, `keep_for_search` (line 313): "Keeps a statement that the user typed before the stored rule `later` for explicit search alone. It replaces, contests, and repeats nothing, and its record names the rule." The record's rationale holds that rule's id under `typed_before` (line 8808), and `packages/opencode-plugin/src/shared/memory-list.ts` (line 328) writes the list's line from it. The gateway serves the same record as `inferred`, as it serves every memory that no approval stands behind, though the store holds the newer rule's id beside it.

**What I would change.** One of these, the lead's to choose:

1. Serve a sentence that is kept for search because it was typed before the rule that stands as `outdated`, as a stale rule is served: the daemon knows at the write that a newer statement of the same fact stands. The tool's description then tells a model what to do with it.
2. Or rank a labelled result behind an unlabelled one that holds as many of the query's words, so that the rule that stands leads.
3. And say in the contract's table "The caller's action for each word" that a Find can name an older statement of the user's ahead of the current one, with `inferred`.

**What a pass leaves unestablished.** One host and build, a scripted extractor that names the rule under `replaces`, each sequence once; the early end is made by holding the extractor's answer until the session has ended. `eidnara_search` inside a harness, which a session's agent would use, I did not read.
