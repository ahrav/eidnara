# Seat h495: the roads of a remote system to a spanning Find (corpus)

The tip's gateway: `v1-tip` (/data/tsw/tmp/h495.ofwrpW/tip-payload/payload/bin/eidnara-host, roads page, doc, tournament).
The binding is of version 1.
The remote holds 1148 records (1051127 bytes of text); 1950 questions, every 5th asked; limits 1, 2, 5, 10, 32. "The whole remote's answer" is the tournament's last answer in `v1-tip`: every record ranked by the gateway itself, each 1,024 in a Find of their own and the live records of those answers in a last one.

## 1. Each road by limit

| road | gateway | limit | questions | equal to the whole remote's | not equal | of those, every report `complete`, `current` | records shipped, mean | median | most | bytes to the gateway, mean | Finds, mean | time of the road ms, median | 95th | of which in its Finds, median |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| page | tip | 1 | 390 | 380 | 10 | 10 | 1024.0 | 1024 | 1024 | 1016573 | 1.00 | 4.25 | 5.18 | 4.24 |
| page | tip | 2 | 390 | 370 | 20 | 20 | 1024.0 | 1024 | 1024 | 1016573 | 1.00 | 4.24 | 5.34 | 4.23 |
| page | tip | 5 | 390 | 349 | 41 | 41 | 1024.0 | 1024 | 1024 | 1016573 | 1.00 | 4.30 | 5.42 | 4.29 |
| page | tip | 10 | 390 | 311 | 79 | 79 | 1024.0 | 1024 | 1024 | 1016574 | 1.00 | 4.44 | 5.39 | 4.43 |
| page | tip | 32 | 390 | 212 | 178 | 178 | 1024.0 | 1024 | 1024 | 1016574 | 1.00 | 4.73 | 5.93 | 4.72 |
| doc | tip | 1 | 390 | 390 | 0 | 0 | 1.0 | 1 | 1 | 1970 | 1.00 | 1.30 | 1.87 | 0.98 |
| doc | tip | 2 | 390 | 390 | 0 | 0 | 2.0 | 2 | 2 | 4178 | 1.00 | 1.30 | 1.87 | 1.01 |
| doc | tip | 5 | 390 | 390 | 0 | 0 | 4.9 | 5 | 5 | 10796 | 1.00 | 1.42 | 2.00 | 1.12 |
| doc | tip | 10 | 390 | 390 | 0 | 0 | 9.7 | 10 | 10 | 21988 | 1.00 | 1.55 | 2.12 | 1.21 |
| doc | tip | 32 | 390 | 390 | 0 | 0 | 28.5 | 32 | 32 | 63717 | 1.00 | 1.92 | 2.80 | 1.52 |
| tournament | tip | 1 | 390 | 390 | 0 | 0 | 1148.4 | 1148 | 1150 | 1142757 | 3.00 | 6.61 | 7.95 | 6.58 |
| tournament | tip | 2 | 390 | 390 | 0 | 0 | 1149.0 | 1148 | 1152 | 1143983 | 3.00 | 6.73 | 8.07 | 6.70 |
| tournament | tip | 5 | 390 | 390 | 0 | 0 | 1151.6 | 1152 | 1158 | 1149881 | 3.00 | 6.97 | 8.33 | 6.94 |
| tournament | tip | 10 | 390 | 390 | 0 | 0 | 1156.4 | 1157 | 1168 | 1161098 | 3.00 | 7.41 | 8.71 | 7.37 |
| tournament | tip | 32 | 390 | 390 | 0 | 0 | 1175.3 | 1176 | 1206 | 1202991 | 3.00 | 8.49 | 10.69 | 8.40 |

## 2. Answers that are not the whole remote's, by the family of the question

Families: `w1` one word that stands in a memory and in a title; `w2` to `w4` that many content words; `nat` the first six words as written, stop words among them.

| road | limit | w1: not equal of asked | w2: not equal of asked | w3: not equal of asked | w4: not equal of asked | nat: not equal of asked |
| --- | --- | --- | --- | --- | --- | --- |
| page | 1 | 0 of 184 | 1 of 44 | 2 of 45 | 2 of 44 | 5 of 73 |
| page | 2 | 2 of 184 | 3 of 44 | 4 of 45 | 4 of 44 | 7 of 73 |
| page | 5 | 7 of 184 | 4 of 44 | 7 of 45 | 7 of 44 | 16 of 73 |
| page | 10 | 26 of 184 | 9 of 44 | 11 of 45 | 11 of 44 | 22 of 73 |
| page | 32 | 79 of 184 | 20 of 44 | 22 of 45 | 21 of 44 | 36 of 73 |

A road and limit with no answer that is not the whole remote's has no row.

## 3. What the page's answer lacks

For each answer of the road `page` that is not the whole remote's: the live records of the whole remote's answer that it does not hold.

| limit | answers not equal | live records lacking, in all | mean an answer | most | answers that lack the whole remote's first live record |
| --- | --- | --- | --- | --- | --- |
| 1 | 10 | 10 | 1.00 | 1 | 10 |
| 2 | 20 | 24 | 1.20 | 2 | 12 |
| 5 | 41 | 63 | 1.54 | 4 | 13 |
| 10 | 79 | 151 | 1.91 | 8 | 14 |
| 32 | 178 | 601 | 3.38 | 17 | 14 |

## 4. The prototype's members: the terms of an answer and the count of each result

- Answers that name their terms: 0; answers whose results do not stand by their counts, the most first: 0.
- Live records among the results of the roads that ship text: 0; of those, the host's own count of the answer's terms in the record's text differs from the answer's `matched` in 0.
- Road `checked`: 0 questions by limit; the host's terms (the reference function's) were not the answer's in 0, and it asked once more: w1 0 of 0, w2 0 of 0, w3 0 of 0, w4 0 of 0, nat 0 of 0. The terms of the second answer differed from the first's in 0.

- Questions whose answers name terms: 0. The terms are those of the document's rule for this build (the reference function's without the 32 listed words) in 0, and those of the reference function alone in 0.

## 5. The prototype's build beside the tip's


