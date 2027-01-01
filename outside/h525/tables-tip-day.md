
## Run `tip-day`: index `day` (1119 references, 50 behind the remote's metadata; the remote holds 1161 records), page 100, no variable

| road | limit | Finds | as the model of this gateway | answers with a key twice | places to second copies | host's places | distinct records of the remote | in the target | kept out | equal to the target | references behind among the results | of them with the live copy sent | ahead of it | alone | median ms | 95th ms | bytes a Find |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| live | 5 | 1915 | 1915 | 0 | 0 | 3230 | 3230 | 3441 | 310 | 1668 | 0 | 0 | 0 | 0 | 5.75 | 12.11 | 98993 |
| index | 5 | 1915 | 1915 | 0 | 0 | 2093 | 2093 | 3441 | 2596 | 739 | 92 | 92 | 0 | 92 | 9.56 | 17.87 | 200 |
| naive | 5 | 1915 | 1915 | 161 | 162 | 3543 | 3381 | 3441 | 64 | 1751 | 19 | 19 | 0 | 4 | 10.02 | 17.79 | 99011 |
| overask | 5 | 1915 | 1915 | 0 | 0 | 3441 | 3441 | 3441 | 0 | 1915 | 0 | 0 | 0 | 0 | 10.24 | 18.29 | 99012 |
| ledger | 5 | 1915 | 1915 | 31 | 31 | 2643 | 2612 | 3441 | 2400 | 794 | 39 | 39 | 0 | 8 | 9.63 | 17.14 | 23019 |
| live | 10 | 1915 | 1915 | 0 | 0 | 8168 | 8168 | 8486 | 427 | 1617 | 0 | 0 | 0 | 0 | 5.50 | 11.53 | 98994 |
| index | 10 | 1915 | 1915 | 0 | 0 | 4232 | 4232 | 8486 | 6905 | 399 | 176 | 176 | 0 | 176 | 9.88 | 18.14 | 201 |
| naive | 10 | 1915 | 1915 | 276 | 323 | 8735 | 8412 | 8486 | 86 | 1631 | 47 | 47 | 0 | 12 | 10.10 | 18.14 | 99012 |
| overask | 10 | 1915 | 1915 | 0 | 0 | 8486 | 8486 | 8486 | 0 | 1915 | 0 | 0 | 0 | 0 | 10.65 | 19.59 | 99012 |
| ledger | 10 | 1915 | 1915 | 75 | 79 | 5609 | 5530 | 8486 | 6333 | 448 | 101 | 101 | 0 | 22 | 10.09 | 18.11 | 23020 |
| live | 16 | 1915 | 1915 | 0 | 0 | 14030 | 14030 | 14500 | 603 | 1562 | 0 | 0 | 0 | 0 | 5.66 | 12.03 | 98994 |
| index | 16 | 1915 | 1915 | 0 | 0 | 6340 | 6340 | 14500 | 11983 | 255 | 280 | 280 | 0 | 280 | 10.07 | 18.26 | 201 |
| naive | 16 | 1915 | 1915 | 419 | 587 | 14985 | 14398 | 14500 | 127 | 1480 | 79 | 79 | 0 | 25 | 10.40 | 19.18 | 99012 |
| overask | 16 | 1915 | 1915 | 0 | 0 | 14500 | 14500 | 14500 | 0 | 1915 | 0 | 0 | 0 | 0 | 10.91 | 19.81 | 99012 |
| ledger | 16 | 1915 | 1915 | 133 | 146 | 8696 | 8550 | 14500 | 10837 | 303 | 182 | 182 | 0 | 36 | 10.42 | 18.53 | 23020 |
| live | 32 | 1915 | 1915 | 0 | 0 | 28757 | 28757 | 29549 | 1132 | 1454 | 0 | 0 | 0 | 0 | 6.14 | 12.68 | 98994 |
| index | 32 | 1915 | 1915 | 0 | 0 | 11748 | 11748 | 29549 | 24610 | 102 | 545 | 545 | 0 | 545 | 10.67 | 20.15 | 201 |
| naive | 32 | 1915 | 1915 | 705 | 1349 | 30780 | 29431 | 29549 | 170 | 1192 | 180 | 180 | 0 | 52 | 10.94 | 19.28 | 99012 |
| overask | 32 | 1915 | 1915 | 0 | 0 | 29379 | 29379 | 29549 | 170 | 1609 | 0 | 0 | 0 | 0 | 10.96 | 19.43 | 99012 |
| ledger | 32 | 1915 | 1915 | 237 | 285 | 16312 | 16027 | 29549 | 21900 | 134 | 344 | 344 | 0 | 59 | 10.81 | 19.56 | 23020 |

The reports, by road (every limit together):

- live: 7660 Finds: `memory:complete::current host_records:complete::current`
- index: 7660 Finds: `memory:complete::current host_references:complete::stale`
- naive: 7660 Finds: `memory:complete::current host_records:complete::current host_references:complete::stale`
- overask: 7660 Finds: `memory:complete::current host_records:complete::current host_references:complete::stale`
- ledger: 7660 Finds: `memory:complete::current host_records:complete::current host_references:complete::stale`

The Find of all three sources by question family, every limit together:

| family | Finds | with a key twice | lacking a record of the target | equal to the target | with a reference behind whose live copy was sent | of them with that reference alone |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| w1 | 3704 | 743 | 0 | 2961 | 47 | 0 |
| w2 | 896 | 256 | 125 | 640 | 18 | 0 |
| w3 | 920 | 241 | 138 | 679 | 28 | 0 |
| w4 | 904 | 179 | 101 | 725 | 31 | 0 |
| st | 1236 | 142 | 2 | 1049 | 144 | 79 |
