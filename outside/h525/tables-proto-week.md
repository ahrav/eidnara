
## Run `proto-week`: index `week` (698 references, 7 behind the remote's metadata; the remote holds 1161 records), page 100, the prototype's gateway with `EIDNARA_PROTOTYPE_SHADOW`

| road | limit | Finds | as the model of this gateway | answers with a key twice | places to second copies | host's places | distinct records of the remote | in the target | kept out | equal to the target | references behind among the results | of them with the live copy sent | ahead of it | alone | median ms | 95th ms | bytes a Find |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| live | 5 | 1915 | 1915 | 0 | 0 | 3230 | 3230 | 3391 | 248 | 1728 | 0 | 0 | 0 | 0 | 8.08 | 18.32 | 98993 |
| index | 5 | 1915 | 1915 | 0 | 0 | 1628 | 1628 | 3391 | 2764 | 735 | 17 | 7 | 0 | 7 | 11.73 | 24.55 | 200 |
| naive | 5 | 1915 | 1915 | 0 | 0 | 3391 | 3391 | 3391 | 0 | 1915 | 2 | 0 | 0 | 0 | 12.07 | 24.53 | 99011 |
| overask | 5 | 1915 | 1915 | 0 | 0 | 3391 | 3391 | 3391 | 0 | 1915 | 2 | 0 | 0 | 0 | 12.54 | 24.69 | 99012 |
| ledger | 5 | 1915 | 1915 | 0 | 0 | 3152 | 3152 | 3391 | 1637 | 1223 | 2 | 0 | 0 | 0 | 12.47 | 25.25 | 71574 |
| live | 10 | 1915 | 1915 | 0 | 0 | 8168 | 8168 | 8423 | 342 | 1690 | 0 | 0 | 0 | 0 | 7.64 | 17.89 | 98994 |
| index | 10 | 1915 | 1915 | 0 | 0 | 3172 | 3172 | 8423 | 7285 | 397 | 33 | 16 | 0 | 16 | 12.34 | 25.68 | 201 |
| naive | 10 | 1915 | 1915 | 0 | 0 | 8423 | 8423 | 8423 | 0 | 1915 | 8 | 0 | 0 | 0 | 12.43 | 24.96 | 99012 |
| overask | 10 | 1915 | 1915 | 0 | 0 | 8423 | 8423 | 8423 | 0 | 1915 | 8 | 0 | 0 | 0 | 13.03 | 25.73 | 99012 |
| ledger | 10 | 1915 | 1915 | 0 | 0 | 7392 | 7392 | 8423 | 4105 | 1021 | 8 | 0 | 0 | 0 | 12.89 | 25.55 | 71575 |
| live | 16 | 1915 | 1915 | 0 | 0 | 14030 | 14030 | 14419 | 488 | 1648 | 0 | 0 | 0 | 0 | 8.34 | 18.62 | 98994 |
| index | 16 | 1915 | 1915 | 0 | 0 | 4641 | 4641 | 14419 | 12657 | 252 | 55 | 27 | 0 | 27 | 12.71 | 25.91 | 201 |
| naive | 16 | 1915 | 1915 | 0 | 0 | 14419 | 14419 | 14419 | 0 | 1915 | 15 | 0 | 0 | 0 | 12.50 | 26.40 | 99012 |
| overask | 16 | 1915 | 1915 | 0 | 0 | 14419 | 14419 | 14419 | 0 | 1915 | 15 | 0 | 0 | 0 | 13.43 | 25.84 | 99012 |
| ledger | 16 | 1915 | 1915 | 0 | 0 | 12070 | 12070 | 14419 | 6815 | 947 | 15 | 0 | 0 | 0 | 13.16 | 25.89 | 71575 |
| live | 32 | 1915 | 1915 | 0 | 0 | 28757 | 28757 | 29361 | 890 | 1553 | 0 | 0 | 0 | 0 | 8.43 | 18.69 | 98994 |
| index | 32 | 1915 | 1915 | 0 | 0 | 8552 | 8552 | 29361 | 25991 | 102 | 124 | 68 | 0 | 68 | 13.36 | 26.87 | 201 |
| naive | 32 | 1915 | 1915 | 0 | 0 | 29361 | 29361 | 29361 | 0 | 1915 | 21 | 0 | 0 | 0 | 13.46 | 26.96 | 99012 |
| overask | 32 | 1915 | 1915 | 0 | 0 | 29361 | 29361 | 29361 | 0 | 1915 | 21 | 0 | 0 | 0 | 13.41 | 26.83 | 99012 |
| ledger | 32 | 1915 | 1915 | 0 | 0 | 23061 | 23061 | 29361 | 13170 | 864 | 21 | 0 | 0 | 0 | 13.66 | 27.19 | 71575 |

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
