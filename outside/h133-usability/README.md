# h133: a second team's path through release 1 of the portable contract

Outside seat h133 of the campaign eid-1 (lens `use`, word `usability`), 26 December 2026, host x86_64.
This directory is a prototype and a record. It is on no way to `main`.

The bet: from a fresh clone of the tag `contract-release-1` (9e3cff10a) and `release/contract-release.json` alone,
follow the documents to (a) the conformance tests passing against the pinned build, (b) a client of one's own, not
in Rust, written from `docs/portable-contract.md`, that binds, finds and reads a seeded memory through the pinned
gateway, and (c) the shared fixtures replayed through that client; and write down each place where the documents
stopped, misled or wasted a step. `walk.md` is that record, one row a step.

## What stands here

- `client/`: the client, TypeScript on Bun 1.3.14, written from the contract's document without the reference
  client or the gateway open. `json.ts` reads a line and keeps what `JSON.parse` loses (a member twice, a lone
  surrogate's escape, how a number was written). `requests.ts` holds the three requests and the check of a request
  line by the contract's first two steps. `answers.ts` decodes an answer line by the rules for a client.
  `client.ts` stands at one gateway's pipes and keeps the client rules. `walk.ts` binds, finds and reads.
  `filter.ts` is the client as a program that speaks the contract on both sides, which the suite runs.
  `lines.ts` sends a file of request lines one at a time, `rebind.ts` binds again behind a refusal. `launcher.sh` stands in a build's launcher and puts
  `filter.ts` in the gateway's place.
- `second/`: the second repository of the README's block, which takes both crates at the tag. `tests/suite.rs` is
  the README's block. `tests/through.rs`, `tests/varied.rs` and `tests/scripted.rs` run the release's cases through
  `filter.ts` with `ThroughProgram`, over the pinned build and over the scripted provider. `tests/launcher.rs` runs
  them against the pinned build with `filter.ts` in the gateway's place. `tests/differential.rs` prints what the
  contract crate's `decode_answer` and `decode_request` make of each row of `diff/rows.tsv`.
- `diff/`: the differential between this client's decoding and the contract crate's. `gen.ts` and `gen2.ts` write
  the rows, `mine.ts` runs this client's decoder, `compare.ts` prints the rows that differ (`compare-rows.txt`,
  `compare-rows2.txt`; the files `*-first-reading.txt` are from before two sentences of "Evolution" were read as
  the crate reads them). `oob.sh` sends an answer value outside its bound through both clients, `unfit.sh` an answer that does not fit its request, `rules.sh` holds
  both clients to the client rules in front of a gateway at fault (`fake-gateway.ts`, `fake-rules.ts`).
- `steps/`: the lines of the walk's steps against the pinned build and what came back. `steps.sh` sends the steps
  "correct and retire" and "a workspace mapped to an existing project" again.
- `reports/`: the suite's reports of each run, the planted fault's among them.

## To run it

The pinned build runs as the README's block starts it (`contract` names the directory beside the checkout), with
the seeding marker in place.

```bash
# (b) bind, find, read
XDG_DATA_HOME="$contract/data" bun run client/walk.ts ws-1 harbor "$contract/build/payload/bin/eidnara-host" gateway

# (a) the README's block, and (c) the cases through the client; each makes a data root of its own
cd second
REPORT_OUT=/tmp/suite.txt cargo test --test suite
FILTER=$PWD/../client/filter.ts REPORT_OUT=/tmp/through.txt cargo test --test through
FILTER=$PWD/../client/filter.ts REPORT_OUT=/tmp/varied.txt VARY=ALL cargo test --test varied
FILTER=$PWD/../client/filter.ts REPORT_OUT=/tmp/scripted cargo test --test scripted
LAUNCHER=$PWD/../client/launcher.sh FILTER=$PWD/../client/filter.ts REAL_HOST="$contract/build/payload/bin/eidnara-host" \
  PAYLOAD_DIR="$contract/build" PAYLOAD_DIGEST="$digest" REPORT_OUT=/tmp/launcher.txt cargo test --test launcher

# the differential
ROWS=$PWD/../diff/rows.tsv OUT=/tmp/crate.tsv cargo test --test differential
cd ../diff && bun run mine.ts rows.tsv /tmp/mine.tsv && bun run compare.ts /tmp/mine.tsv /tmp/crate.tsv
```

`oob.sh` and `rules.sh` take the tag's `client_filter` (`cargo build --locked -p portable-conformance --example
client_filter` in a checkout of the tag) and this directory.

## What the runs gave on this host

One run each unless a row says more; `reports/runs.summary` holds the last three lines as the test printed them.

| Run | Result |
| --- | --- |
| `suite` (the README's block) | 31 pass, 6 not served, 6.78 s |
| `through` over the pinned build | 31 pass, 6 not served, 9.06 s |
| `varied`, `VARY=ALL` | 31 pass, 6 not served, 9.34 s |
| `launcher` (the client in the gateway's place) | 31 pass, 6 not served, 26.79 s; the tag's own filter there: 24.49 s |
| `scripted`, plain and varied | 37 pass each |
| `through` with a planted fault (every `content` answered `missing`) | 19 fail, 12 pass |
| `through` and `varied` with `JSON.parse` as the reader | 31 pass each |
| differential, 271 rows | the 88 request rows agree; the answer rows that differ are a value outside its bound |
| the README's block over one failing case (`suite_fail`) | the data root stays behind, 52 MB |

A pass here says that no case and no variation of the release caught this client; it does not say that the
client keeps every rule of the contract, as the `JSON.parse` row shows.

## What was changed behind the first pass

The client passed the release's cases as first written. Three things in `client/` were changed later, each from
what the reference showed and the document had left open or I had read otherwise:

- an operation word that no version defines is dropped from a capability's `operations` (walk, row 24);
- the rules on a member that stands twice and on text reach into the object of a member that the contract defines
  for another outcome, and a string where the contract defines another type is passed over whatever it holds
  (row 27);
- `filter.ts` ends with status 1 and no answer on a Bind for which its client has no answer, and with status 1
  behind a gateway that ended by itself; as first written it started a second gateway for a Bind behind the end
  of the first (the header of `examples/client_filter.rs` at the tag says what such a program does).

It still discards an answer line that holds a value outside the bound its table gives, where the reference hands
the value on (row 26); that is the reading the lead named as the default for the contract's sentence.
