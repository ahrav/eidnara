OUTSIDE explore: the result table of the seat h505 (the order of writing, which a Find's results do not carry)

## What I need

Nothing. This is an outside seat's result table for the lead, filed ahead of the result note. Its second part is `OUTSIDE-explore-table-2.md`.

## What I have

Seat h505 (explore, fields), from 03:51 UTC on 1 January 2027, a bet of four hours that ended ahead of them, host x86_64, for the source's statement O1.2. Bet: `OUTSIDE-explore-bet.md`. Findings: `OUTSIDE-explore-no-order-of-writing.md` (1), `OUTSIDE-explore-place-by-writing.md` (2), `OUTSIDE-explore-tidying-by-list-order.md` (3), `OUTSIDE-explore-twins-and-wrong-builds.md` (4). Branch `eid-outside/eid-1/outside-h505-fields`, no pull request. The default branch was read at `19d5f0b1c2`; every run is of a release build of that commit or of the prototype's commit `dcbba93538`, with the eight locked inputs taken from the release `eidnara-2026.12.29` on GitHub (8 of 8 against the lock) and not by `bun run inputs:fetch`.

### Each thing tried

| # | What I did | What I saw | Count or bytes |
| --- | --- | --- | --- |
| 1 | Read `earlier-bets.md` and the commit subjects of 418 outside branches (the branches of the stopped seats left out by name ahead of any read) for a part under O1.2 that no seat took. | Taken already: a walk of two scopes merged (h287, h323, h347), a result's count of terms (h495), an unchanged answer (h478), a fair cut across sources (h366), a Find with content (h68), a listing (h181, h472). No subject names an order or a time of writing in an answer. | 3,091 subjects read |
| 2 | First look: two records by `gateway --seed` ("the harbor opens at six", then "the harbor opens at seven since the new lock was built"), one version 2 binding, two Finds and two Reads on the tip's build. | "harbor opens": the later record first. "when does the harbor open at six": the earlier record first. Both Reads answer `content`, revision 1, the same `provenance` word for word. | 2 Finds, 2 Reads |
| 3 | The evaluator's stale-fact world, `fact_world(0x5EED_B000_0000_0002, 128)`, written by 384 `put`s of the contract's `write` in the order of its turns; each of 128 subjects asked in 5 wordings at the limits 1, 2, 8, 32 on the tip's build, twice. | The later statement first in 1,534 Finds, the earlier first in 1,024 (all Finds of the two wordings that name the earlier value), neither a result in 2; the earlier statement the only one of its pair in 258 (256 at limit 1). `complete` and `current` in every report. Two runs, rows equal. | 2,560 Finds a run; 384 of 384 `written` |
| 4 | Compared the two results of a pair in one answer, and the two Reads. | They differ in the key alone (and the Reads in the summary). No member orders them. | 12 answer lines kept word for word in finding 1 |
| 5 | Asked whether the keys carry the order. | Of 383 neighbouring pairs of keys in writing order, 193 rise in byte order. | 50.4 percent |
| 6 | Read a copy of the kernel store with `sqlite3 -readonly`. | `object_registry.created_commit_seq` 5 and 207 for the first pair; `commit_log.recorded_at` 1798777295431 and 1798777296186. | 394 commits in the store |
| 7 | Prototype: `recency` in each version 2 result of memory (commit `dcbba93538`), the same store, the same Finds. | Both statements are results in 1,906 Finds; `recency` names the later one in 1,906 and the earlier in 0; the earlier one stands first in the list in 766 of them. Every other column equal to the tip's run. | 2,560 Finds, 27,520 results |
| 8 | The answers' bytes on the two builds. | 4,336,176 and 4,681,136 bytes over the 2,560 answer lines. | +344,960 bytes, 12.5 a result, 8.0 percent |
| 9 | The time of a Find on the two builds, in turns, four runs each behind a restart of the daemon, idle host. | Medians 1.440 to 1.470 ms (tip) and 1.420 to 1.490 ms (prototype); means of the medians 1.450 and 1.465; at limit 32, 2.400 and 2.415. | same-build spread 2.1 and 4.9 percent; difference 1.0 percent |
| 10 | How far the list's order tells the order of writing, on the prototype's answers. | Of 1,920 answers with two or more results, the first result is the one written last in 420 (383 of 640 at limit 2, 26 of 640 at limit 8, 11 of 640 at limit 32), and the whole list stands in writing order in 388. | 1,920 answers |
| 11 | `workspace archive`, `export`, `restore` on the first data root and `workspace import` under a second, tip's build; the 2,560 Finds there. | The export's file holds 384 lines in writing order and no time. The import wrote 384 commits, 2 to 385. Rows equal to run 3 in every column; the results name no author (as the README says); `recorded_at` of the first pair is now 1798778383831 and 1798778384552. | 2,560 Finds; the time moved by 18 min 8 s |
| 12 | A host that tidies by the contract alone (Find at limit 8, a Read of each result, `retire` of one of two statements of a subject), by the list's order and by `recency`, under two wordings. | By order, with the question that names the earlier value: the later statement retired in 128 of 128, on both builds. By `recency`: the earlier retired in 128 of 128. With the world's own question both rules retire the earlier in 126 of 126. On the tip's build the rule `recency` decides 0 of 128. | 6 runs of 128 pairs |
| 13 | The 2,560 Finds behind each tidying. | Behind "order, held-stale": the earlier statement alone in 2,548 Finds, the later in 0. Behind "recency, held-stale": the later alone in 2,556, the earlier in 0. | 2,560 Finds a run |
| 14 | The branch's tests and the repository's checks at `dcbba93538`, and the daemon's gateway target again at `06f6b9b1c7`. | 1,524 tests passed, 0 failed, in the three portable crates and five targets of the daemon; clippy of the workspace with `-D warnings` exit 0; fmt, doc, doc anchors and the three `forbid-*` scripts pass. At `06f6b9b1c7` the gateway target's 458 pass again. | logs under `outside/h505/checks/` |
| 15 | What the always-present member turns in the standing tests. | 25 of 456 tests of `portable_gateway` (24 on the doubles, 1 on the fixture daemon) and 1 of 37 of `portable_isolation` compared a version 2 answer whole and failed; none elsewhere. | 26 tests |
| 16 | Four wrong builds of `place_by_writing` against the three gateway tests of the branch. | Each is rejected by at least one test: the oldest commit as place 1 and the commit's own number by all three; a counted empty place by the unit test alone; each source's results placed apart by the test on the doubles alone. | 4 of 4 rejected; a scripted provider whose places are reversed is rejected by that provider's own test (commit `49913b1520`) |
| 17 | GitHub's checks on the pushed heads, read once. | No check run on `17d6c233cb` or `522900aad8`; the later heads were not asked again. | 0 |
| 18 | Twins on the prototype's build: a workspace with the world beside 128 notes of a second principal's own and, between its turns, 384 records of another workspace, against a workspace with the world alone; the 2,560 Finds asked of both as one principal. | Equal in every result (turn, revision, label, provenance, `recency`) and every report. The creating commits differ (the first pair lies 472 commits apart in the one and 202 in the other). Control: the second principal finds 8 of its own notes among 32 results, the reader none. | 2,560 of 2,560 equal; 27,520 results |
| 19 | A second world, `fact_world(0x5EED_B000_0000_0003, 128)`, the same way on the prototype's build. | Both statements are results in 1,904 Finds, `recency` names the later one in 1,904 and the earlier in 0; the earlier one stands first in 764 of them and in 1,024 of all; the earlier alone in 260, the later alone in 388, neither in 8. | 2,560 Finds |
| 20 | The control: the first world with each restatement sent as a `correct` of its subject's first statement (256 `put`s, 128 `correct`s), prototype's build. | The earlier text is a result of 0 Finds; the record, at revision 2 with the later text, in 2,556; neither in 4. A Read of the first pair answers `{"outcome":"changed","key":"mem_87bb…","revision":2}`. | 2,560 Finds |
| 21 | The same 2,560 Finds on a version 1 binding: on the prototype's build over the first data root, and on the tip's build over the imported copy of row 11. | The counts of row 3. A result holds `source`, `key`, `revision` and `label` alone, on either build; no `recency`. The answer lines of the two runs are byte for byte equal. | 2,560 lines, 2,960,176 bytes, one SHA-256 |
| 22 | A trial of the standing lane of generated sequences (`crates/daemon/tests/portable_gateway/sequences.rs`), not kept on the branch: `recency` added to the form in which it compares two providers' results, then the scripted provider's places reversed. | With the member compared, the 25 tests of `planted`, `draws` and `sequences` pass and the real build's lane runs its 24 sequences alike in 12.4 s. With the scripted provider's places reversed, the 13 tests of `draws` and `sequences` pass as well: 2 of 20 of the lane's Bind draws offer version 2. | 1 wrong build, not rejected |

### Each case in which O1.2 was not met

Each is a case of two records that no writer linked. Where the later statement is a correction of the earlier one, which is the contract's own road, the earlier text is in no answer (row 20).

1. A candidate comes with no freshness that a caller can use. In 2,560 of 2,560 Finds on the tip every result of memory carried `source`, `key`, `revision`, `label` and `provenance` (scope and author) and no member that says when it was written or how it stands to another result; the source's `freshness` was `current` in all and speaks of derived state, which this build does not have.
2. The one result read comes with none either. A Read's `content` answer for the earlier and for the later statement of a pair differ in the summary alone (rows 2 and 4).
3. The list's order stands in for it and is wrong where the query names the earlier value: 1,024 of 2,560 Finds put the superseded statement first, 256 give it alone at a limit of 1 beside `complete` and `current` (row 3).
4. A caller that acts on it loses the current record: 128 of 128 later statements retired by a host that keeps the first of two contradicting results (row 12).

### Each sentence of the documents that a run contradicts

None. The runs stand on the contract's own sentences: "The revision gives neither a writing time nor a position in the store" (under Read), "the order of results beyond the two ranking guarantees" (among what a client relies on none of), and the ranking that the document states for this build ("a record that holds more distinct terms stands first; of records that hold equally many, memories stand first, the newest first"). The README's sentences on an import ("Each memory keeps its key and its revisions", and an author kept "only where the import that stores it names that person") held in row 11.

### The decisions I took, each with its reason

| Question | What I chose | Why |
| --- | --- | --- |
| Which part under O1.2 | The freshness of each candidate and of the result read, as the order of writing. | It is one of the statement's five named attributes, the contract says in words that no answer carries it, and no earlier seat's branch touches it. |
| An order or a time | An order: a dense rank among the answer's own results. | It names no position in a store and no count, so the section on what no answer reveals stands unchanged; it does not depend on the host's clock; and it survives an export and import, which the time does not (row 11). |
| In every version 2 result, or only where a Find asks | In every one. | An answer field is the lightest change the contract's rules on evolution allow; a request member needs a capability word. It costs 12.5 bytes a result and turned 26 standing tests. The other form is named in finding 2 for the ticket to rule. |
| The name | `recency`. | The gateway's own name for the value it ranks by. |
| A value a client cannot read | It reads as absent, and the line still decodes. | An absent `recency` states no order and claims nothing, unlike an absent `applies_to`. |
| The 24 tests of the doubles that compare an answer whole | Their helper takes the member out and first holds each answer to three rules (a host's record has no place; the results of memory have one each or none; the places run from 1 with none left out); five new tests hold the places themselves. | Stating the place at some fifty call sites of the doubles' helpers was beyond the bet's time; finding 2 says how a ticket would do it. |
| The records | The evaluator's own world of statements and restatements, by `put`. | Its doc comment says that "only order says which value is current", and it is the repository's, not the seat's. |
| A Read's writing time, which the bet also named | Not built. | It needs a member on `kernel.read`'s rows, a change of the internal wire with its document and its TypeScript peers; and row 11 shows that the time would not survive a hand-over. |

### What I did not do, and what is left

- No run with a model, so no pair that the product's capture stored. The ROADMAP counts 104 failing probes of changed statements on that road; how many of them stand as two records was not measured.
- The tool mode adds no sentence for the member, and no case file holds it (the case loader has no expectation for a result's place).
- No client rule holds an answer's places to its own results (a place above the count of results that carry one decodes); the contract crate holds the bound of 1 to 32 alone.
- The lane of generated sequences does not hold the member: given it to compare, it passes a scripted provider whose places are reversed (row 22), so a ticket would draw more Binds of version 2 there or add a lane of its own.
- The rest of the workspace's tests and the TypeScript packages' checks were not run; no TypeScript file changed.

### Further avenues, one line each

- A Read's `provenance` with the writing time: the daemon already tells a native session the day ("(stated 2026-03-01; contested 2026-04-09 by …)", `line_mark` and `utc_day` in `crates/daemon/src/canonical_memory.rs`, from `commits_recorded_at`), and a contract host is told none; an import resets the time (row 11).
- The answer that holds the earlier statement alone (258 of 2,560 Finds, 256 at a limit of 1): no order among results reaches it; a host that asks at a limit of 2 or more sees both in 127 of 128 pairs under the wording that names the earlier value.
- The export's file carries the order by its lines alone and names no time: an import that wrote its revisions in one commit, or a file whose lines were sorted, would give every imported record one place. I did not look for a test that holds the file's order to the order of writing.
