# The page on file: margin symbols for a changed contract page

Seat h620 of the campaign eid-1 (outside, explore, fields). A prototype and its measurements, on a branch that lands
nowhere. No build and no model are needed to run it; it reads git.

## The idea

A regulated tariff keeps the sentence and the thing together in this way. One sheet is on file, and it alone is the
lawful rate. Whoever changes a sheet files a revised sheet, and each changed line carries a symbol in the margin: text
only, moved, new, changed, discontinued. A text-only change is free. A changed or discontinued line needs a reason on
file, which a reader of the old sheet can look up.

Here the sheet on file is a page at a release's tag. `tariff.ts` walks the first-parent commits since that tag that
touch the page. It cuts each version of the page into units (a sentence of a paragraph, of a list item or of a table
row; a line of a fenced block; a heading), follows each filed unit to its successor, and computes a symbol for every
commit that takes a filed unit, or a filed unit's successor, away:

| symbol | meaning | how it is computed |
|---|---|---|
| M | moved | the commit takes the unit away in one place and puts the same text in another |
| R | restored | the successor is the unit's text as filed |
| T | text only | a successor stands in the same hunk and holds the same facts |
| C- | changed | the successor lacks a backticked word or a number of the unit |
| C+ | changed | the successor holds every backticked word and number of the unit, and more |
| C2 | changed | backticked words and numbers are equal; the words of negation and quantity differ |
| D | discontinued | nothing stands in its place |

The successor of a unit is the unit of the same hunk that takes the most of its words in the longest common
subsequence of the hunk's words, where the old unit also gives that new unit the most of its words. No cut is tuned.
A unit that was put in since the tag is a draft: a change to it is counted and gets no symbol.

## Run it

```sh
bun outside/h620-tariff/tariff.ts --out <directory>                                  # the contract page since contract-release-1
bun outside/h620-tariff/tariff.ts --filed eidnara-2026.12.29 --out <directory>       # the same page since the release of 29 December
bun outside/h620-tariff/tariff.ts --page README.md --filed eidnara-2026.12.29 --out <directory>
bun outside/h620-tariff/table.ts --run <directory> --readings <readings file> --replay outside/h620-tariff/replay/replay.tsv --name <title>
outside/h620-tariff/replay.sh <repository> <scratch directory> contract-release-1 origin/main
```

`tariff.ts` writes `commits.tsv` (one row a commit), `events.tsv` and `events.md` (one event a filed unit taken, with
the words that differ), `ledger.tsv` and `ledger.md` (each filed unit and what stands in its place at the tip).
`replay.sh` measures the repository's own mechanism on the same commits: the tests of the crate `portable-contract`
that read the page, as they stood at each commit's parent, run on the commit's page.

## What is here

- `out/contract-since-release-1/`, `out/contract-since-2026-12-29/`, `out/readme-since-2026-12-29/`,
  `out/wire-since-2026-12-29/`: the four runs at the tip `efa303331b3766eeaffc2bd4f7373114bdf04912`.
- `readings/`: the seat's reading of every event of the two runs over the contract page, one line an event:
  L (what the filed unit said of its own case no longer holds as written, against the reader or sideways),
  S (the same, in the reader's favour), G (the filed case stands and something is added), E (the same meaning),
  X (the changed words were themselves put in after the filing), R (restored).
- `out/table-1.md`, `out/table-2.md`: the runs and the readings laid together, with the replay's column.
- `replay/replay.tsv`, `replay/failures.txt`: the replay's exits and the assertions that failed.

## Limits

One reader made the readings, from the words that differ and, for the cases named in the seat's requests, from the
whole sentences. The facts of a unit are lexical: a sentence whose meaning changes with no backticked word, number or
word of negation or quantity changed gets T. A new unit is free, also where it binds a client of a filed version. The
replay covers one crate's tests; the tests of the gateway and of the daemon that read the page were not run.

## What the second commit added

- `rules.ts`: four rules for what is red, held against the readings (`out/rules-1.md`, `out/rules-2.md`).
- `hunk.ts`: the whole hunk of units around chosen events, for a reader who has to see where a sentence's words went.
- `crates/portable-conformance/tests/h620_filed_client.rs`: the tip's release cases through a client that was built at
  an earlier tag. With `H620_CLIENT` unset it runs nothing. `filed-client/` holds what it printed for the example
  `client_filter` built at `contract-release-1`, at `eidnara-2026.12.29` and at the tip, and the control at the tag.

```sh
git worktree add --detach <tree> contract-release-1
(cd <tree> && CARGO_TARGET_DIR=<another target> cargo build --locked -p portable-conformance --example client_filter)
H620_CLIENT=<another target>/debug/examples/client_filter H620_SCRATCH=<directory> \
  cargo test --locked -p portable-conformance --test h620_filed_client -- --nocapture
```

## What the third commit added

- `tariff.ts --report <commit>`: what a check on that one change would print, each filed sentence that it takes or
  alters with the old words beside the new and an empty line for the author's reason.
- `host-name/`: one test text, appended to `crates/daemon/tests/portable_gateway/reach.rs` at the tag
  `eidnara-2026.12.29` (in a worktree) and at the tip (on this branch, at the file's end), and what each run printed.
  An alias that begins `host_` is answered `reached` at the tag and `denied` at the tip; the test holds it to `reached`
  and so fails on this branch.

## What the fourth commit added

- `out/readme-since-release-1/`, `out/wire-since-release-1/`: the README and the wire page with `contract-release-1`
  on file.
- `release-1-reader/`: two builds side by side, the pinned build of release 1 and a build of the tip's source, each
  under a data root, a home and a configuration directory of the seat's own. `runs.sh` with `runs.out` holds nine
  places where a reader of release 1's README or wire page meets something else at the tip; `project-link.sh` with
  `project-link.out` holds a mapped Bind whose project's own file is a link with a missing target; `ask.sh` sends one
  Bind and one Find to a gateway. The tip's payload was built by the README's Install block with the eight locked
  inputs taken from the release `eidnara-2026.12.29` and checked against the lock, and `bun run inputs:fetch` was
  not run.

## What the last commits added

- `twins.ts`, `out/twins-*.txt`, `readings/twins-*.txt`: for each event that takes a fact or a sentence away, the two
  nearest units of the other pages at the tip, and one reader's reading of 138 such events.
- `release-1-reader/store-open.sh` with its output: a daemon whose Kernel store opens 8 seconds behind its start.
- `out/readme-after-the-tip/`: what `tariff.ts --report` prints for the three commits that touched the README
  between the tip that the seat read (`efa303331b`) and `5636505c33`, with the release of 29 December on file: none
  and none, and two sentences for #2806.
- `news.ts`, `out/*/added.tsv`, `out/*/news.tsv`, `out/news-*.txt`, `readings/news-contract-since-release-1.txt`:
  the new sentences, which `tariff.ts` gives no symbol, though a tariff marks new matter too. `tariff.ts` now writes
  each unit that a commit puts in and that is nobody's successor to `added.tsv`; its events are as before.
  `bun outside/h620-tariff/news.ts --run <run directory> [--filed TAG] [--tip REV] [--readings FILE]` says of each
  whether it stands under a heading of the sheet on file and in the sheet's own words, and counts three lists that a
  check could print. With release 1 on file: 856 new sentences, 199 under a filed heading in the sheet's own words,
  56 under "Client rules" or "Evolution". One reader's classes of the 199: 23 say what a client or a host is to do in
  a matter of the sheet on file, 72 what the provider or a build does there, 104 speak of a new matter.
  `news.ts --report <commit>` prints what a check on one change would show of the third list (`out/news-report-*.txt`),
  and `readings/news-short-list-since-2026-12-29.txt` reads that list with the release of 29 December on file.
- `release-1-reader/no-boolean.sh`, `unreadable.sh`, `refused.sh`, `other-letters.sh`, `denied.sh`, each with its
  output: eleven of the new sentences that say what a build does, and two filed ones, run on the pinned build of
  release 1 and on a build of the tip, both started by the README's blocks as for `runs.sh`: a `memory.enabled` that
  is no boolean, a file that the daemon cannot read whole, a file that it refuses for another setting, the switch in
  other spellings, a workspace id in other bytes, and a Read that is `denied` for a key that was written, retired or
  never was. 38 cases on each build, each as the contract page at the tip says of that build.
