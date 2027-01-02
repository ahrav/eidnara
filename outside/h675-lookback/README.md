# A lookback for one memory (outside seat h675, explore, fields)

This directory is a prototype and the programs of its runs. It is no part of the product, no package lists it, and no
gate or lane runs it. It stands on a branch outside the campaign's prefix and is not meant to land.

## The idea

The blood service answers one question that this product cannot answer today: "where did this donation go, and what
was made of it?" It can, because the donation's number stands on every component and on every pooled product, each
holder records what it issued by that number, and a lookback starts at the number and never at the content.

`lookback.ts` asks the same of one memory, by its key: "where does this sentence still stand?" It is read-only.

- **By number**: the record's chain of corrections, the statement record that names it, a row of another data root
  or a line of an exported file under one of its ids, a row, line or file whose text names one of its ids, each
  artifact file that the store's own records tie to a row it named, and what the Memory Store holds of a session
  (its stored prompt state, whose block lines open with the key; its summaries; its messages).
- **By words**: every row, artifact file, exported line and saved copy that holds a run of K words of one of the
  record's own sentences (letters and digits in lower case, everything else one space). K is a working value; the
  runs give the count for K from 3 to 12.

It reads the texts from the record's revisions while they stand. Behind an erase they are gone, so the lookback runs
ahead of the erase, or the link is written when the derived record is written.

```sh
# from a data root (a copy of the Kernel store's file and log is opened; nothing under the root is written)
bun lookback.ts --root A=/path/to/data-root --key mem_… [--k 8] \
    [--other-root B=/path/to/another-data-root]... [--file E1=/path/to/exported.jsonl]... [--saved host=/path/to/saved.json]...
# from a file that `eidnara-host workspace export` wrote, and nothing else
bun lookback.ts --from-file E1=/path/to/exported.jsonl --key mem_…
```

`--root` reads the store's tables directly, which no document of the product promises to keep; `--from-file` reads
the exported file's published form alone.

## What was measured

A release build of `origin/main` at `5636505c33`, x86_64, two data roots a set, a host of the seat's own at
`eidnara-host gateway` (version 2), a scripted model behind `capture`. Twelve typed rules; an agent makes seven records
of each (a quote, the same in capitals, its first eight words, the same wrapped over two lines, a pool of two rules, a
restatement that keeps only the made-up word, a paraphrase that keeps none) and two that are made of none; the
workspace is exported and imported under the same id and under another; each rule is corrected and then erased.
Ground truth comes from the generator's manifest and byte-equal texts. Two runs of each set, the second from nothing
in a room of its own (`run/mock-recall.sh`): the counts below are the same in both. They are exact counts of places
and no timing.

| what names the places, ahead of the erase (672 places) | right | missed | wrong |
| --- | --- | --- | --- |
| the tip: a Find with the sentence as its query, on each of the three workspaces | 321 | 351 | 728 |
| the tip: a Find with the made-up word as its query | 240 | 432 | 0 |
| the tip: the erase's own line (`"joined":[]`) | 0 | 672 | 0 |
| this prototype, by number and by a run of 8 words | 528 | 144 | 0 |
| this prototype, where the agent wrote the pair it quoted into its rationale | 672 | 0 | 0 |

Behind twelve erases that each answer `done`, 624 of the 672 places still hold what was made of the rules. The
prototype does not name every place: the 144 that it misses are the restatements and the paraphrases and the copies
of them, and only a number that the writer carried reaches those. With K below 8 the prototype names rows that share a rule's subject and are made of none (32 wrong at 7, 80 at
6); with K above 8 it misses the eight-word quote. That crossing belongs to this material: its wrong rows were written
to open with a rule's subject. On the repository's own list of 60 made-up memories (`run/shared-runs.ts`) no two
share a run of more than three words.

On Pi's road (the repository's hermetic harness: Pi 1.10.0, the built plugin, the fixture daemon, the tests' scripted
peer; one rule, seven sessions of its project and one of another) the lookback names the sessions that were shown the
rule or its correction by the key in their stored prompt state: 6 of 6 and none wrong ahead of the erase, 5 of 6 behind
it, since a session that goes on is rebuilt without the rule and the store then holds no word that it was shown. Nine
places hold the rule or its correction behind `done` (four stored prompt states, the fold's summary, two typed
messages, two session files of Pi); the list made ahead of the erase names the nine, a lookback started behind it four.
The same walk in OpenCode 1.19.6 gives the same counts for the sessions (6 of 6, then 5 of 6); OpenCode's own database
holds the typed messages alone. With the fixture serving ranked search over a built payload, the search file holds the
rule until the erase, which answers `pending` with the cause `search_projection` until the operator's `search rebuild`
has made the file anew, and `done` then.

## A check that fails today

`run/check-made-from.ts` walks one sentence on the gateway's road and prints four lines: behind a correction a Read of
an agent's quote has the label `outdated`; the erase's line names the quote's key; a file exported behind the erase
names the erased key; the import of that file names it. On the build of `5636505c33` it prints four times FAIL and
exits 1.

## The runs

`run/` holds the programs: `host.sh` (a data root, a configuration directory and a home of its own for each daemon),
`make-payload.ts` (a payload directory of the launcher and its manifest, as the contract release's build has),
`gw.ts` (the host at a gateway's pipes), `model.ts` (the scripted model), `scenario.ts` (one sentence, given out and
taken back), `mock-recall.sh` with `mock-texts.ts`, `mock-setup.ts`, `baseline.ts` and `mock-score.ts` (the mock recall
from nothing and its count; `H675_ROOM=<a new short directory> run/mock-recall.sh <checkout>`),
`chart.ts`, `also.ts` and `reoffer.ts` (side runs), `scan.sh`, `tables.sh` and `scan-dir.sh` (the byte scans),
`pi-road.ts`, `pi-score.ts` and `pi-check.ts` (Pi's road), `pi-road-search.ts` (the same with ranked search over a
built payload), `oc-road.ts` and `oc-score.ts` (OpenCode's road); these run from `packages/e2e-tests` with `TMPDIR`
set and Node.js 24.24 first on the PATH. They read the room's
path from `H675_ROOM`.
