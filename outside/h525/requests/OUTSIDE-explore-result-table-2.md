OUTSIDE explore: result table, part 2 of 3 (each thing tried, what failed or was corrected, what was not done, the decisions, the branch, the avenues)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h525 (explore, fields), for the source's statement O3.4; part 1 is `OUTSIDE-explore-result-table`. Every run below is on this host (x86_64, 96 cores), against one daemon of the tip's build (`c3d6bb2bfd`) under a data root and a configuration directory of the seat's own; the files are under `~/research/outside/` and `outside/h525/` on `eid-outside/eid-1/outside-h525-fields`.

### Each thing tried

| # | What I did | What I saw |
| ---: | --- | --- |
| 1 | Built the tip by the README's Install block (`cargo build --release -p daemon --bin eidnara-host --locked`, `bun run --cwd packages/shm-native build:native`, `bun run payload:release`), the eight locked inputs from the release `eidnara-2026.12.29` by `gh release download` and not by `inputs:fetch`. | `sha256sum -c`: the tarball OK, 8 of 8 inputs OK against the lock; payload-manifest digest `f79aac34…`, `eidnara-host --version` `sha256: b84dd3ff…`; `start` answered `"state":"running"`. |
| 2 | `bun corpus.ts c3d6bb2bfd… corpus`: the corpus from the repository's own records. | 162 memories, 1,180 records with 12,889 commits, 1,915 questions; 24 subjects dropped by hash ahead of any read. |
| 3 | `bun seed.ts`: the memories by the product's seeding mode. | 162 memories in 1.9 s, behind `touch …/eidnara/portable-seeding.marker` (README, line 1274). |
| 4 | `bun handin.ts`: the three indexes as references, each under a principal of its own. | 1,161, 1,119 and 698 hand-ins, each `written`; a `refer`: median 4.2 to 4.3 ms, 95th 10.9 to 15.9 ms. |
| 5 | `bun probe.ts`, `bun cases.ts`, `bun cases2.ts`: five made-up cases word for word at the tip and on the prototype. | c1 to c5 as the findings quote them; `cases/`. |
| 6 | `bun drive.ts tip-<index> … live,index,naive,overask,ledger`: five roads, four limits, three indexes at the tip. | 114,900 Finds; the counts of the first and third finding. |
| 7 | `bun analyze.ts`: every answer against the seat's model of the build's ranked list. | 383,000 of 383,000 Finds as the model (the runs of rows 6, 9, 12, 13, 15, 16). |
| 8 | The prototype: `shadows`, `shadowed` and one call in `crates/portable-gateway/src/find.rs`, with one unit test; built and staged as the tip was. | Commit `4063944e0b`; `sha256: b094f225…`. |
| 9 | `bun drive.ts proto-<index> … EIDNARA_PROTOTYPE_SHADOW=1` on the three indexes, and `plain-day` without the variable. | The Find of all three: 22,980 of 22,980 the target, 0 with a key twice. Without the variable: 38,300 of 38,300 as the tip. |
| 10 | `bun same.ts`: runs held against each other Find by Find. | With the variable, Finds without both sources: 53,620 of 53,620 as the tip; version 1: 7,660 of 7,660. |
| 11 | `series-time.sh`: tip, prototype, prototype, tip, three rounds, 3,830 Finds a run, quiet host. | Medians 7.48 to 8.20 ms (tip) and 7.46 to 7.93 ms (prototype); the tip against itself -3.2 to +4.3%, the prototype against the tip's mean -3.0 to +0.4%. |
| 12 | `bun repair.ts` twice (hand in ahead of the Find), then the tip's Find on the repaired index. | 92 writes for 1,915 questions, 88 in the first 100; a write: median 10.86 and 11.29 ms (6.30 for a record the index lacked, 12.54 for one it held); the repaired index answers as the level one. |
| 13 | `--order=mrh`: `host_references` named ahead of `host_records`, tip and prototype, day-old index. | Tip: a key twice in 2,594 of 7,660, the target in 3,421; prototype: the target in 7,660 of 7,660. |
| 14 | `--v1`: a version 1 binding, tip and prototype with its variable. | 7,660 of 7,660 the same results and reports. |
| 15 | `--page=30`: the tracker's page cut at 30, tip and prototype. | Tip: a key twice in 1,137 of 7,660, the target in 6,456; prototype 7,660 of 7,660. |
| 16 | `--limits=1,2`, tip and prototype. | Tip: 0 and 49 of 1,915 with a key twice; prototype: the target in 3,830 of 3,830. |
| 17 | `--gateway-args=--scan-bound,170`, tip and prototype. | The same reports in 7,660 of 7,660 Finds (428 `partial` with `scan_bound` for the index); a key twice in 1,563 answers at the tip and 0 on the prototype. |
| 18 | `bun audit.ts`: every answer of every run against the client rules that need no model. | 459,600 Finds: 0 over the limit asked, 0 with two results of one source and key, 0 with a source reported twice, 0 with a result of a source that reports `denied` or `unavailable`. |
| 19 | `bun cases2.ts … --hand-in-again`: case c5 with the contract's hand-in done first. | The host's rule then answers `z/5`, `z/6` at the tip. |
| 20 | `bun gone.ts`: 120 records gone for the reader, three roads, four runs. | The fourth finding: 48.9 ms, 26.9 ms and no second Find; the last answers equal in 1,915 of 1,915. |
| 21 | The words for the documents as a commit (`0d2c9fc54f`: `README.md`, `docs/portable-contract.md`). | The checks of the last section passed on it. |
| 22 | A recheck of the times at 09:57 UTC (`recheck-time`, 383 questions, quiet host). | The Find of all three: median 14.32 ms, where row 11 read 7.5 to 8.2 ms at 09:20; see the first avenue. |
| 23 | `--deadline=10`, tip and prototype, run beside a test run. | 7,660 Finds each; `memory` `unavailable` in every one; no key under two sources on either gateway; the index `complete`, `partial` with `deadline` or `unavailable` by the moment (`reports-dl10.log`). |
| 24 | The gateway's test target with the variable set for the whole run (`EIDNARA_PROTOTYPE_SHADOW=1 cargo nextest run … -p daemon --test portable_gateway`). | 476 of 476 passed: no test there states one key on both sides. `candidates_and_references_make_one_list` gives the two sides distinct keys. |

### What failed or was corrected

- **Two sums in the first finding.** As first written at 09:27 UTC it said 258 Finds where the table gives 268, and 6,240 answers where the column's sum is 4,115. I corrected the file within two minutes; the lead's "Received" is of 09:31 and may be of either text. The file as it stands is right.
- **The bet's first figure.** I expected more than a third of the host's places to hold second copies; it is 2.1 to 5.0%. The answers with a key twice are many (4.4 to 39.0%, live first), the places few.
- **The bet's reading of the road "send only what the index lacks".** I expected changed records ranked by old fields; the larger loss is every record found by its content.
- **The first two builds of the prototype** were made ahead of `cargo fmt` and ahead of the change that made the rule a function a test can call. Only the probe ran on them; every run in the tables is of the build of the commit.
- **Case c3** first asked `limit` 3, where the tip's answer was full ahead of the dead reference and showed nothing; asked again at 4.
- **The first seeding** was refused with `seeding_marker_absent`, and the first `payload:release` with "no locally compiled release shm_native addon found": both steps stand in the README and I had passed them by. No fault of the product.
- **The time of a write by its kind** was not in the first run of `repair.ts`; a second run under a new principal gave it.
- **The times of the doubled Find** in the third finding are from runs made side by side with others; the quiet series timed the plain Find alone.

### What was not done

- No harness and no model ran, and no person wrote a question: the questions are drawn from the records.
- The remote is one repository's merged pull requests under a modelled tracker (a word match, the newest first, a page of 100 or 30). A tracker's real search, a title that is edited and a record that is deleted were not in it; the records that are gone in the fourth finding are a rule of the seat's.
- The prototype was not run under a lost daemon or an archive, or with references whose fields a page withholds; under a scan bound and under a deadline it was run once each, and the deadline's run shows little (row 23). Its rule has a unit test and no test through the scripted daemon of `crates/daemon/tests/portable_gateway`, and no case file.
- The road "two Finds, merged by the host" was not run; seat h451's finding on the missing count of terms stands for it.
- The other reading of the rule (the higher revision speaks) was not built.
- The whole workspace's clippy and tests and the TypeScript checks were not run; no TypeScript of the product changed.

### The decisions, each with its reason

- **The checkout moved from `ec3143933c` to the tip `c3d6bb2bfd`**, since the goal names the head of the base branch as the system, and the branch is cut there.
- **The target.** The place where the index and the live results meet in one answer: `host_references` is on the default branch since #2644 of 31 December, and none of the four seats dealt for O3.4 ran it beside live candidates.
- **The records from the repository itself**, since the plan names no data set and records made for the rule would only show the rule. Pull request #1448 is left out by its number and its 24 commits by their hashes (seat h495's list) ahead of any read of a subject.
- **The inputs from the release**, as the lead's text gives the road; a person who follows the README takes them by `inputs:fetch`.
- **A reference's fields are the title and the state; a live candidate carries the commit subjects too.** The contract says "No field of a `refer` holds content of the record or text made from it", and a candidate is kept by nobody. So the two copies of one record differ also where the index is level.
- **The questions are asked at 2027-01-01T00:00Z**, eight hours ahead of the tip, so that the remote holds open records (20) and a day-old index holds references that are behind (50).
- **The target answer is "each record once, by its live copy where the host sent one"**, and it is made by the seat's model only after the model gave the tip's own answer in every Find; the prototype, a second and separate implementation, then gave the same answers as the model's target.
- **The prototype behind a variable, in the gateway alone**, so that the tip's answers stay byte for byte, one daemon serves both gateways, and one build serves both rules.
- **The candidate speaks by its key alone, whatever the two revisions**; the second finding gives the other reading and why I did not take it.
- **One principal for each index** in one workspace, so that the memories are shared and no index sees another's references. Its price is the first avenue below.
- **The words for the documents as a commit of their own** (`0d2c9fc54f`), since a word of a document is what the lead's text says a finding becomes; they are true of the tip as it stands and need no change of the product.
- **On the branch each run in a short form, gzipped; the gateway's logs of the runs (one line a Find) stay on the host.**
- No Python, the Node of line 24 first on the PATH, Bun 1.3.14; no review panel and no pull request, by the lead's bounds.

### The branch, and every behavior change

`eid-outside/eid-1/outside-h525-fields`, cut from `c3d6bb2bfd`, pushed, no pull request. Two commits change the product's tree: `4063944e0b` (`crates/portable-gateway/src/find.rs`: the prototype, 67 lines with its test) and `0d2c9fc54f` (`README.md` and `docs/portable-contract.md`: 11 lines of words). The others hold the seat's records under `outside/h525/`.

Behavior: none in a gateway whose process does not hold `EIDNARA_PROTOTYPE_SHADOW` (38,300 of 38,300 Finds as the tip). With it: in a Find that searches candidates and names `host_references`, a reference whose key one of the candidates has is no result and takes no place in the references' cut; it still counts toward the scan bound. Nothing else changes, also not a report's words.

Checked on this host. At `4063944e0b`: `cargo fmt --all --check`; `cargo clippy --locked -p portable-gateway --all-targets -- -D warnings`; `cargo test --locked -p portable-gateway` (46, 2 and 1 passed); `cargo nextest run --profile ci --all-features --locked -p daemon --test portable_gateway` (476 passed, 88 slow, 0 skipped); `scripts/forbid-comment-markers.sh`; `scripts/forbid-tool-literals.sh`; `bun scripts/check-doc-anchors.ts c3d6bb2bfd` ("no citation fails"); `cargo test --locked -p daemon --test portable_build every_case` (2 passed, the case files of both versions on a real build). With the words of `0d2c9fc54f` in the tree: `cargo test --locked` of `portable-contract`, `portable-conformance` and `portable-gateway` (each exit 0), the anchors and the marker script again, and `cargo nextest run --profile ci --all-features --locked -p daemon --test portable_gateway --test portable_isolation --test hidden_pairs --test release_contract_conformance --test lifecycle_cli` (612 passed, 2 slow, 9 skipped). The logs are in `outside/h525/logs/`.

### What comes next, one line an avenue

- `read_references` and the pages behind it (`crates/portable-gateway/src/find.rs`, `crates/daemon/src/kernel_routes/reference.rs`): a Find's time under one principal grew with the references that other principals of the workspace handed in; on a quiet host the Find of all three sources took a median of 7.5 to 8.2 ms with about 3,000 references in the workspace (09:20 UTC) and 14.3 ms with about 9,850 (09:57 UTC), the Find of memory and the live page 4.4 and 7.5 ms; the contract names the cause for memory ("Its time can grow with the whole store").
- `search` in `find.rs`: the rule of the second finding as a ticket's change, with the ruling on one namespace of keys, two sentences, the scripted provider and a case file.
- The rule by the higher revision in place of the key alone: 0 runs; it matters only where a host sends a candidate older than its own hand-in.
- `limit` at most 32: a host that dedupes, filters or rereads behind the answer can show at most 16 of 32; 1,206 of 9,575 answers at 32 were off the target for that reason alone.
- The report of `host_references`: `complete`, `stale` for an index that holds 698 of the remote's 1,161 records as for one that holds all; a count of the references that stand for the principal (seat h472 built a listing) would let a host see an index that was emptied or put back.
- The contract's sentence on a dead reference with the marker of the fourth finding: the retire behind the answer in place of ahead of the second Find.
