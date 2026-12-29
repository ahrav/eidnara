# Outside seat h260 (explore, fields): a checker for the whole data root

An evidence directory of an outside seat of the campaign eid-1, on the branch
`eid-outside/eid-1/outside-h260-fields`. Nothing under this directory is for landing, and no ticket lands it. The
seat's findings, its table and its result are requests to the campaign's lead; their texts are copied into
`requests/`. Every text in the runs is made up; the paths inside the files are those of the seat's host (x86_64,
96 cores, an XFS volume). The product was built from the default branch at `6b2eedd55` (release `eidnara-host`, the
payload of `bun run payload:release`), with Bun 1.3.14 and Node 24.24.0.

The bet, as the lead offered it: file systems and databases carry an offline checker (fsck, `DBCC CHECKDB`,
`amcheck`) that reads everything, changes nothing, and names each place where two structures disagree. Write down
what must hold between the stores of a data root, read whole roots against it, and count.

## What stands where

- `RULES.md`: the 57 rules, each with the line of the product that makes it true, the crash or order of writes that
  can break it, where the daemon itself checks it (at start, at a use, nowhere found), and a document line.
- `rootcheck/rootcheck.ts`: the checker. `bun rootcheck.ts ROOT [--json] [--no-hash] [--only=RULE,...]` on a stopped
  root or a copy. It opens copies of the SQLite files, so the root keeps its bytes. It prints by rule: checked,
  breaks, up to three examples (ids, digests, commit numbers; no text of a stored statement). Exit 1 where a break
  rule is broken. Checked on a killed root with its logs in place (`L5/k023-before`): the names, sizes and times of its
  505 files and the SHA-256 of the 502 under the stores were the same before and behind a check.
- `rootcheck/plant.ts`: one planted break for each rule, in a copy of a root, and the checker's answer to it.
  `rootcheck/run-many.sh` and `table.sh` run the checker over many roots and fold the JSON lines.
  `rootcheck/make-rules.ts` writes the body of `RULES.md` from the checker's rule list and the two lookups.
- `drivers/`: what made the roots. `kill/` (445 kills of the product's daemon under load, each root copied before
  the next start and behind it), `roads/` (a fresh root, 1,000 and 50,000 memories, a session delete, an erase of a
  record and of a workspace, a search rebuild, the README's restore, an update from release `eidnara-2026.12.28.4`),
  `week/` (what was added to seat h203's scripted week to run it here, and the one-line change of its model for
  the half-delete run), `roads2/` (the seat's own runs: the restore beside an admitted search, what the
  product says of a half-deleted session, what capture stores from one, and the two readers of the stores that
  those runs end with; the runs on seat h203's week driver are its three small changes, `week/week-any.diff`, `week-hd.diff` and
  `week-pi.diff`, with `week/week-kills.sh` for the 24 kills under a model; `erase-kills.ts` and `erase-cut-one.ts`
  are the erase run; `search-freeze.ts` is the run of the search that short daemon lives leave blocked, `freeze-ask.ts` one query on such a root). `build-rest.sh` is the README's
  install steps behind the cargo build. The three helpers that wrote `kill/`, `roads/` and `week/` worked from the
  briefs in `briefs/`.
- `evidence/`: `tables.txt` (the checker over every root, by root and by rule), the JSON lines behind it
  (`k-before.jsonl.xz`, `k-after.jsonl.xz`, `r-roots.jsonl`, `w-roots.jsonl`, `wk-roots.jsonl`, `x-roots.jsonl`,
  `h227-roots.jsonl`),
  `kills.jsonl.xz` (one line a kill: what was in flight), `plants.log` and `plants.jsonl`, the two lookups
  (`lookup-a.md`, `lookup-b.md`), the helpers' end notes, `logs/` of the seat's runs, and `roots/`: eleven
  small roots as archives (the stores, the object files and the search families; no payload, no run files).
- `requests/`: the bet, the findings, the table, the helpers' incidents and the result, with the lead's answers as
  they stood when the seat ended.

## The result in one table

| | Count |
| --- | --- |
| Rules | 57: 39 breaks, 13 residue, 5 notes |
| Checked by the daemon at start / at a use / nowhere found | 10 / 27 / 20 |
| Planted breaks named by their rule | 57 of 57 |
| Roots read | 445 killed roots before their next start and 445 behind it; 20 roots behind nine roads; the scripted week and 25 killed pairs of it; 22 roots of seat h227; 35 roots of the seat's own runs |
| Break rules that a root of the product's roads broke | 11: S14 (two daemon lives in a row that end inside the restart's rebuild of the search: the search blocked through every later start; the checkpoint of all eight kill lineages stood that way), Q02 (a kill between a capture's kernel commit and the queue's mark: 2 of 24 kills under a model; the next capture pass ends it), U01 and Q05, with the residue Q03 beside them (a `session.delete` over the wire cut by a kill; on OpenCode's own road the plugin's noted deletion closed it in 20 of 20 kills), S01, S04 to S07 and S13 (a copy put back without all three of `eidnara`, `search-families` and `search-lifecycle`; the three together come back clean), and E01 (an erase cut by a kill and not sent again) |
| Of these, repaired by the next start | 0 |
| Residue that the next start cleans | K12 (69 of 445 killed roots), K22 (32 of 445), F01 (445 of 445) |
| Residue that nothing takes | K13, S08, S11 |
| Time and memory of a check | 0.22 s and 60 MB at 1,000 memories; 14.1 s and 126 MB at 50,000 (warm cache, three runs each); cold 0.96 s and 50.5 s |

## How a run is made again

From a checkout of `6b2eedd55` with Bun 1.3.14 and Node 24 first on the PATH: `cargo build --release --locked -p
daemon --bin eidnara-host`, then `drivers/build-rest.sh` (its paths name the seat's checkout). The drivers are run
from `packages/e2e-tests` so that the package's imports resolve; each names its scratch directory
(`/data/tsw/tmp/h260.FVfAD5/...`) in its first lines, to be set to a directory of one's own. `kill/README.md`,
`roads/README.md` and `week/README.md` say the rest. The checker and the planter need Bun alone:

    bun rootcheck/rootcheck.ts /path/to/a/stopped/root
    TMPDIR=/path/to/scratch bun rootcheck/plant.ts out.jsonl ROOT_K ROOT_H ROOT_W

## Limits

The rules were written from the schema and from two read-only lookups of the source in one afternoon; the lookups
found twelve premises of the first list wrong or too wide, ten rules were changed and two carry a note. A rule that
read 0 on every root shows that these roads did not break it. The 445 kill roots have no model: capture stored nothing
in them (the week, its 25 killed pairs and seat h227's roots cover capture). No run cut power or moved a clock; the one run that put a part back
alone is the `context` restore. The 50,000-memory root holds no sessions and no search. Three of the 445 "behind the start" copies were
taken from a daemon that had not ended (`evidence/k-NOTES.txt`).
