
## Run `tip-level`: index `level` (1161 references, 0 behind the remote's metadata; the remote holds 1161 records), page 100, no variable

| road | limit | Finds | as the model of this gateway | answers with a key twice | places to second copies | host's places | distinct records of the remote | in the target | kept out | equal to the target | references behind among the results | of them with the live copy sent | ahead of it | alone | median ms | 95th ms | bytes a Find |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| live | 5 | 1915 | 1915 | 0 | 0 | 3230 | 3230 | 3441 | 310 | 1668 | 0 | 0 | 0 | 0 | 5.74 | 11.93 | 98993 |
| index | 5 | 1915 | 1915 | 0 | 0 | 2125 | 2125 | 3441 | 2580 | 739 | 0 | 0 | 0 | 0 | 9.42 | 16.81 | 200 |
| naive | 5 | 1915 | 1915 | 176 | 177 | 3549 | 3372 | 3441 | 69 | 1739 | 0 | 0 | 0 | 0 | 9.67 | 18.11 | 99011 |
| overask | 5 | 1915 | 1915 | 0 | 0 | 3441 | 3441 | 3441 | 0 | 1915 | 0 | 0 | 0 | 0 | 10.08 | 17.82 | 99012 |
| ledger | 5 | 1915 | 1915 | 0 | 0 | 2125 | 2125 | 3441 | 2580 | 739 | 0 | 0 | 0 | 0 | 9.34 | 17.26 | 231 |
| live | 10 | 1915 | 1915 | 0 | 0 | 8168 | 8168 | 8486 | 427 | 1617 | 0 | 0 | 0 | 0 | 5.45 | 11.32 | 98994 |
| index | 10 | 1915 | 1915 | 0 | 0 | 4280 | 4280 | 8486 | 6872 | 399 | 0 | 0 | 0 | 0 | 9.67 | 17.37 | 201 |
| naive | 10 | 1915 | 1915 | 294 | 345 | 8736 | 8391 | 8486 | 95 | 1621 | 0 | 0 | 0 | 0 | 10.01 | 18.35 | 99012 |
| overask | 10 | 1915 | 1915 | 0 | 0 | 8486 | 8486 | 8486 | 0 | 1915 | 0 | 0 | 0 | 0 | 10.40 | 18.81 | 99012 |
| ledger | 10 | 1915 | 1915 | 0 | 0 | 4280 | 4280 | 8486 | 6872 | 399 | 0 | 0 | 0 | 0 | 9.68 | 17.41 | 232 |
| live | 16 | 1915 | 1915 | 0 | 0 | 14030 | 14030 | 14500 | 603 | 1562 | 0 | 0 | 0 | 0 | 5.64 | 11.81 | 98994 |
| index | 16 | 1915 | 1915 | 0 | 0 | 6423 | 6423 | 14500 | 11924 | 255 | 0 | 0 | 0 | 0 | 9.75 | 18.18 | 201 |
| naive | 16 | 1915 | 1915 | 450 | 632 | 14999 | 14367 | 14500 | 133 | 1465 | 0 | 0 | 0 | 0 | 10.20 | 18.65 | 99012 |
| overask | 16 | 1915 | 1915 | 0 | 0 | 14500 | 14500 | 14500 | 0 | 1915 | 0 | 0 | 0 | 0 | 10.75 | 19.43 | 99012 |
| ledger | 16 | 1915 | 1915 | 0 | 0 | 6423 | 6423 | 14500 | 11924 | 255 | 0 | 0 | 0 | 0 | 9.99 | 18.29 | 232 |
| live | 32 | 1915 | 1915 | 0 | 0 | 28757 | 28757 | 29549 | 1132 | 1454 | 0 | 0 | 0 | 0 | 6.03 | 12.34 | 98994 |
| index | 32 | 1915 | 1915 | 0 | 0 | 11914 | 11914 | 29549 | 24494 | 102 | 0 | 0 | 0 | 0 | 10.39 | 19.61 | 201 |
| naive | 32 | 1915 | 1915 | 746 | 1432 | 30800 | 29368 | 29549 | 181 | 1169 | 0 | 0 | 0 | 0 | 10.75 | 19.40 | 99012 |
| overask | 32 | 1915 | 1915 | 0 | 0 | 29368 | 29368 | 29549 | 181 | 1593 | 0 | 0 | 0 | 0 | 10.77 | 19.84 | 99012 |
| ledger | 32 | 1915 | 1915 | 0 | 0 | 11914 | 11914 | 29549 | 24494 | 102 | 0 | 0 | 0 | 0 | 10.51 | 19.39 | 232 |

The reports, by road (every limit together):

- live: 7660 Finds: `memory:complete::current host_records:complete::current`
- index: 7660 Finds: `memory:complete::current host_references:complete::stale`
- naive: 7660 Finds: `memory:complete::current host_records:complete::current host_references:complete::stale`
- overask: 7660 Finds: `memory:complete::current host_records:complete::current host_references:complete::stale`
- ledger: 7660 Finds: `memory:complete::current host_records:complete::current host_references:complete::stale`

The Find of all three sources by question family, every limit together:

| family | Finds | with a key twice | lacking a record of the target | equal to the target | with a reference behind whose live copy was sent | of them with that reference alone |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| w1 | 3704 | 757 | 0 | 2947 | 0 | 0 |
| w2 | 896 | 278 | 128 | 618 | 0 | 0 |
| w3 | 920 | 269 | 150 | 651 | 0 | 0 |
| w4 | 904 | 213 | 116 | 691 | 0 | 0 |
| st | 1236 | 149 | 1 | 1087 | 0 | 0 |
