
## Run `proto-day`: index `day` (1119 references, 50 behind the remote's metadata; the remote holds 1161 records), page 100, the prototype's gateway with `EIDNARA_PROTOTYPE_SHADOW`

| road | limit | Finds | as the model of this gateway | answers with a key twice | places to second copies | host's places | distinct records of the remote | in the target | kept out | equal to the target | references behind among the results | of them with the live copy sent | ahead of it | alone | median ms | 95th ms | bytes a Find |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| live | 5 | 1915 | 1915 | 0 | 0 | 3230 | 3230 | 3441 | 310 | 1668 | 0 | 0 | 0 | 0 | 7.83 | 17.29 | 98993 |
| index | 5 | 1915 | 1915 | 0 | 0 | 2093 | 2093 | 3441 | 2596 | 739 | 92 | 92 | 0 | 92 | 13.23 | 25.47 | 200 |
| naive | 5 | 1915 | 1915 | 0 | 0 | 3441 | 3441 | 3441 | 0 | 1915 | 0 | 0 | 0 | 0 | 13.07 | 25.80 | 99011 |
| overask | 5 | 1915 | 1915 | 0 | 0 | 3441 | 3441 | 3441 | 0 | 1915 | 0 | 0 | 0 | 0 | 13.41 | 26.62 | 99012 |
| ledger | 5 | 1915 | 1915 | 0 | 0 | 2605 | 2605 | 3441 | 2400 | 804 | 0 | 0 | 0 | 0 | 13.11 | 25.84 | 23019 |
| live | 10 | 1915 | 1915 | 0 | 0 | 8168 | 8168 | 8486 | 427 | 1617 | 0 | 0 | 0 | 0 | 7.86 | 17.13 | 98994 |
| index | 10 | 1915 | 1915 | 0 | 0 | 4232 | 4232 | 8486 | 6905 | 399 | 176 | 176 | 0 | 176 | 13.63 | 25.71 | 201 |
| naive | 10 | 1915 | 1915 | 0 | 0 | 8486 | 8486 | 8486 | 0 | 1915 | 0 | 0 | 0 | 0 | 13.83 | 26.34 | 99012 |
| overask | 10 | 1915 | 1915 | 0 | 0 | 8486 | 8486 | 8486 | 0 | 1915 | 0 | 0 | 0 | 0 | 14.11 | 27.97 | 99012 |
| ledger | 10 | 1915 | 1915 | 0 | 0 | 5521 | 5521 | 8486 | 6333 | 458 | 0 | 0 | 0 | 0 | 13.81 | 26.20 | 23020 |
| live | 16 | 1915 | 1915 | 0 | 0 | 14030 | 14030 | 14500 | 603 | 1562 | 0 | 0 | 0 | 0 | 8.08 | 18.42 | 98994 |
| index | 16 | 1915 | 1915 | 0 | 0 | 6340 | 6340 | 14500 | 11983 | 255 | 280 | 280 | 0 | 280 | 13.85 | 27.14 | 201 |
| naive | 16 | 1915 | 1915 | 0 | 0 | 14500 | 14500 | 14500 | 0 | 1915 | 0 | 0 | 0 | 0 | 13.79 | 26.82 | 99012 |
| overask | 16 | 1915 | 1915 | 0 | 0 | 14500 | 14500 | 14500 | 0 | 1915 | 0 | 0 | 0 | 0 | 14.13 | 27.54 | 99012 |
| ledger | 16 | 1915 | 1915 | 0 | 0 | 8533 | 8533 | 14500 | 10837 | 313 | 0 | 0 | 0 | 0 | 14.04 | 26.84 | 23020 |
| live | 32 | 1915 | 1915 | 0 | 0 | 28757 | 28757 | 29549 | 1132 | 1454 | 0 | 0 | 0 | 0 | 8.68 | 18.71 | 98994 |
| index | 32 | 1915 | 1915 | 0 | 0 | 11748 | 11748 | 29549 | 24610 | 102 | 545 | 545 | 0 | 545 | 15.00 | 29.18 | 201 |
| naive | 32 | 1915 | 1915 | 0 | 0 | 29549 | 29549 | 29549 | 0 | 1915 | 0 | 0 | 0 | 0 | 14.45 | 27.71 | 99012 |
| overask | 32 | 1915 | 1915 | 0 | 0 | 29549 | 29549 | 29549 | 0 | 1915 | 0 | 0 | 0 | 0 | 14.53 | 28.21 | 99012 |
| ledger | 32 | 1915 | 1915 | 0 | 0 | 16008 | 16008 | 29549 | 21900 | 143 | 0 | 0 | 0 | 0 | 14.80 | 28.64 | 23020 |

The reports, by road (every limit together):

- live: 7660 Finds: `memory:complete::current host_records:complete::current`
- index: 7660 Finds: `memory:complete::current host_references:complete::stale`
- naive: 7660 Finds: `memory:complete::current host_records:complete::current host_references:complete::stale`
- overask: 7660 Finds: `memory:complete::current host_records:complete::current host_references:complete::stale`
- ledger: 7660 Finds: `memory:complete::current host_records:complete::current host_references:complete::stale`

The Find of all three sources by question family, every limit together:

| family | Finds | with a key twice | lacking a record of the target | equal to the target | with a reference behind whose live copy was sent | of them with that reference alone |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| w1 | 3704 | 0 | 0 | 3704 | 0 | 0 |
| w2 | 896 | 0 | 0 | 896 | 0 | 0 |
| w3 | 920 | 0 | 0 | 920 | 0 | 0 |
| w4 | 904 | 0 | 0 | 904 | 0 | 0 |
| st | 1236 | 0 | 0 | 1236 | 0 | 0 |
