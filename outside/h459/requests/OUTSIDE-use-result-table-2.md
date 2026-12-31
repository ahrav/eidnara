OUTSIDE use: result table, part 2 of 2: every run of the example, state by surface

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h459 (use, ergonomics, O3.4), x86_64, 17:03 to 17:22 UTC on 31 December; the default branch at `d515c65a30`;
each case ran once. One row a run of `live_question`; the record of each is `~/research/outside/cases/<case>-….txt`
(the service's state, the command, both streams, the status, the time, the service's log). Legend. Results shown:
`m` memories, `r` records of the service. The reports, verbatim but for the form: `M: complete current` is
`{"freshness":"current","outcome":"complete","source":"memory"}`; `R: complete +time` is
`{"fetched_at_ms":<ms>,"outcome":"complete","source":"host_records"}`; `R: unavailable` is
`{"outcome":"unavailable","source":"host_records"}`, and so for `partial`, `denied` and a `gap`. The words: `fits`
where they say what the two sources gave; `less` where they leave out what the engineer needs to act; `other` where
they say what was not so. The next act: `not told` where neither stream says which of several acts is his; `-`
where there is none to take. The rows t01 to t05 repeat five states behind a gateway that keeps the lines it is
sent, and stand in no count.

| case | what was set | results shown | the reports | the example's own lines on standard error | status, time | the words | the next act | note |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| a01 | service address `localhost:47401` | no line |  | `usage: live_question …` | 2, 3 ms | less | not told | usage line, no word on the form |
| a02 | service address `http://127.0.0.1:47402` | no line |  | `usage: live_question …` | 2, 3 ms | less | not told | usage line |
| a03 | service address `127.0.0.1` | no line |  | `usage: live_question …` | 2, 3 ms | less | not told | usage line |
| a04 | query `""` | 0 m, 0 r | M: complete current; R: complete +time | none | 0, 16 ms | fits | - | no term: no result, both `complete` |
| a05 | query `?!` | 0 m, 0 r | M: complete current; R: complete +time | none | 0, 16 ms | fits | - | no term |
| a06 | person `""` | no line |  | `live_question: the Bind was refused; see the gateway's log` | 1, 11 ms | less | not told | the log holds no line of the Bind; the service was asked |
| a07 | workspace `ws live`, never written | 0 m, 2 r | M: complete current; R: complete +time | none | 0, 18 ms | less | not told | `complete`, `current` beside a memory that was never there |
| a08 | a gateway program that is not there | no line |  | `live_question: the gateway did not start` | 1, 7 ms | fits | told |  |
| a09 | gateway argument `gatway` | no line |  | `live_question: the Bind got no usable answer` | 1, 10 ms | fits | told | the gateway's 46 lines of usage stand above the phrase |
| a10 | no gateway argument, which the usage line marks as optional | no line |  | `live_question: the Bind got no usable answer` | 1, 10 ms | fits | told | the gateway's `missing command` and 46 lines |
| a11 | a data root with no daemon | no line |  | `live_question: the Bind was refused; see the gateway's log` | 1, 12 ms | fits | told | the log names `discovery_failed` |
| a12 | workspace `""` | no line |  | `live_question: the Bind was refused; see the gateway's log` | 1, 12 ms | less | not told | the log holds no line of the Bind; the service gave her records |
| a13 | a person of 257 bytes | no line |  | `live_question: the Bind was refused; see the gateway's log` | 1, 11 ms | less | not told | the log holds no line of the Bind |
| a14 | a query of 4,097 bytes | no line |  | `live_question: the Find was not served; see the gateway's log` | 1, 17 ms | less | not told | the log holds no line of the Find; the service gave her records |
| a15 | a person with a line feed in the name | 3 m, 0 r | M: complete current; R: denied | none | 0, 18 ms | fits | told | bound; the service denies an unknown person |
| a16 | workspace given as a directory's path | 0 m, 2 r | M: complete current; R: complete +time | none | 0, 17 ms | less | not told | no project is mapped; `complete`, `current` beside nothing |
| b01 | ada, who has a memory of her own and reads every record | 4 m, 2 r | M: complete current; R: complete +time | none | 0, 20 ms | fits | - | her own memory first |
| b02 | ben, who reads one record | 3 m, 1 r | M: complete current; R: complete +time | none | 0, 20 ms | fits | - | none of ada's own memory, one record |
| c01 | service up, gives all; three memories and two records hold a word | 3 m, 2 r | M: complete current; R: complete +time | none | 0, 20 ms | fits | - | the hand-worked order: more terms first, a memory ahead of a record |
| c02 | nothing listens at the address | 3 m, 0 r | M: complete current; R: unavailable | none | 0, 17 ms | less | not told | one of the thirteen of 611 equal bytes |
| c03 | service takes `access` and never answers | 3 m, 0 r | M: complete current; R: unavailable | none | 0, 5085 ms | less | not told | 5 s wait; asked nothing more |
| c04 | service closes behind `access` with no line | 3 m, 0 r | M: complete current; R: unavailable | none | 0, 19 ms | less | not told |  |
| c05 | `records` answered with the right JSON and no line feed | 3 m, 0 r | M: complete current; R: unavailable | none | 0, 19 ms | less | not told | a mistake of the service's author |
| c06 | `records` answered without `all` | 3 m, 0 r | M: complete current; R: unavailable | none | 0, 19 ms | less | not told | a mistake of the service's author |
| c07 | `records` gives `"revision":"5"` | 3 m, 0 r | M: complete current; R: unavailable | none | 0, 19 ms | less | not told | a mistake of the service's author |
| c08 | `access` answered `{"given":true}` | 3 m, 0 r | M: complete current; R: unavailable | none | 0, 19 ms | less | not told | a mistake of the service's author |
| c09 | a person the service does not know | 3 m, 0 r | M: complete current; R: denied | none | 0, 18 ms | fits | told | the Find names `memory` alone (t02) |
| c10 | `access` given, `records` denied | 3 m, 0 r | M: complete current; R: denied | none | 0, 18 ms | fits | told |  |
| c11 | access ends at the second reading | 3 m, 0 r | M: complete current; R: denied | none | 0, 21 ms | fits | told | a second Find without the records (t04) |
| c12 | service says `all: false` | 3 m, 2 r | M: complete current; R: partial +time | none | 0, 20 ms | fits | told | ask the service for the rest |
| c13 | service says `all: true`, one key twice | 3 m, 2 r | M: complete current; R: partial +time | none | 0, 21 ms | less | not told | 1 of 3 records dropped by the host; same bytes as c12 but for the time |
| c14 | `all: true`; a key of 513 bytes, a revision of 2^53, a text over 4,096 bytes | 3 m, 2 r | M: complete current; R: partial +time | none | 0, 21 ms | less | not told | 3 of 5 dropped by the host; same bytes as c12 but for the time |
| c15 | 1,025 records | 3 m, 0 r | M: complete current; R: unavailable | `live_question: the service's answer is over 1024 records or 8 MiB` | 0, 22 ms | fits | told | the one cause with a line of its own |
| c15b | 1,024 records of two terms, the bound itself | 1 m, 31 r | M: complete current; R: complete +time | none | 0, 36 ms | fits | - | 1 memory and 31 records shown; 993 records and 2 memories that match are behind the cut, as the comment says |
| c15c | an answer of 9,437,387 bytes | 3 m, 0 r | M: complete current; R: unavailable | `live_question: the service's answer is over 1024 records or 8 MiB` | 0, 74 ms | fits | told |  |
| c16 | a record changes between the ranking and the second reading | 3 m, 2 r | M: complete current; R: complete +time | none | 0, 21 ms | fits | - | `told: changed`, the new revision and text |
| c17 | a record is deleted between the two | 3 m, 1 r | M: complete current; R: complete +time | none | 0, 20 ms | fits | - | left out, nothing in its place |
| c18 | a record changes to a text with no word of the query | 3 m, 2 r | M: complete current; R: complete +time | none | 0, 21 ms | fits | - | shown at the place its old text earned, `told: changed` |
| c19 | each request takes 1 s | 3 m, 2 r | M: complete current; R: complete +time | none | 0, 4024 ms | fits | - | 4 requests, 4 s |
| c20 | service closes at the second reading | 3 m, 0 r | M: complete current; R: unavailable | none | 0, 21 ms | less | not told | a second Find without the records (t05) |
| c21 | second reading gives another key's record | 3 m, 0 r | M: complete current; R: unavailable | none | 0, 21 ms | less | not told |  |
| c22 | each of 33 requests takes 4.5 s, under the wait of 5 s | 1 m, 31 r | M: complete current; R: complete +time | none | 0, 148565 ms | fits | - | one question, 148.6 s, nothing on either stream for 139 s |
| c23 | service holds no record for her, `all: true` | 3 m, 0 r | M: complete current; R: complete +time | none | 0, 20 ms | fits | - |  |
| c24 | `records` answered `503 service temporarily unavailable` | 3 m, 0 r | M: complete current; R: unavailable | none | 0, 19 ms | less | not told |  |
| c25 | `access` answered with CR LF at its end | 3 m, 2 r | M: complete current; R: complete +time | none | 0, 20 ms | fits | - | taken |
| c26 | `records` answered as JSON over six lines | 3 m, 0 r | M: complete current; R: unavailable | none | 0, 19 ms | less | not told | a mistake of the service's author |
| c28 | `records` answered with a member beside `given` | 3 m, 0 r | M: complete current; R: unavailable | none | 0, 19 ms | less | not told | a mistake of the service's author |
| c29 | a member more in a record and beside `records` | 3 m, 1 r | M: complete current; R: complete +time | none | 0, 19 ms | fits | - | taken |
| c30 | one of two records lacks `text` | 3 m, 0 r | M: complete current; R: unavailable | none | 0, 19 ms | less | not told | the whole answer is lost, where c14's faulty records are dropped alone |
| c31 | forty records of two terms | 1 m, 31 r | M: complete current; R: complete +time | none | 0, 25 ms | fits | - | 1 memory and 31 records shown; 9 records and 2 memories behind the cut |
| c32 | a line feed in a key; a line feed, ESC, quotes and U+2028 in a text | 4 m, 2 r | M: complete current; R: complete +time | none | 0, 22 ms | fits | - | one line, ESC escaped |
| c33 | an HTTP server at the address | 4 m, 0 r | M: complete current; R: unavailable | none | 0, 15 ms | less | not told | a fourteenth state of the same word and no line (another workspace, so other bytes) |
| m01 | daemon stopped before the run; service up | no line |  | `live_question: the Bind was refused; see the gateway's log` | 1, 12 ms | less | told | no line though the service gave her records; the log names `discovery_failed` |
| m02 | daemon stopped between the Bind and the Find; service up | 0 m, 0 r | M: unavailable; R: unavailable | none | 0, 253 ms | other | not told | `unavailable` beside a service that answered; status 0 |
| m03 | daemon stopped between the Find and a Read; service up | no line |  | `live_question: the Read was not served; see the gateway's log` | 1, 257 ms | less | told | a served Find, a read memory and a read record discarded |
| m04 | a memory is corrected between the Find and its Read | 3 m, 2 r | M: complete current; R: complete +time | none | 0, 37 ms | fits | - | `told: changed`, revision 2, the new text |
| m05 | the daemon's user file turns memory off | 0 m, 2 r | M: complete current; R: complete +time | none | 0, 18 ms | other | not told | `complete`, `current` beside none of three memories that hold the words |
| m06 | a memory is retired between the Find and its Read | 2 m, 2 r | M: complete current; R: complete +time | none | 0, 35 ms | fits | - | left out |
| m07 | asked right behind a restart of the daemon | 3 m, 2 r | M: complete current; R: complete +time | none | 0, 22 ms | fits | - | the store was ready |
| m08 | gateway argument `--scan-bound 1` | 1 m, 2 r | M: partial scan_bound current; R: complete +time | none | 0, 22 ms | fits | told | the memory's gap is named |
| m09 | a memory is written 24 ms behind the Find; second readings take 3 s each | 3 m, 2 r | M: complete current; R: complete +time | none | 0, 6036 ms | less | - | `current` on a line printed 6 s later that lacks it |
| m09b | the same question again at once | 4 m, 2 r | M: complete current; R: complete +time | none | 0, 21 ms | fits | - | the new memory stands first |
| t01 | c01 behind a gateway that keeps the lines it is sent | 3 m, 2 r | M: complete current; R: complete +time | none | 0, 23 ms | fits | - | Find: both sources, 3 candidates |
| t02 | c09 behind that gateway | 3 m, 0 r | M: complete current; R: denied | none | 0, 20 ms | fits | told | Find: `memory` alone, no `candidates` member |
| t03 | c02 behind that gateway | 3 m, 0 r | M: complete current; R: unavailable | none | 0, 16 ms | less | not told | Find: both sources, no `candidates` member |
| t04 | c11 behind that gateway | 3 m, 0 r | M: complete current; R: denied | none | 0, 22 ms | fits | told | two Finds, the second of `memory` alone |
| t05 | c20 behind that gateway | 3 m, 0 r | M: complete current; R: unavailable | none | 0, 22 ms | less | not told | two Finds, the second with no `candidates` member |


The walk's three runs of the example (records under `walk/`), counted with the states above:

| case | what was set | results shown | the reports | the example's own lines on standard error | status | the words | the next act | note |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| w4 | the pinned build's gateway and daemon, as the README's walk has them | no line |  | `live_question: the Bind was refused; see the gateway's log` | 1 | fits | told | the log's line says `unsupported_version`; the service had given her records |
| w5 | the tip's gateway beside the pinned daemon | no line |  | `live_question: the Bind was refused; see the gateway's log` | 1 | fits | told | the log says `daemon_unreachable`, `another_build` and what to do |
| w9 | the tip's gateway and daemon, one memory, three records | 1 m, 2 r | M: complete current; R: complete +time | none | 0 | fits | - | the first printed line, 17:03:04 UTC |

Counts over the 65 states (t01 to t05 left out): next act -: 22; next act not told: 27; next act told: 16; words fits: 35; words less: 28; words other: 2.
