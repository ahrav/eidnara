OUTSIDE explore: an answer names no terms, so a host cannot tell whether it selected its records by the provider's; a prototype names them, and then a host can select, check, and send no text at all

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h495 (explore, fields), for the source's statement O3.4; x86_64 by `uname -m`; 01:41 to 02:45 UTC on 1 January 2027; default branch at `479679e536`; branch `eid-outside/eid-1/outside-h495-fields`, prototype commit `27f0e2181b`, no pull request. This is the second finding of one bet. The first, `OUTSIDE-explore-best-limit-records-suffice`, holds the build, the two remotes (1,148 merged pull requests and 13,044 commits of this repository, against 161 seeded memories), the 1,950 questions, the roads and their table, and the fact this one builds on: the gateway keeps the best `limit` candidates of a Find before it merges, so the best `limit` records of a remote, by the build's count of the Find's terms and then the key, give the answer that all of its records would give (0 of 9,750 and 0 of 975 answers differ).

**What a host lacks at the tip.** To select those records the host's system needs the Find's terms, and they are the provider's. Three ways to come by them stand in the repository, and none is sound by itself:

- The contract crate publishes the reference function's `query_terms`. The gateway takes other terms: it leaves 32 stop words out where another term stands (`scan_query` and `STOP_WORDS` in `crates/portable-gateway/src/find.rs`). A host that selects by `query_terms` (the road `ref`) gets an answer that is not the whole remote's in 98 of the 369 questions as written at `limit` 32 (1, 7, 23, 42 at `limit` 1, 2, 5, 10; 0 of 1,581 questions without a stop word), each with `complete`, `current` beside both sources.
- The contract's document states the build's rule ("What a build of release 1 serves": the stop words, a term inside a longer word too). A host that follows it (the road `doc`) is right in 9,750 of 9,750. But "Scoring is the provider's and may change between builds", and an answer does not say which terms it was made with, so a host on the next build is the road `ref` again and cannot see it.
- The rule is written over one runtime's Unicode tables. Five made-up cases (`bun unicode.ts`, `cases/u01-outside-ascii.md`), the host's terms being the document's rule written in JavaScript as "a letter, a number or `_`" (`\p{L}`, `\p{N}`), as this repository's TypeScript plugins split in their own search (the comment of `query_terms` in `crates/portable-contract/src/rank.rs` names that difference):

| case | question | the host's terms | the answer's `terms` | `matched` of the record that holds the words | the host's count of it |
| --- | --- | --- | --- | --- | --- |
| ASCII | "harbor opens" | "harbor" "opens" | "harbor" "opens" | 2 | 2 |
| Devanagari | "हिन्दी नियम" | "यम" | "हिन" "दी" "नियम" | 3 | 1 |
| Thai | "ท่าเรือ" | "าเร" | "าเรือ" | 1 | 1 |
| Arabic, short vowels written | "مِينَاء" | "ين" "اء" | "مِينَاء" | 1 | 2 |
| German | "Straße ÖFFNET" | "straße" "öffnet" | "straße" "öffnet" | 1, 1 | 1, 1 |

In three of the four scripts outside ASCII the terms differ, and with them the counts that a selection sorts by. The corpus is ASCII alone, so its figures say nothing of this; the cases show only that another runtime cannot take the terms from the document, which the contract allows ("Which parts of a query count as terms is the provider's").

**The prototype.** Commit `27f0e2181b`: three files of `crates/portable-gateway/src` (`find.rs`, `lib.rs`, `serve.rs`; 66 lines added, 5 removed), for measurement and not for landing. Where the gateway's process holds the variable `EIDNARA_PROTOTYPE_TERMS`, a found answer on a version 2 binding carries two members more: `terms`, the terms the Find counted (those of `scan_query`), and in each result `matched`, its count of them. Without the variable, and on a version 1 binding, an answer is the tip's. One question word for word (`bun show.ts <the prototype's eidnara-host> 3 'the scan bound of a Find'`, `cases/p01-one-question.txt`), first a Find of `host_records` alone with an empty list, which sends the daemon nothing:

```
> {"find":{"request_id":"f1","handle":"(handle)","query":"the scan bound of a Find","sources":["host_records"],"limit":1,"deadline_ms":5000,"candidates":[]}}
< {"request_id":"f1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"host_records"}],"terms":["scan","bound","find"]}
```

then the spanning Find with the service's best three by those terms, each candidate's one field being the terms it holds and no text (430 bytes, where the same three with their texts are 8,650):

```
> {"find":{"request_id":"f3","handle":"(handle)","query":"the scan bound of a Find","sources":["memory","host_records"],"limit":3,"deadline_ms":5000,"candidates":[{"source":"host_records","key":"pr/1045","revision":1,"fields":["scan bound find"]},{"source":"host_records","key":"pr/1196","revision":1,"fields":["scan bound find"]},{"source":"host_records","key":"pr/1197","revision":1,"fields":["scan bound find"]}]}}
< {"request_id":"f3","results":[{"key":"mem_7c3365f09688b55aa13cc77aa5928951","label":"inferred","matched":3,"provenance":{"scope":"workspace"},"revision":1,"source":"memory"},{"key":"pr/1045","matched":3,"revision":1,"source":"host_records"},{"key":"pr/1196","matched":3,"revision":1,"source":"host_records"}],"sources":[{"freshness":"current","outcome":"complete","source":"memory"},{"freshness":"current","outcome":"complete","source":"host_records"}],"terms":["scan","bound","find"]}
```

The Find with the three texts (`f2` in the file) has the same results and reports. The prototype writes its line from a map, so the members of its answers stand in alphabetical order; a landed member would keep the tip's order.

**What the runs show.** Four roads through the real gateway, each against the whole remote's answer (the tournament's, through the tip's gateway), over 1,950 questions at `limit` 1, 2, 5, 10 and 32 on the first remote and 195 on the second (`table-a.md`, `table-c.md`; runs `proto-a`, `proto-b`, `proto-sig-a`, `proto-sig-b`, `c-proto-a`, `c-proto-b`, `tip-a`, `c-tip-a`):

| road | what the host does | answers not the whole remote's | Finds a question, mean | bytes to the gateway at `limit` 32, mean (first; second remote) |
| --- | --- | --- | --- | --- |
| `checked` | selects by its own belief (`query_terms`), holds the answer's `terms` against it, and where they differ selects by the answer's and asks once more | 0 of 9,750; 0 of 975 | 1.14; 1.16 | 73,706; 45,861 |
| `probe` | reads `terms` from a Find of `host_records` alone with an empty list, then selects | 0 of 9,750; 0 of 975 | 2 | 62,835; 38,098 |
| `signature` | as `probe`, and sends the terms each record holds in the text's place | 0 of 9,750; 0 of 975 | 2 | 2,649; 3,191 |
| `sentinel` (the tip's gateway, no member) | sends its believed terms as candidates to a Find of `host_records` alone, takes those that come back for the provider's terms, then selects | 0 of 9,750; 0 of 975 | 2 | 63,012; 38,275 |
| for comparison, the tournament (the tip's gateway) | sends every record | 0 | 3; 14 | 1,202,279; 9,632,162 |

- 108,585 answers of the first remote name their terms (18,685 of the second). In none do the results stand otherwise than by their counts, the most first.
- The terms an answer names are the document's rule for this build in 1,950 of 1,950 questions, and the reference function's alone in 1,683.
- Of 402,387 live records among the results of the roads that ship text (78,355 on the second remote), the host's own count of the answer's terms in the record's text differs from `matched` in 0. So a host can hold its own counting against the provider's in every answer it gets.
- `checked` found its belief wrong in 1,335 of 9,750 questions by limit (all among the questions as written: 1,335 of 1,845) and asked once more. At the tip the same belief is the road `ref`, with nothing to hold it against.
- `signature`: the gateway counts in the field of held terms what it would count in the text, since a term stands in that field only as a held term or inside one. The text of a record that the person may read then never reaches the provider's process, its pipe or a crash of it; the host reads the winners again through its own access, as the example does already. The project's record D136 holds "A host's own records stay the host's ... Eidnara ranks what the host sends with a question and keeps none of it" (`docs/DECISIONS.md`); on this road what the host sends holds none of it to keep. Medians of the road at `limit` 32: 2.01 ms against the tournament's 8.79 (first remote; one build against itself 0.1 to 2.2% on the tip's runs, 0.1 to 1.3% on these).
- `sentinel` shows that the member tells a host nothing it cannot already measure: a candidate is a result exactly where its text holds a term, so a Find answers which believed terms the provider took. It costs a Find, and it cannot tell a term from a word that a term stands inside (the stop word `then` beside the term `he` comes back too), which the member can: for the question "he then went" the tip answers all three one-word candidates `he`, `then` and `went`, and the prototype names the terms `["he","went"]` (`cases/s01-sentinels-tip.txt`, `cases/s01-sentinels-prototype.txt`).
- Without the variable the prototype's build answers as the tip's in 78,000 of 78,000 Finds and names no terms; with it, the tournament's answers are the tip's in 9,750 of 9,750 and 975 of 975 but for the two members. The stock example `live_question`, through the contract crate's client, reads the prototype's answers with the variable set and prints the line it prints at the tip but for the time (`cases/e03-stock-client-on-the-prototype.*` against `cases/e02-at-the-bound.*`), so the members break no client of this repository.
- Checked at `27f0e2181b` on this host: `cargo fmt --all --check`; `cargo clippy --locked -p portable-gateway --all-targets -- -D warnings`; `cargo test --locked -p portable-gateway` (44, 2 and 1 passed); `cargo nextest run --profile ci --all-features --locked -p daemon --test portable_gateway` (449 passed, 89 of them slow, 0 skipped); `scripts/forbid-comment-markers.sh` and `scripts/forbid-tool-literals.sh` (exit 0 each); logs under `~/research/outside/logs/`. The whole workspace's clippy and tests, the TypeScript checks and the real-build test target were not run.

**Where it stands.** `crates/portable-gateway/src/find.rs` at `479679e536`: `STOP_WORDS` (line 59), `scan_query` (69), `Query::terms` (the matcher is made once for a Find); `crates/portable-gateway/src/lib.rs` line 1159: "Find writes nothing and keeps no row beyond its answer, which holds no store position, score or count of rows read"; `crates/portable-contract/src/rank.rs` line 60: "no answer exposes its reasons"; `docs/portable-contract.md` line 809 ("Scoring is the provider's and may change between builds"), line 854 ("an answer shows no rank"), line 1670 (the stop words).

**What I would change.** Under version 2, which no release has published: a found answer names `terms`, the terms the provider searched the records for, and a result may name `matched`. The contract would say of `terms` what it already says of matching: a record that holds none of them is no result; they state nothing more of the scoring, and a provider may take other terms in its next build, which the member then shows. That keeps "Scoring is the provider's" and gives a host four things: a selection by the provider's own terms in any runtime, a check of its own counting in every answer, notice of a changed rule at the first answer instead of never, and the road on which no record text leaves the host. Seat h451 asked for a result's count for a host's own merge (`OUTSIDE-explore-answer-carries-no-count`, its member was not built); this is a second use of that member, and the prototype builds it. The cost at the gateway is the terms' bytes in each answer (three words in the line above); a tool caller's answer could leave both members out, since the tool mode takes no candidates.

**What a pass leaves unestablished.** The same as the first finding's: two ASCII remotes from one repository, questions drawn from the records, a service that is the driver's own scan. Beyond it: `terms` and `matched` let a host check the terms and the counts of the results it got back, and nothing in an answer proves the order of records that were not sent; that order (more terms first, then the lower key) is the build's, stated by its document. The five cases outside ASCII are made up and show a difference of terms, not a wrong answer on a corpus. The contract crate's typed answer has no place for the members; the example reads `terms` through a side door of the client in a prototype of its own (finding `OUTSIDE-explore-example-above-the-bound`), and no case file was written. Whether a host may rely on `terms` for a selection at all is the contract's to say; the prototype states nothing in the document.
