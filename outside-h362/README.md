# The records of the outside seat h362

An outside seat's measurement (campaign eid-1, lens explore, word fields, for the source's statement O3.3). This
directory stands on the seat's branch alone and lands nowhere.

The question: what does the daemon leave below a data home that follows the bytes of a transient tool's result?
The method: two scripted sessions that differ in nothing but those bytes, and every leaf they leave compared.

## What is here

- `run.sh` plays one run of `tests::transient_noninterference_tests::play_the_run_file`
  (`crates/daemon/src/transient_noninterference_tests.rs`) from the texts given to it, and writes the run's leaves
  (`<label>.tsv`), the summarizer's prompts and the answers of each pass.
- `norm.sh`, `cmp.sh`, `mask.sh`, `flows.sh`, `stable.sh` compare two runs as multisets of `table.column[/path]` and
  value, under a noise mask made of several runs of one input.
- `batch.sh` and `table.sh` play and tabulate the pairs of one harness: equal sizes, changed sizes, the tool
  unlisted, and a further step behind the answer. `sizes.sh`, `doors.sh`, `kinds.sh` and `random.sh` play the
  pairs on a size, on the doors behind the answer, on kinds of content at one length, and random texts; `after.sh`
  goes on behind the last pass with a status, a to-do list, a wrapup, a flush and a second daemon over the root.
- `stats.awk` says how well a stored size tells a list of texts apart.
- `tables/` holds what the runs gave on 30 December 2026 on an x86_64 host of 96 cores, debug builds: `table-tip.tsv`
  and `table-head.tsv` (the default branch's tip `6bfd10abc` and this branch's head), the size, door and kind
  tables, the counts of bytes and tokens of the tracked files, the token histograms of the sets of one length, the
  shares of chance repeats, and the prompt lines quoted in the findings.

The scripts name the seat's own paths (`~/research/outside/h362/`, a scratch directory named in
`~/research/outside/scratch-path.txt`, a test binary in `H362_BIN`); a second reader changes those three.

The pairs also run with no script, as tests of their own: `cargo test --locked -p daemon --lib transient_noninterference`.
