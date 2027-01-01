OUTSIDE explore: the live copy speaks for its key: a reference whose key stands among a Find's candidates is no result of that Find (an idea from merge-on-read stores, with a prototype and the comparison)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h525 (explore, fields), for the source's statement O3.4. The finding `OUTSIDE-explore-one-record-two-roads` shows what the tip does where one record of the remote reaches a Find as a reference of the index and as a live candidate. This one is the idea, its prototype and the measured comparison.

**The idea, and the fields it comes from.** A store that keeps a small fresh layer over a large older one never returns both copies of a key. A log-structured merge tree reads its memtable and its older tables through one merge in which the newest copy of a key shadows every older one before the result is cut, and a deletion is a marker in the fresh layer that masks the old entry. A data lake's merge-on-read does the same with a base file and its delta. A resolver and an HTTP cache replace the cached entry by the origin's fresh answer and never set the two side by side. Here the index (`host_references`) is the older layer and the candidates of the Find (`host_records`) are the fresh one: the host fetched them for this question. So: **a reference whose key stands among the candidates that a Find searches is no result of that Find; the candidate is ranked in its place, also where it holds no term of the query.** The reference is taken out ahead of the references' own cut at the limit, so its place goes to the next reference and not to nothing.

**The prototype.** Branch `eid-outside/eid-1/outside-h525-fields`, commit `4063944e0b`, `crates/portable-gateway/src/find.rs` alone: `shadows` (the switch: the variable `EIDNARA_PROTOTYPE_SHADOW` of the gateway's process), `shadowed` (the rule, 16 lines) and one call in `read_references` ahead of `candidates(query, budget, &read)`; with one unit test. For measurement and not for landing. Built as the tip was (payload-manifest digest `bf897f086b36b216a1fc89d0d2328d1f7300356a31e9b9b42e03eee7ffb80aa2`, `sha256: b094f225477f7d60681645b1477a45e0119fa66cc5a905280842ae39a8e30322`), its gateway run against the one daemon of the tip's build.

**The comparison** (the corpus, the three indexes and the questions of the first finding; the Find of all three sources; `bun drive.ts proto-<index> <prototype's eidnara-host> <index> … EIDNARA_PROTOTYPE_SHADOW=1`, `bun analyze.ts`). "Equal to the target" is the whole answer, the same source, key and revision at each place, against each record of the remote once in the build's own order.

| index, order of the sources, page | limit | Finds | tip: a key twice | tip: records kept out | tip: equal to the target | prototype: a key twice | prototype: kept out | prototype: equal to the target |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| level, live first, 100 | 5 | 1,915 | 176 | 69 | 1,739 | 0 | 0 | 1,915 |
| level, live first, 100 | 10 | 1,915 | 294 | 95 | 1,621 | 0 | 0 | 1,915 |
| level, live first, 100 | 16 | 1,915 | 450 | 133 | 1,465 | 0 | 0 | 1,915 |
| level, live first, 100 | 32 | 1,915 | 746 | 181 | 1,169 | 0 | 0 | 1,915 |
| day, live first, 100 | 5 | 1,915 | 161 | 64 | 1,751 | 0 | 0 | 1,915 |
| day, live first, 100 | 10 | 1,915 | 276 | 86 | 1,631 | 0 | 0 | 1,915 |
| day, live first, 100 | 16 | 1,915 | 419 | 127 | 1,480 | 0 | 0 | 1,915 |
| day, live first, 100 | 32 | 1,915 | 705 | 170 | 1,192 | 0 | 0 | 1,915 |
| week, live first, 100 | 5 | 1,915 | 85 | 49 | 1,830 | 0 | 0 | 1,915 |
| week, live first, 100 | 10 | 1,915 | 156 | 52 | 1,759 | 0 | 0 | 1,915 |
| week, live first, 100 | 16 | 1,915 | 236 | 84 | 1,679 | 0 | 0 | 1,915 |
| week, live first, 100 | 32 | 1,915 | 411 | 103 | 1,504 | 0 | 0 | 1,915 |
| day, index first, 100 | 5 | 1,915 | 248 | 1,069 | 1,151 | 0 | 0 | 1,915 |
| day, index first, 100 | 10 | 1,915 | 492 | 2,209 | 916 | 0 | 0 | 1,915 |
| day, index first, 100 | 16 | 1,915 | 742 | 3,152 | 779 | 0 | 0 | 1,915 |
| day, index first, 100 | 32 | 1,915 | 1,112 | 4,715 | 575 | 0 | 0 | 1,915 |
| day, live first, 30 | 5 | 1,915 | 86 | 27 | 1,822 | 0 | 0 | 1,915 |
| day, live first, 30 | 10 | 1,915 | 174 | 40 | 1,725 | 0 | 0 | 1,915 |
| day, live first, 30 | 16 | 1,915 | 296 | 60 | 1,601 | 0 | 0 | 1,915 |
| day, live first, 30 | 32 | 1,915 | 581 | 93 | 1,308 | 0 | 0 | 1,915 |

The prototype's answer is the target in 38,300 of 38,300 Finds, and none holds a key twice; the tip's in 28,697 of them. The rows "index first" are the Finds that name `host_references` ahead of `host_records`: there the tip gives the places to the index's copies, so the live copies that the host sent, and with them the records that only the live page holds, stay below the cut (in 510 results at `limit` 32 a reference that is behind stands in the answer, 158 times ahead of its live copy and 342 times without it). Of the results in the first finding whose reference was behind while its live copy was sent (19, 47, 79 and 180 on the `day` index), the prototype's answers hold 0.

**Word for word on the prototype** (`cases/c-proto.txt`, `cases/c5-proto.txt`; the same requests as at the tip). c1: `"results":[{"source":"host_records","key":"ticket/41","revision":7},{"source":"host_references","key":"ticket/42","revision":2}]`. c2 (`quillfeather open`): `"results":[{"source":"host_references","key":"ticket/42","revision":2},{"source":"host_references","key":"ticket/43","revision":1}]`: the two open tickets, and not the closed one. c3, the candidate with no field for the ticket that is gone: `"results":[{"source":"host_records","key":"ticket/41","revision":7},{"source":"host_references","key":"ticket/42","revision":2}]`: the dead reference is masked in the Find that carries the host's word, with no write ahead of it (at the tip the answer holds `ticket/43`, and the contract has the host retire it and ask again). c4, an empty list: the three references, as at the tip.

**What it costs.** No member on the line, no byte more, no write. Time, on a quiet host, the Find of all three sources on the `day` index at `limit` 10 and 32, 3,830 Finds a run, the runs in the order tip, prototype, prototype, tip, three rounds (`series-time.sh`, `times.md`): the tip's gateway against itself differs by -3.2 to +4.3% in the median of a run (7.48 to 8.20 ms), the prototype against the tip's mean of the round by -3.0 to +0.4%, and the 95th stand at 10.53 to 12.46 ms (tip) and 10.64 to 11.94 ms (prototype). So the prototype's time is inside one build's own spread; the rule is one hash set of the candidates' keys and one pass over the references read. A Find sends 99 KB here (the live page with its content), which is most of its time on both builds.

**What stays as it was.** The prototype's build without the variable: 38,300 of 38,300 Finds with the tip's results and reports (`same.log`). With the variable: every Find that does not carry both, the roads `live` and `index`, 45,960 of 45,960 over the three indexes; a version 1 binding, 7,660 of 7,660. The reports of every Find: unchanged words (`complete`, `current` and `complete`, `stale`). A reference that is left out still counts toward the scan bound. A record whose live copy the host did not send stands by its index copy as before (with a tracker's page of 30, 18 to 134 references that are behind stand in the prototype's answers, as in the target), so the host's reread of each reference before it shows it stays its duty.

**Checked on the prototype at `4063944e0b`.** `cargo fmt --all --check`; `cargo clippy --locked -p portable-gateway --all-targets -- -D warnings`; `cargo test --locked -p portable-gateway` (46, 2 and 1 passed, the new test among them); `cargo nextest run --profile ci --all-features --locked -p daemon --test portable_gateway` (476 passed, 88 slow, 0 skipped). The two marker scripts, the document anchors and the real-build target's case files are in the result table. The whole workspace's clippy and tests and the TypeScript checks were not run.

**What landing it would take, as I read it.** (1) A ruling that a key of `host_records` and the same key of `host_references` name one record of the host; the contract says of both that the key is the host's own, and says it nowhere of the two together. (2) Two sentences of `docs/portable-contract.md`: under "Records the host owns", that a reference whose key a searched candidate of the same Find has is no result of that Find and takes no place; and in the coverage rule, that `complete` for a `reference` source then speaks of the references less those. (3) The scripted provider's order and one case file of version 2 that states it; the gateway's rule is the 16 lines of `shadowed`. (4) One choice I made and a lead may make otherwise: the candidate speaks whatever the two revisions are. The other reading, the higher revision wins, keeps a newer reference over an older candidate; a reference's revision may lawfully trail ("A new revision alone asks for no new `refer`"), and a candidate older than the host's own hand-in is the host's fault, so I took the key alone.

**Limits.** The corpus and the questions of the first finding: one repository, a modelled tracker. The prototype was not run under a deadline, a lost daemon or a scan bound reached; its unit test holds the rule and no test drives it through the scripted daemon. The tombstone (c3) is one made-up case. Files: `tables-proto-level.md`, `tables-proto-day.md`, `tables-proto-week.md`, `tables-day-mrh.md`, `tables-day-p30.md`, `tables-plain-day.md`, `times.md`, `same.log`, `cases/` under `~/research/outside/` and `outside/h525/` on the branch.
