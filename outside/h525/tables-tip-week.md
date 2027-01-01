
## Run `tip-week`: index `week` (698 references, 7 behind the remote's metadata; the remote holds 1161 records), page 100, no variable

| road | limit | Finds | as the model of this gateway | answers with a key twice | places to second copies | host's places | distinct records of the remote | in the target | kept out | equal to the target | references behind among the results | of them with the live copy sent | ahead of it | alone | median ms | 95th ms | bytes a Find |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| live | 5 | 1915 | 1915 | 0 | 0 | 3230 | 3230 | 3391 | 248 | 1728 | 0 | 0 | 0 | 0 | 6.10 | 12.15 | 98993 |
| index | 5 | 1915 | 1915 | 0 | 0 | 1628 | 1628 | 3391 | 2764 | 735 | 17 | 7 | 0 | 7 | 8.22 | 16.47 | 200 |
| naive | 5 | 1915 | 1915 | 85 | 86 | 3428 | 3342 | 3391 | 49 | 1830 | 2 | 0 | 0 | 0 | 8.64 | 16.89 | 99011 |
| overask | 5 | 1915 | 1915 | 0 | 0 | 3391 | 3391 | 3391 | 0 | 1915 | 2 | 0 | 0 | 0 | 8.95 | 17.35 | 99012 |
| ledger | 5 | 1915 | 1915 | 1 | 1 | 3153 | 3152 | 3391 | 1637 | 1223 | 3 | 1 | 0 | 0 | 8.74 | 16.33 | 71574 |
| live | 10 | 1915 | 1915 | 0 | 0 | 8168 | 8168 | 8423 | 342 | 1690 | 0 | 0 | 0 | 0 | 5.05 | 11.74 | 98994 |
| index | 10 | 1915 | 1915 | 0 | 0 | 3172 | 3172 | 8423 | 7285 | 397 | 33 | 16 | 0 | 16 | 8.48 | 16.29 | 201 |
| naive | 10 | 1915 | 1915 | 156 | 183 | 8554 | 8371 | 8423 | 52 | 1759 | 9 | 1 | 0 | 0 | 8.91 | 17.21 | 99012 |
| overask | 10 | 1915 | 1915 | 0 | 0 | 8423 | 8423 | 8423 | 0 | 1915 | 8 | 0 | 0 | 0 | 9.42 | 17.42 | 99012 |
| ledger | 10 | 1915 | 1915 | 2 | 2 | 7394 | 7392 | 8423 | 4105 | 1021 | 10 | 2 | 0 | 0 | 8.90 | 17.11 | 71575 |
| live | 16 | 1915 | 1915 | 0 | 0 | 14030 | 14030 | 14419 | 488 | 1648 | 0 | 0 | 0 | 0 | 5.44 | 11.96 | 98994 |
| index | 16 | 1915 | 1915 | 0 | 0 | 4641 | 4641 | 14419 | 12657 | 252 | 55 | 27 | 0 | 27 | 8.70 | 16.98 | 201 |
| naive | 16 | 1915 | 1915 | 236 | 331 | 14666 | 14335 | 14419 | 84 | 1679 | 16 | 1 | 0 | 0 | 9.69 | 17.70 | 99012 |
| overask | 16 | 1915 | 1915 | 0 | 0 | 14419 | 14419 | 14419 | 0 | 1915 | 15 | 0 | 0 | 0 | 9.76 | 18.27 | 99012 |
| ledger | 16 | 1915 | 1915 | 7 | 7 | 12076 | 12069 | 14419 | 6815 | 947 | 22 | 7 | 0 | 0 | 9.28 | 17.42 | 71575 |
| live | 32 | 1915 | 1915 | 0 | 0 | 28757 | 28757 | 29361 | 890 | 1553 | 0 | 0 | 0 | 0 | 5.92 | 12.71 | 98994 |
| index | 32 | 1915 | 1915 | 0 | 0 | 8552 | 8552 | 29361 | 25991 | 102 | 124 | 68 | 0 | 68 | 9.30 | 17.75 | 201 |
| naive | 32 | 1915 | 1915 | 411 | 735 | 29993 | 29258 | 29361 | 103 | 1504 | 28 | 7 | 0 | 0 | 9.77 | 18.32 | 99012 |
| overask | 32 | 1915 | 1915 | 0 | 0 | 29258 | 29258 | 29361 | 103 | 1832 | 21 | 0 | 0 | 0 | 9.72 | 18.13 | 99012 |
| ledger | 32 | 1915 | 1915 | 14 | 14 | 23075 | 23061 | 29361 | 13170 | 864 | 35 | 14 | 0 | 0 | 9.81 | 18.26 | 71575 |

The reports, by road (every limit together):

- live: 7660 Finds: `memory:complete::current host_records:complete::current`
- index: 7660 Finds: `memory:complete::current host_references:complete::stale`
- naive: 7660 Finds: `memory:complete::current host_records:complete::current host_references:complete::stale`
- overask: 7660 Finds: `memory:complete::current host_records:complete::current host_references:complete::stale`
- ledger: 7660 Finds: `memory:complete::current host_records:complete::current host_references:complete::stale`

The Find of all three sources by question family, every limit together:

| family | Finds | with a key twice | lacking a record of the target | equal to the target | with a reference behind whose live copy was sent | of them with that reference alone |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| w1 | 3704 | 561 | 0 | 3143 | 9 | 0 |
| w2 | 896 | 155 | 105 | 741 | 0 | 0 |
| w3 | 920 | 107 | 81 | 813 | 0 | 0 |
| w4 | 904 | 65 | 47 | 839 | 0 | 0 |
| st | 1236 | 0 | 0 | 1236 | 0 | 0 |
