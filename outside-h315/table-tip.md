cases 8480; sizes 5, 8, 12, 20, 40, 60, 80, 120, 150, 250, 300, 1000, 1500, 3000; errors of the harness 22

| Law | gw1 | gw2 | tool | oc | pi | largest store held |
| --- | --- | --- | --- | --- | --- | --- |
| L01-irrelevant-insert | 46 / 0 | 46 / 0 | 45 / 0 | 45 / 0 | 43 / 0 | 3000 |
| L02-write-order | 77 / 0 | 63 / 0 | 63 / 0 | 48 / 0 | 49 / 0 | 3000 |
| L03-limit-prefix | 63 / 0 | 62 / 0 | 61 / 0 | 51 / 0 | 50 / 0 | 3000 |
| L04-question-word-order | 47 / 0 | 45 / 0 | 45 / 0 | 44 / 0 | 45 / 0 | 3000 |
| L05-question-letter-case | 46 / 0 | 44 / 0 | 45 / 0 | 45 / 0 | 44 / 0 | 3000 |
| L06-question-spaces | 46 / 0 | 45 / 0 | 44 / 0 | 43 / 0 | 44 / 0 | 300 |
| L07-question-other-white-space | 46 / 0 | 45 / 0 | 44 / 0 | 44 / 0 | 44 / 0 | 300 |
| L08-question-repeated-word | 45 / 0 | 44 / 0 | 45 / 0 | 44 / 0 | 43 / 0 | 300 |
| L09-question-punctuation | 44 / 0 | 44 / 0 | 45 / 0 | 45 / 0 | 43 / 0 | 150 |
| L10-omitted-words | 45 / 0 | 47 / 0 | 43 / 0 | 116 / 34 | 118 / 33 | 3000 |
| L11-letter-case-other-scripts | 45 / 5 | 45 / 12 | 44 / 6 | 45 / 7 | 43 / 4 | 150 |
| L12-retire-one | 62 / 0 | 63 / 0 | 60 / 0 | 50 / 0 | 52 / 0 | 3000 |
| L13-corrected-back | 56 / 1 | 56 / 0 | 54 / 0 | 45 / 0 | 44 / 0 | 3000 |
| L14-neighbour-workspace | 45 / 0 | 44 / 0 | 45 / 0 | 44 / 0 | 43 / 0 | 300 |
| L15-terms-union | 61 / 0 | 61 / 0 | 60 / 0 | 51 / 0 | 51 / 0 | 3000 |
| L16-find-then-read | 87 / 0 | 88 / 0 | 87 / 0 | n/a | n/a | 3000 |
| L17-asked-twice | 61 / 0 | 61 / 0 | 62 / 0 | 51 / 0 | 49 / 0 | 3000 |
| L18-pivot-record | 45 / 1 | 45 / 0 | 43 / 1 | 43 / 0 | 43 / 0 | 3000 |
| L19-expiry | 45 / 0 | 46 / 0 | 45 / 0 | 44 / 0 | 44 / 0 | 3000 |
| L20-own-record | n/a | 253 / 0 | n/a | n/a | n/a | 3000 |
| L21-own-or-shared | n/a | 222 / 0 | n/a | n/a | n/a | 300 |
| L22-split-over-two-workspaces | n/a | 280 / 0 | n/a | n/a | n/a | 300 |
| L23-source-left-out | 112 / 0 | 112 / 0 | n/a | n/a | n/a | 300 |
| L24-versions-and-tool-mode-agree | n/a | 284 / 0 | n/a | n/a | n/a | 3000 |
| L25-roads-agree | n/a | n/a | n/a | 371 / 7 | n/a | 300 |
| L26-people-model | n/a | 364 / 0 | n/a | n/a | n/a | 3000 |
| L27-host-records-order | 151 / 0 | 152 / 0 | n/a | n/a | n/a | 150 |
| L28-text-letter-case | 61 / 0 | 61 / 0 | 61 / 0 | 60 / 0 | 61 / 0 | 300 |
| L29-text-separators | 35 / 0 | 35 / 0 | 35 / 0 | 35 / 0 | 34 / 0 | 300 |
| L30-unheld-words | 36 / 0 | 35 / 0 | 35 / 0 | 35 / 6 | 34 / 5 | 300 |
| L31-caution-mark | 38 / 0 | 38 / 0 | 36 / 0 | 37 / 0 | 37 / 0 | 3000 |
| L32-hiding-mark | 37 / 0 | 37 / 0 | 37 / 0 | 37 / 0 | 35 / 0 | 3000 |
| L33-stated-counts | n/a | n/a | n/a | 62 / 0 | 62 / 0 | 300 |
| L34-every-id-leads-to-the-content | 26 / 0 | 26 / 0 | 26 / 0 | n/a | n/a | 40 |
| L35-writer-in-find-and-read | n/a | 78 / 0 | n/a | n/a | n/a | 40 |
| L36-restart | 17 / 0 | 16 / 0 | 16 / 0 | 15 / 0 | 15 / 0 | 3000 |

Each cell: cases run / cases broken.

- L01-irrelevant-insert: adding a record that holds no term of the question changes no answer. Follows from: Find, Matching: "A record of `memory` that matches no term of the query is no result."
- L02-write-order: the order of writing changes only the order among records that hold equally many terms, newest first. Follows from: Default branch's build: "a record that holds more distinct terms stands first; of records that hold equally many, memories stand first, the newest first"
- L03-limit-prefix: a smaller limit gives the first results of a larger one, and fewer results than the limit are all there are. Follows from: Find, Ranking: "the results are at most `limit` entries, ranked contiguously from the top"; caller's action for `complete`: "fewer results in the whole answer than the limit means no other record of the source matched"
- L04-question-word-order: a question's words in another order ask the same. Follows from: expected (the build ranks by the count of distinct terms held)
- L05-question-letter-case: a question in another ASCII letter case asks the same. Follows from: Find, Matching: "holds the term, compared without regard to ASCII letter case"
- L06-question-spaces: a question with doubled, leading and trailing spaces asks the same. Follows from: Find, No term: "In a query that holds ASCII letters and spaces (U+0020) alone, each term is one whole run of its letters."
- L07-question-other-white-space: tabs, line feeds and no-break spaces between a question's words ask the same. Follows from: expected (which parts of a query count as terms is the provider's)
- L08-question-repeated-word: a word said twice in a question asks the same. Follows from: expected (the build counts distinct terms)
- L09-question-punctuation: commas, quotes and a question mark around a question's words ask the same. Follows from: expected (which parts of a query count as terms is the provider's)
- L10-omitted-words: one of the build's 32 omitted words beside a question's words asks the same. Follows from: Release 1 build: "it omits every whole term equal to `an`, `and`, ... when at least one unlisted term is present"
  - oc: 34 broken (store sizes 5,8,12,20,40,80); smallest: 1 record(s), 1 statement(s), repro `--repro L10:oc:12:1957865067`; "quokka" gives [] complete//omitted=0/delivered=0; "or quokka as" gives [r8] complete/lexical/omitted=0/delivered=1
  - pi: 33 broken (store sizes 5,8,12,20,40,80); smallest: 1 record(s), 1 statement(s), repro `--repro L10:pi:8:475671901`; "gazebo garden" gives [] complete//omitted=0/delivered=0; "be but garden gazebo" gives [r7] complete/lexical/omitted=0/delivered=1
- L11-letter-case-other-scripts: a word of another script in the other letter case asks the same. Follows from: expected; Find, Matching leaves it to the provider: "outside ASCII under whatever lowering, case folding or Unicode normalization the provider applies to each side"
  - gw1: 5 broken (store sizes 5,12,20,80); smallest: 1 record(s), 1 statement(s), repro `--repro L11:gw1:12:3201161360`; "ﬁnal" gives [r0] memory:complete/current; "FINAL" gives [] memory:complete/current
  - gw2: 12 broken (store sizes 5,8,12,20,40,80,150); smallest: 1 record(s), 1 statement(s), repro `--repro L11:gw2:40:1795724003`; "ﬁnal" gives [r9] memory:complete/current; "FINAL" gives [] memory:complete/current
  - tool: 6 broken (store sizes 8,40,80); smallest: 1 record(s), 1 statement(s), repro `--repro L11:tool:8:1642974316`; "größe" gives [r6] memory:complete/current; "GRÖSSE" gives [] memory:complete/current
  - oc: 7 broken (store sizes 5,12,20,40,80); smallest: 1 record(s), 1 statement(s), repro `--repro L11:oc:40:1602674763`; "ﬁnal" gives [r34] complete/lexical/omitted=0/delivered=1; "FINAL" gives [] complete//omitted=0/delivered=0
  - pi: 4 broken (store sizes 12,20,80); smallest: 1 record(s), 1 statement(s), repro `--repro L11:pi:80:4134811986`; "straße" gives [r51] complete/lexical/omitted=0/delivered=1; "STRASSE" gives [] complete//omitted=0/delivered=0
- L12-retire-one: a retirement takes its record out of the answer and moves no other. Follows from: Keys and revisions: "A retirement takes the record out of every answer and leaves its text in the store"
- L13-corrected-back: a record corrected to other words and back answers as at first, but for its revision and its age. Follows from: Keys and revisions: "A correction keeps the key and gives the record another revision"
  - gw1: 1 broken (store sizes 20); smallest: 1 record(s), 1 statement(s), repro `--repro L13:gw1:20:503252517`; r4 corrected to words outside the question is still answered: [r4] memory:complete/current
- L14-neighbour-workspace: the same statements written into a second workspace change no answer of the first, and answer there as here. Follows from: Bind: "Two Binds with different ids that no statement maps share nothing but the memory that a `reach` of either maps"
- L15-terms-union: a question of two words finds what either word finds alone, and a record of both words stands ahead of a record of one. Follows from: Find, Matching: "A record of `memory` matches a term exactly where its `summary` or its `rationale` ... holds the term"; Ranking: "a record that matches no term of the query never precedes one that matches"
- L16-find-then-read: each result of a Find reads `content` at its revision, and the text read holds a term of the question. Follows from: Find, Matching: "A record of `memory` matches a term exactly where its `summary` or its `rationale`, as Read answers them, holds the term"
- L17-asked-twice: the same Find asked twice gives the same answer. Follows from: Find, Ranking: "within one build equal records ranked, query and limit ... give equal results in equal order"
- L18-pivot-record: a word of a record's own text finds the record. Follows from: Find, Matching (as L15); for a word of another script: expected, the provider's lowering
  - gw1: 1 broken (store sizes 8); smallest: 1 record(s), 1 statement(s), repro `--repro L18:gw1:8:1151817225`; "😀" is a word of r5 and gives [] memory:complete/current
  - tool: 1 broken (store sizes 5); smallest: 1 record(s), 1 statement(s), repro `--repro L18:tool:5:2613487066`; "😀" is a word of r3 and gives [] memory:complete/current
- L19-expiry: a rejected approach whose `Expires at` has passed is in no answer, and the same record with a later time is. Follows from: Find, Expiry: "Find leaves out a memory of category `REJECTED_APPROACH` whose summary has expired."
- L20-own-record: a person's own record is in her answer and changes nothing in a colleague's, nor under version 1. Follows from: Version 2 "keeps a record that is one principal's own from every binding of another principal and from every version 1 binding"
- L21-own-or-shared: to its owner a record answers at the same place whether it is her own or shared. Follows from: expected (Read, provenance: "neither `author` nor `applies_to` decides who finds or reads the record"; no sentence gives the scope a part in the order)
- L22-split-over-two-workspaces: the same statements split over two workspaces that one Find names give the same records as in one. Follows from: Find, Matching: "Under version 2 each alias that a `reach` has mapped is a source of memory, and every rule this document gives for a record of `memory` holds for a record of each."
- L23-source-left-out: a source left out of a Find removes its records and moves no other, and the host's records answer from the request alone. Follows from: Records the host owns: "In a Find whose sources all take candidates, the results, their count and their positions come from the request alone"; Find's answer: "one report for each requested source"
- L24-versions-and-tool-mode-agree: version 1, version 2 and the tool mode answer the same keys and revisions in the same order. Follows from: "What this document says with no version, or of version 1, holds for version 2 too"; tool mode: "every rule on Bind's values and on what a Find or a Read answers holds in both"
- L25-roads-agree: the gateway, the tool mode and the two plugins' search agree on which records a question finds. Follows from: expected (the contract leaves the terms to each provider; README, tool mode: "Under either id their list, a search and a `get` of `eidnara_memory` answer for the newest version")
  - oc: 7 broken (store sizes 5,12,20,40,80); smallest: 1 record(s), 1 statement(s), repro `--repro L25:oc:80:2526710247`; "saddle hummock is": gw1 [] memory:complete/current; oc [r52] complete/lexical/omitted=0/delivered=1
- L26-people-model: each reader is answered the shared records and her own, by terms held and then newest first, and version 1 none of anybody's own. Follows from: Version 2 "keeps a record that is one principal's own from every binding of another principal and from every version 1 binding"; default branch's build: "a record that holds more distinct terms stands first; of records that hold equally many ... the newest first"
- L27-host-records-order: the order of the host's records in the request, and under version 1 the order of the sources, changes no answer; a result returns the key and the revision as sent. Follows from: Default branch's build: "Under version 1 the order of the request's `sources` and `candidates` plays no part."; Records the host owns: "a result returns both as they were sent"
- L28-text-letter-case: the same statements with their ASCII letters in another case answer the same. Follows from: Find, Matching: "holds the term, compared without regard to ASCII letter case"
- L29-text-separators: the same statements with other separators between their words (line feeds, tabs, quotes, backslashes, dashes) answer the same. Follows from: Find, Matching: "A record of `memory` matches a term exactly where its `summary` or its `rationale`, as Read answers them, holds the term"
- L30-unheld-words: words that no record holds, added behind a question's words, change no answer (1 to 200 of them, past the bound of 40 terms of the build's matcher). Follows from: expected (default branch's build: "a record that holds more distinct terms stands first"; a term that no record holds adds to no count)
  - oc: 6 broken (store sizes 5,8,12,20); smallest: 0 record(s), 0 statement(s), repro `--repro L30:oc:20:353321932`; "dynamo garden ledger" gives [] complete//omitted=0/delivered=0; with 203 words [] invalid//omitted=0/delivered=0
  - pi: 5 broken (store sizes 5,12,40); smallest: 0 record(s), 0 statement(s), repro `--repro L30:pi:40:1097645894`; "wyvern eider" gives [] complete//omitted=0/delivered=0; with 202 words [] invalid//omitted=0/delivered=0
- L31-caution-mark: a record marked stale or disputed stays in the answer; the mark changes that record's caution and no other record. Follows from: Release 1 build: "`mark_stale` keeps it served with the label `outdated`, and `mark_disputed` keeps it served with `disputed`"; README: "the tool reads the stored rows and can still return it, behind the rules that are not stale"
- L32-hiding-mark: a record that the user rejects, contradicts or quarantines leaves the answer, and no other record moves. Follows from: Release 1 build: "`explicit_reject` sets `rejected`, `contradict` sets `contradicted` and `quarantine` sets `quarantined`, and each hides the memory ... the mark sets no gap"
- L33-stated-counts: the counts that the plugins' answer states add up: `Found N results`, the blocks in the text, and the results `omitted to fit`. Follows from: expected (the answer's own words: `Found N results for`, `(K results omitted to fit the output budget ...)`)
- L34-every-id-leads-to-the-content: each id and revision that the store gave for a live record leads by Read to its content, at once or through one `changed`; each of a retired record reads `missing`. Follows from: Keys and revisions: "Read of the old pair answers `changed` with the same key and the new revision, and content is answered only for the current pair"; "A retirement ... Read of its key answers `missing`"; for the id of a later version as a key: expected
- L35-writer-in-find-and-read: under version 2 a result's `scope`, `author` and `applies_to` are those that a Read of it answers, and those the record was written with. Follows from: Find's answer, `provenance`: "the members `scope`, `author` and `applies_to` of Read's `provenance`, by the rules given there"; Read: "A provider answers each as stored"
- L36-restart: a restart of the daemon changes no answer: the same keys, revisions and cautions in the same order. Follows from: Keys and revisions: "a key and revision pair outlives a restart of the host, the gateway and the daemon within one store"; Find, Ranking: "within one build equal records ranked, query and limit ... give equal results in equal order"
