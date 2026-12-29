# Seat h237's rig: the same forty current facts in a fresh project and in an aged one

Outside seat `outside-explore-system` h237 of campaign eid-1, 29 December 2026, cut from the default branch at
`c8fe817ae`. These files made the two projects and the tables behind the seat's requests `OUTSIDE-explore-*`. They are a
measurement's tools on the seat's own branch: no ticket lands them, and nothing under a package's `src/`, `tests/` or
`scripts/` reads them. The commits of product code on the branch are the prototype: a changed plan supersedes the open
work it names (`crates/daemon/src/memory_capture.rs`, with the test and the wire document's sentence of the earlier
rule), and the plugins' search ranks the user's served statement first among results that match alike and marks a
stale rule (`packages/opencode-plugin/src/tools/eidnara-search/`). The daemon's part reverses a rule that was set on
purpose (`5bbfe4515`); the seat's requests say what each way costs.

They ran against installs made by the README's Install steps (`build-rest.sh` for the tip, `build-proto.sh` for the
prototype), with Pi 1.10.0 (the pinned closure, RPC mode), OpenCode 1.19.6 (`opencode serve`), Node.js 24.24.0 and Bun
1.3.14 on x86_64 Linux. The model is the repository's scripted Bedrock peer (`packages/e2e-tests/src/bedrock-peer`)
behind its TLS front; the wiring of the peer and the two session functions follow seat h203's `week.ts`.

## What stands where

- `plan.ts`: the plan, from a seed alone. Forty current facts (12 rules, 10 decisions, 8 pieces of open work, 10 notes
  of the agent), each with a made-up subject of two words and a chain of 4 to 11 value tokens whose last is current; 60
  statements that contradict a current fact and are never corrected (a remark of the user about the past, a report of
  the assistant, a note of the agent with another value), each placed before the fact's last correction; 200 further
  facts that are stated and later taken out (40 marked stale, 30 rejected, 40 archived, 30 finished, 30 expiring by
  their own date, 30 erased). A value token stands in one statement alone.
- `grammar.ts`: the sentences, and the scripted model that reads them. The extractor follows capture's instructions to
  the letter and no further: it joins a correction to its chain only where `existing_memories` offers the chain's entry
  with `can_replace`, names a report's `contests`, and counts what it could not join. The session review's answer is
  scripted the same way.
- `rig.ts`: the scripted model with a hook that has it call a tool (`TOOLCALL <name> <json> ENDCALL` in a typed
  message), Pi and OpenCode sessions with the installed plugins, the daemon's start by a first message and its stop by
  `eidnara daemon stop`, the capture queue's state, `eidnara-host gateway` as a host with tool access alone drives it,
  and the files and table rows of a data root.
- `age.ts`: the generator. `H237_PROJECT=fresh` states each current fact once (4 sessions, about 20 s);
  `H237_PROJECT=aged` walks the plan's 731 steps through 300 sessions in 10 days (about 15 minutes): typed sentences
  that memory capture reads, `eidnara_memory` (`create`, `revise`, `archive`, a rejected approach with `expiresAt`),
  `/eidnara-memory-mark mark_stale|explicit_reject <id> --yes`, `eidnara-host workspace erase-record`, 20 sessions long
  enough to fold, the review switch for day 8, `eidnara-host search rebuild` at day 5, a daemon stop and start at each
  day's end. No row is written by hand. It writes `<root>/out/ledger.json`: the plan, every step with what it
  answered, and every text that was typed or written (the texts of the keyword control).
- `ask.ts`: the forty questions through each road (the block of a first request in Pi and OpenCode, `eidnara_search` in
  both, `/eidnara-memory-mark list` and `eidnara_memory` `get`, a Find with limit 3 and its Reads under versions 1 and
  2, the keyword control), with what was sent kept word for word (`out/ask-<label>-sent.jsonl`) and sorted by its value
  tokens (`out/ask-<label>.json`). `H237_ADMIT=<dir>` installs the two admission records of the search index first and
  waits for the index and its dense lane; `H237_QUIET=1` makes each search on a store that capture has finished with.
- `table.ts`: the two tables from a fresh and an aged root. `retired.ts`: the 200 retired facts asked by their
  subjects. `later.ts`: a note written after a rule's last correction. `stale.ts`: one rule, marked stale, asked through the
  search, the list and a Find. `probe.ts`: one subject through the gateway with a wide limit. `smoke.ts`,
  `smoke3.ts`: one of each step, with what it answers.
- `env.sh`, `run.sh`, `build-rest.sh`, `build-proto.sh`: the driver's environment (a `HOME`, cache and temporary
  directory of its own), a script's start in the background on a root of its own, and the two builds.

## To run it

In a checkout built by `build-rest.sh <scratch>` (it packs five tarballs into `<scratch>/tarballs` and writes
`<scratch>/inst/package.json`; run `npm install` there with the environment of `env.sh`):

    ./run.sh age <scratch>/fresh H237_PROJECT=fresh
    ./run.sh age <scratch>/aged  H237_PROJECT=aged          # [H237_SEED=237] [H237_DAYS=10] [H237_SESSIONS=30]
    ./run.sh ask <scratch>/fresh ; ./run.sh ask <scratch>/aged
    bun table.ts <scratch>/fresh <scratch>/aged tip

`H237_INST=<install>` names another install (the prototype's). A root's log is `<root>.<script>.log`. The paths in
`env.sh` and `run.sh` are the seat's scratch paths and have to be changed to run them elsewhere.

For the fused search: `cargo build --release --locked -p daemon --example search_admission_records --features
direct-host-fixture`, then `target/release/examples/search_admission_records
<install>/node_modules/@eidnara/host-linux-x64-gnu/payload/model/gte-modernbert-base-f32/manifest.json <dir>`, then
`./run.sh ask <root> H237_LABEL=ranked H237_ADMIT=<dir> H237_QUIET=1`. These records are the repository's test-only
ones; a standard install has none.

## Limits

The clock is not moved: ten days pass in fifteen minutes, so nothing ages by time but the rejected approaches, whose
date is set 60 s ahead. The model is a script that answers at once. Corrections are typed one at a time with capture
finished between them, so no correction meets a full candidate set. Eight nouns are shared among the subjects, so a
search for a subject also matches other subjects' rows on one word. The asking run adds a few sessions to a store.
`rig.ts` does not open a SQLite file under `lifecycle/generations`: a reader's side files beside the search index's
seed make the daemon refuse the index.
