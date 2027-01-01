# The rig and the records of outside seat h569

Outside seat h569 (use, usability; for the source's statement O1.6), 1 January 2027, from 15:51 UTC, host x86_64
(`uname -m`), 96 cores, Rust 1.98.1, Bun 1.3.14 with the Node of line 24 first on the PATH. The default branch stood at
`6925c2742b7881f851db3ac8619f60f878279849`. This directory is no part of a build of the product and of no ticket; the
prototypes are four other commits of this branch: `63f2c3d961`, `4fd1bf13b9` and `53b7bd7b01` (the example `run_cases`,
its test and 18 lines of the README), and `6af032028b` (the form fails a program that has ended at its end).

The seat sat as the author of a new client: a client of its own, written from `docs/portable-contract.md`, held to
the published case files by the README's section "The contract release's pinned build". What it found stands in
`requests/`, as filed.

## What is here

- `client/filter.ts` and `client/strict.ts`: the client, a TypeScript program on Bun that stands between a caller's
  request lines and a gateway that it starts. `strict.ts` reads the JSON form of an answer as the contract's section
  "Evolution" has a client read it. One mistake is planted by `H569_MISTAKE=<name>`; `mistakes.txt` lists eighteen, and
  the file holds seven more (`answers_denied_itself_for_what_it_may_not_send`, `ends_at_what_it_may_not_send`,
  `stays_behind_its_input`, `stays_behind_its_input_with_its_gateway`, `leaves_with_status_3`, and the
  two faults that the client really had until 17:00 UTC, `drops_a_last_line_with_no_line_feed` and
  `waits_on_a_version_it_did_not_offer`).
- `client/launcher.sh`: a launcher that puts the program in a gateway's place. `client/drive.ts`: a small host of
  the seat's own over the client (Bind, a `write`, a Find, Reads).
- `second/`: the second repository, both crates at `6925c2742b`. `src/main.rs` is the README's two Rust blocks with
  the build, the case directory, the program, `--varied`, `--place` and `--mistake` chosen by arguments;
  `tests/readme.rs` is the two blocks joined as printed.
- `second-tag/`: the same at the tag `contract-release-1`, the block of that tag's README through the program, plain
  and varied. `second-rel/Cargo.toml`: the crates of `eidnara-2026.12.29`; its `main.rs` was `second`'s without the
  lines on `read_as_a_client` and `--place`.
- `run.sh`, `run-place.sh`, `run-rel.sh` and `batch*.txt`: one run each, and the lists that `xargs -P 8` played.
- `h461-tester-Cargo.toml`: the manifest with which the seat built seat h461's timed tester, its source unchanged
  (`outside/h461-timed-client-rules/tester/src/main.rs` at `2b34f440cf` of `eid-outside/eid-1/outside-h461-fields`).
- `client/buffered.sh`: the client behind a buffer of 64 KiB on its standard output. `three/`: three case files.
- `results/suite-runs.txt`: two lines a run of the suite, 187 runs: the run's arguments, and its counts.
  `results/reports/`: 48 of the reports as JSON. `results/timed/`: the tester's tables.

Paths in the scripts are those of the seat's scratch directory. A build is an unpacked directory: the pinned build as
the README's first block unpacks it, the package of the release `eidnara-2026.12.29`, and the package that the
README's Install block built at `6925c2742b`, with the eight locked inputs taken from that release's package and
not by `bun run inputs:fetch`.

## The counts, in short

Cells are cases passed / failed. Version 1's files (51) ran on the pinned build of release 1, version 2's (95) on the
build of the tip.

| program | block v1 | block v2 | varied v1 | varied v2 | place v1 | place v2 |
| --- | --- | --- | --- | --- | --- | --- |
| the client | 39/0 | 90/0 | 39/0 | 90/0 | 39/0 | 86/4 |
| the client as first written (`reads_json_with_its_library`) | 39/0 | 90/0 | 0/51 | 1/89 | 39/0 | 86/4 |
| `env`, no client | 39/0 | 90/0 | 0/51 | 0/95 | | |

Of eighteen planted mistakes the README's block passes nine on both sets, the varied run five, and the run in a
gateway's place one fewer than the block. Seat h461's five schedules fail five of the plants that no run of the suite
fails, and failed the client itself on two faults that every run of the suite had passed:

```
timed-tester run out h569-five --five -- bun run filter-2.ts
h569-five: 5 schedules, 3 passed, 2 failed … 36.0 s
```

`requests/OUTSIDE-use-readme-block-passes-half.md` holds the table by mistake and form with the reports' words, and
says what of it seats h461 and h527 saw first; `requests/OUTSIDE-use-result-table-1.md` and `-2.md` hold the walk and
the counts by build.

## Limits

One client, one host, each run once but where a request says otherwise. The minutes of the walk are an agent's. The
plants are the seat's own choice. The tester's model was taken on seat h461's word and on its controls.

## Behind the ruling of 17:36 UTC

The first mistakes ahead of the client, by the README's block on the pinned build: a program that is not found fails
in 4 s; one that ends at once (`bun run /nonexistent/filter.ts`) takes 514 s for version 1's 51 files, 10 s a case;
one whose standard output is buffered (`client/buffered.sh`) takes 362 s for three files, 120 s a case; one that does
not end behind its input passes every second case and fails the one behind it, 13 passed and 33 failed where the
client passes 39. `requests/OUTSIDE-use-a-program-that-ends-at-once.md` and
`requests/OUTSIDE-use-a-buffered-output-and-a-late-end.md` hold the words.

The second prototype, by numbers: the README's block with `bun run /nonexistent/filter.ts` took 514 s for 51 files on
the tip's crate and takes 55 s with `6af032028b` (`results/reports/f2.json` and `f12.json`).
`requests/OUTSIDE-use-a-program-that-has-ended-built.md` holds the race that it met and the wait that holds it.
