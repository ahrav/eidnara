OUTSIDE use: result table of seat h431, part 3 of 3: the rows of the cases s14 to s31, the sentences of the documents held against runs, the walk, and what was not done

## What I need

Nothing. This is an outside seat's result table for the lead. Parts 1 and 2 are `OUTSIDE-use-result-table.md` and `OUTSIDE-use-result-table-2.md`; part 2 names each case's state.

## What I have

### The rows, s14 to s31

| case | request | version | the answer's reports | results | the log line |
| --- | --- | --- | --- | --- | --- |
| s14 | f1, f2 | 2 | memory: complete current; host_records: denied | 3 memory, 0 host_records | `complete` |
| s15 | f1 | 2 | memory: complete current; host_records: complete current | 0 memory, 2 host_records | `complete` |
| s15 | f2 | 2 | memory: complete current | 0 memory | `complete` |
| s16 | f1 | 2 | memory: partial scan_bound current; host_records: complete current | 2 memory, 2 host_records | `partial` |
| s16 | f2 | 2 | memory: partial scan_bound current; host_records: unavailable | 2 memory, 0 host_records | `unavailable` |
| s17 | f1, f2 | 2 | memory: partial deadline current; host_records: complete current | 0 memory, 2 host_records | `partial` |
| s17 | f3 | 2 | memory: complete current; host_records: complete current | 4 memory, 2 host_records | `complete` |
| s18 | f0-daemon-up | 2 | memory: complete current; host_records: complete current | 4 memory, 2 host_records | `complete` |
| s18 | f1-records-alone | 2 | host_records: complete current | 2 host_records | `complete` |
| s18 | f2-both | 2 | memory: unavailable; host_records: unavailable | 0 memory, 0 host_records | `unavailable` |
| s18b | b1 | ? | refused: `daemon_unreachable` | | `daemon_unreachable` cause `discovery_failed` |
| s18b | f1-records-alone | ? | host_records: denied | 0 host_records | `denied` |
| s19 | f1 | 2 | memory: complete current; host_records: complete current; host_references: denied | 4 memory, 2 host_records, 0 host_references | `complete` |
| s20 | call-1 | 2 | memory: complete current; host_records: denied | 4 memory, 0 host_records | `complete` |
| s20 | call-2 | 2 | host_records: denied | 0 host_records | `denied` |
| s20 | call-3 | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"not_served","member":"candidates"}` |
| s20 | call-4 | 2 | memory: complete current | 4 memory | `complete` |
| s21 | f1-keys-out-of-order, f2-matching | 1 | host_records: complete current | 4 host_records | `complete` |
| s21 | f3-no-term, f4-no-match | 1 | memory: complete current; host_records: complete current | 0 memory, 0 host_records | `complete` |
| s21v2 | f1-keys-out-of-order | 2 | host_records: complete current | 4 host_records | `complete` |
| s22 | heavy-escaping-600 | 2 | memory: complete current; host_records: complete current | 4 memory, 4 host_records | `complete` |
| s22 | (none) | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"unread"}` |
| s22 | after-it | 2 | memory: complete current; host_records: complete current | 4 memory, 2 host_records | `complete` |
| s23 | 1024x4096-deadline-5000, 1024x4096-deadline-20 | 2 | memory: complete current; host_records: complete current | 4 memory, 4 host_records | `complete` |
| s23 | 1024x4096-deadline-5 | 2 | memory: unavailable; host_records: complete current | 0 memory, 8 host_records | `unavailable` |
| s23 | 1024x4096-deadline-1 | 2 | memory: unavailable; host_records: unavailable | 0 memory, 0 host_records | `unavailable` |
| s23 | 100x4096-deadline-1 | 2 | memory: partial deadline current; host_records: complete current | 0 memory, 4 host_records | `partial` |
| s23 | 2-small-deadline-1 | 2 | memory: complete current; host_records: complete current | 4 memory, 2 host_records | `complete` |
| s24 | f1-limit-1 | 2 | memory: complete current; host_records: complete current | 1 memory, 0 host_records | `complete` |
| s24 | f2-limit-2 | 2 | host_records: complete current; memory: complete current | 1 host_records, 1 memory | `complete` |
| s24 | f3-one-term-limit-4 | 2 | host_records: complete current; memory: complete current | 0 host_records, 4 memory | `complete` |
| s24 | f4-one-term-limit-5 | 2 | host_records: complete current; memory: complete current | 1 host_records, 4 memory | `complete` |
| s25 | f1-unknown-handle-good-candidates | 2 | memory: denied; host_records: denied | 0 memory, 0 host_records | `denied` |
| s25 | f2-unknown-handle-entry-of-memory | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"not_served","member":"candidates"}` |
| s25 | f3-empty-key | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"candidates"}` |
| s25 | f4-no-fields-entry | 2 | host_records: complete current | 0 host_records | `complete` |
| s26 | upper-ascii, upper-latin1, lower-latin1-asked-upper | 2 | memory: complete current; host_records: complete current | 1 memory, 1 host_records | `complete` |
| s26 | greek-upper | 2 | memory: complete current; host_records: complete current | 0 memory, 0 host_records | `complete` |
| s26 | cyrillic-upper, longer-word, inside-word | 2 | memory: complete current; host_records: complete current | 1 memory, 1 host_records | `complete` |
| s26 | nfd-text-nfc-term, sharp-s-upper, fullwidth | 2 | memory: complete current; host_records: complete current | 0 memory, 0 host_records | `complete` |
| s26 | digits-inside … hyphen (4) | 2 | memory: complete current; host_records: complete current | 1 memory, 1 host_records | `complete` |
| s26 | dotted-capital-i | 2 | memory: complete current; host_records: complete current | 0 memory, 0 host_records | `complete` |
| s27 | call-1 | 2 | memory: complete current; host_records: denied | 0 memory, 0 host_records | `complete` |
| s27 | call-2 | 2 | memory: complete current | 0 memory | `complete` |
| s27 | call-3 | 2 | memory: complete current; host_references: denied | 2 memory, 0 host_references | `complete` |
| s28 | f0 … f39 (40) | 2 | memory: complete current; host_records: complete current | 4 memory, 2 host_records | `complete` |
| s28b | f0 … f39 (40) | 2 | memory: complete current; host_records: complete current | 4 memory, 2 host_records | `complete` |
| s30 | f1-with-candidates, f2-empty-candidates | 1 | refused: `malformed_request` | | `malformed_request` `{"what":"not_served","member":"candidates"}` |
| s30 | f3-no-candidates | 1 | memory: complete current; host_records: denied | 1 memory, 0 host_records | `complete` |
| s31 | (none) | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"not_json"}` |
| s31 | no-operation | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"no_operation"}` |
| s31 | limit-twice | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"repeated_member","member":"limit"}` |
| s31 | candidates-twice | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"repeated_member","member":"candidates"}` |
| s31 | key-twice-in-an-entry | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"repeated_member"}` |
| s31 | candidates-null … field-not-text (4) | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"wrong_type","member":"candidates"}` |

The script's last lines: `Finds answered with reports: 167. Finds refused with malformed_request: 43. Freshness words in the reports: {"current":297}.` The refused lines of s07, s09, s10, s11 and s31 were sent to the pinned build of release 1 too (cases `p-…`): for each of the 31 its log line equals the default branch's.

### Sentences of the documents held against runs

No run contradicted a sentence. Twenty-seven were held against a run, and each was kept. The quotes are of `docs/portable-contract.md` unless the README is named.

| # | The sentence, or its rule | The run that kept it |
| --- | --- | --- |
| 1 | "No two entries share a source and a key." | s11 f1: refused |
| 2 | "keeps nothing: no candidate, field or result enters a log, a file or a store" | 0 files under the data root hold a candidate's word or key; no log line of any case holds one |
| 3 | a source that takes candidates reports "`complete` and `current` unless the deadline rules apply or the provider sees its store lost" | 141 of 143 Finds with candidates; the two others are s18 f2 and s23 at 1 ms |
| 4 | "The setting that turns memory off does not reach `host_records`" | s15 f1: two live records returned, memory none |
| 5 | "under version 1, an absent `candidates` member is no candidates" | s04 f1, f3 |
| 6 | under version 2 "the source reports `unavailable` … and the other sources report as they would if the Find did not name it" | s05 f1, s16 f2 |
| 7 | "An empty list is the host's word that it has no record to rank" | s04 f2, s05 f2: `complete` |
| 8 | "so a Read of it answers `denied`" | s02 r2 |
| 9 | refused "before its handle is weighed, where an entry names a source without that capability or where none of the Find's `sources` has it" | s11 f2, f3, f4; s25 f2 with an unknown handle |
| 10 | "No build of release 1 lists that capability, so release 1 refuses every Find that carries the member, an empty list among them." | s30 f1, f2 |
| 11 | the capabilities of version 1 as the document prints them; `retention` `durable` and `transient` under version 2 | s01: equal, byte for byte; s02 |
| 12 | "a record that holds more distinct terms stands first; of records that hold equally many, memories stand first, the newest first; of two candidates that hold equally many, the one whose key is lower in byte order" | s01, s06, s21, s24 |
| 13 | "Under version 1 the order of the request's `sources` and `candidates` plays no part." | s21 f1; under version 2 it plays none between a memory and a candidate either: s21v2, s24 f2 |
| 14 | "No index of candidates: `stale` is never reached for `host_records`" | 0 of 297 |
| 15 | "A Find of `host_records` alone sends the daemon nothing." | s18 f1: answered with the daemon stopped |
| 16 | at a deadline "returns only the candidates … with `complete` for `host_records` and `partial` for `memory`" | s17 f1, f2; s23 |
| 17 | "A result of `host_records` carries no `provenance`, also under version 2" | s02 |
| 18 | the bounds of candidates: 1,024 entries, 16 fields, 4,096 bytes together, a key of 1 to 512 bytes, a revision of 0 to 2^53-1 | s08, s25 f3: each passes at its bound and is refused one past it |
| 19 | "no term matches across two fields"; letter case; a longer word | s21 f2; s26 |
| 20 | "A provider that sees its store lost … answers no results, the candidates' among them" | s18 f2 |
| 21 | README, the tool mode: "where the launch lists `host_records`, its line in the log lists no capability for it, and a Find that names it reports it `denied`"; a call with an argument the tool does not define answers "`malformed_request` with `isError` set to `true`" | s20 |
| 22 | README: the log's `outcome` is "the least coverage word among the sources that a Find asks for and the binding serves" | every row of parts 2 and 3 |
| 23 | "This build serves no `reference` source." | s19 f1; s25 w2 |
| 24 | "a Find whose 1,024 candidates need heavy escaping can pass it" (the line bound) | s22 |
| 25 | "equal records ranked, query and limit … give equal results in equal order" | s28, s28b: 80 of 80 |
| 26 | where every source reports `complete` and the answer holds fewer results than the limit, "no matching record of that source is left out at all" | s06v2 f2: 9 results at `limit` 32, the five live records and the four memories |
| 27 | "Find's answer": at most `limit` results; one report for each requested source, in the request's order; `gap` with `partial` alone and `freshness` with `complete` and `partial` alone; a result of `host_records` holds the key and the revision as sent | `bun audit.ts` over every answer: 167 Finds, 822 results, 251 of them of `host_records`, "No answer breaks a rule."; it names both of two planted faults |

The one sentence that a run strains: README, "`fault` names the rule that the request broke and, where there is one, the member". In 10 of 28 refused Finds with candidates the line names no member, though one member of the request was at fault (finding `OUTSIDE-use-candidate-refusals`).

### The walk, as a host's engineer with the documents in hand

1. Where the documents say that such a query exists: the README holds `host_records` once and `candidates` once, both in the tool mode's sentence that it serves neither. The contract's sections "Records the host owns" and "What the default branch's build serves" hold the rest.
2. Which build: the pinned build of release 1 refuses (s30). The default branch's build was made by the README's Install in under three minutes on this host.
3. A test memory: the seeding mode, by the README's block; it worked at the first statement.
4. The Bind: its answer lists `{"source":"host_records","operations":["find"],"candidates":true}`. That one member told me the build would take my records.
5. The first candidate: no document holds an example of one (`grep -c '"candidates":\[{'` is 0 for the README and each file of `docs/`), and the three example programs send none. I wrote it from the table of "Records the host owns", and the first Find was answered.
6. Reading the answer: a result holds no text; a Read of the memory gave it, and a Read of the live record is `denied`, as the document says: the host rereads its own.
7. The second kind of source, `host_references`: my first `refer` lacked `order` and was refused with a log line that names no member; the second was `denied`, as the document says of this build.

### What was not done, and what a pass leaves open

- Each case ran once on one host, but for s28 (80 repeats); no figure rests on a time in a log line.
- No harness and no model ran: nothing here says what a model does with a report.
- The path through the five tarballs and `eidnara daemon start` was not walked; the host program was started from the checkout's payload directory.
- The example `live_question` of ticket #2602 was read on its branch and neither built nor run.
- The contract crate's Rust client answers `malformed_request` itself for a value out of range and writes no line, so a host in Rust gets no log line for such a candidate: read in its rustdoc; the crate's test `a_request_the_contract_refuses_is_refused_by_the_client_and_not_written` passed here.
- `host_references` has nothing to run on a real build.

### Lines for the lead, each one avenue

- `docs/DECISIONS.md` and `docs/ROADMAP.md` hold `host_records` 0 times; the reason why memories stand ahead of a host's records at equal term counts is in no record, and the commit that brought it (`e026ff72fb`) gives none.
- The README's listing of `memory_find` spends two sentences on `stale`, a word that no answer of this build can hold.
- With memory switched off, a spanning Find reads `memory: complete, current` beside no memory while four match (s15); earlier seats took the switch, and it is documented.
