
## Run `proto-level`: index `level` (1161 references, 0 behind the remote's metadata; the remote holds 1161 records), page 100, the prototype's gateway with `EIDNARA_PROTOTYPE_SHADOW`

| road | limit | Finds | as the model of this gateway | answers with a key twice | places to second copies | host's places | distinct records of the remote | in the target | kept out | equal to the target | references behind among the results | of them with the live copy sent | ahead of it | alone | median ms | 95th ms | bytes a Find |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| live | 5 | 1915 | 1915 | 0 | 0 | 3230 | 3230 | 3441 | 310 | 1668 | 0 | 0 | 0 | 0 | 7.94 | 18.03 | 98993 |
| index | 5 | 1915 | 1915 | 0 | 0 | 2125 | 2125 | 3441 | 2580 | 739 | 0 | 0 | 0 | 0 | 12.88 | 25.67 | 200 |
| naive | 5 | 1915 | 1915 | 0 | 0 | 3441 | 3441 | 3441 | 0 | 1915 | 0 | 0 | 0 | 0 | 13.32 | 26.48 | 99011 |
| overask | 5 | 1915 | 1915 | 0 | 0 | 3441 | 3441 | 3441 | 0 | 1915 | 0 | 0 | 0 | 0 | 13.77 | 26.91 | 99012 |
| ledger | 5 | 1915 | 1915 | 0 | 0 | 2125 | 2125 | 3441 | 2580 | 739 | 0 | 0 | 0 | 0 | 12.96 | 25.72 | 231 |
| live | 10 | 1915 | 1915 | 0 | 0 | 8168 | 8168 | 8486 | 427 | 1617 | 0 | 0 | 0 | 0 | 7.81 | 17.71 | 98994 |
| index | 10 | 1915 | 1915 | 0 | 0 | 4280 | 4280 | 8486 | 6872 | 399 | 0 | 0 | 0 | 0 | 13.32 | 25.93 | 201 |
| naive | 10 | 1915 | 1915 | 0 | 0 | 8486 | 8486 | 8486 | 0 | 1915 | 0 | 0 | 0 | 0 | 13.63 | 26.96 | 99012 |
| overask | 10 | 1915 | 1915 | 0 | 0 | 8486 | 8486 | 8486 | 0 | 1915 | 0 | 0 | 0 | 0 | 14.06 | 27.62 | 99012 |
| ledger | 10 | 1915 | 1915 | 0 | 0 | 4280 | 4280 | 8486 | 6872 | 399 | 0 | 0 | 0 | 0 | 13.74 | 26.89 | 232 |
| live | 16 | 1915 | 1915 | 0 | 0 | 14030 | 14030 | 14500 | 603 | 1562 | 0 | 0 | 0 | 0 | 8.19 | 17.95 | 98994 |
| index | 16 | 1915 | 1915 | 0 | 0 | 6423 | 6423 | 14500 | 11924 | 255 | 0 | 0 | 0 | 0 | 13.95 | 26.71 | 201 |
| naive | 16 | 1915 | 1915 | 0 | 0 | 14500 | 14500 | 14500 | 0 | 1915 | 0 | 0 | 0 | 0 | 13.86 | 26.64 | 99012 |
| overask | 16 | 1915 | 1915 | 0 | 0 | 14500 | 14500 | 14500 | 0 | 1915 | 0 | 0 | 0 | 0 | 14.26 | 27.93 | 99012 |
| ledger | 16 | 1915 | 1915 | 0 | 0 | 6423 | 6423 | 14500 | 11924 | 255 | 0 | 0 | 0 | 0 | 14.08 | 26.57 | 232 |
| live | 32 | 1915 | 1915 | 0 | 0 | 28757 | 28757 | 29549 | 1132 | 1454 | 0 | 0 | 0 | 0 | 8.46 | 18.50 | 98994 |
| index | 32 | 1915 | 1915 | 0 | 0 | 11914 | 11914 | 29549 | 24494 | 102 | 0 | 0 | 0 | 0 | 14.47 | 28.64 | 201 |
| naive | 32 | 1915 | 1915 | 0 | 0 | 29549 | 29549 | 29549 | 0 | 1915 | 0 | 0 | 0 | 0 | 14.39 | 28.29 | 99012 |
| overask | 32 | 1915 | 1915 | 0 | 0 | 29549 | 29549 | 29549 | 0 | 1915 | 0 | 0 | 0 | 0 | 14.51 | 27.28 | 99012 |
| ledger | 32 | 1915 | 1915 | 0 | 0 | 11914 | 11914 | 29549 | 24494 | 102 | 0 | 0 | 0 | 0 | 14.96 | 28.16 | 232 |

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
