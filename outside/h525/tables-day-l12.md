
## Run `tip-day-l12`: index `day` (1119 references, 50 behind the remote's metadata; the remote holds 1161 records), page 100, no variable

| road | limit | Finds | as the model of this gateway | answers with a key twice | places to second copies | host's places | distinct records of the remote | in the target | kept out | equal to the target | references behind among the results | of them with the live copy sent | ahead of it | alone | median ms | 95th ms | bytes a Find |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| live | 1 | 1915 | 1915 | 0 | 0 | 224 | 224 | 320 | 139 | 1776 | 0 | 0 | 0 | 0 | 9.16 | 21.21 | 98992 |
| index | 1 | 1915 | 1915 | 0 | 0 | 282 | 282 | 320 | 115 | 1734 | 7 | 7 | 0 | 7 | 14.62 | 30.67 | 199 |
| naive | 1 | 1915 | 1915 | 0 | 0 | 320 | 320 | 320 | 0 | 1915 | 0 | 0 | 0 | 0 | 15.62 | 31.58 | 99010 |
| live | 2 | 1915 | 1915 | 0 | 0 | 776 | 776 | 903 | 185 | 1744 | 0 | 0 | 0 | 0 | 8.62 | 20.76 | 98992 |
| index | 2 | 1915 | 1915 | 0 | 0 | 702 | 702 | 903 | 544 | 1318 | 29 | 29 | 0 | 29 | 15.03 | 31.30 | 199 |
| naive | 2 | 1915 | 1915 | 49 | 49 | 922 | 873 | 903 | 30 | 1866 | 1 | 1 | 0 | 0 | 15.84 | 31.67 | 99010 |

The reports, by road (every limit together):

- live: 3830 Finds: `memory:complete::current host_records:complete::current`
- index: 3830 Finds: `memory:complete::current host_references:complete::stale`
- naive: 3830 Finds: `memory:complete::current host_records:complete::current host_references:complete::stale`

The Find of all three sources by question family, every limit together:

| family | Finds | with a key twice | lacking a record of the target | equal to the target | with a reference behind whose live copy was sent | of them with that reference alone |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| w1 | 1852 | 0 | 0 | 1852 | 0 | 0 |
| w2 | 448 | 11 | 3 | 437 | 0 | 0 |
| w3 | 460 | 19 | 14 | 441 | 0 | 0 |
| w4 | 452 | 19 | 13 | 433 | 1 | 0 |
| st | 618 | 0 | 0 | 618 | 0 | 0 |

## Run `proto-day-l12`: index `day` (1119 references, 50 behind the remote's metadata; the remote holds 1161 records), page 100, the prototype's gateway with `EIDNARA_PROTOTYPE_SHADOW`

| road | limit | Finds | as the model of this gateway | answers with a key twice | places to second copies | host's places | distinct records of the remote | in the target | kept out | equal to the target | references behind among the results | of them with the live copy sent | ahead of it | alone | median ms | 95th ms | bytes a Find |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| live | 1 | 1915 | 1915 | 0 | 0 | 224 | 224 | 320 | 139 | 1776 | 0 | 0 | 0 | 0 | 9.12 | 20.78 | 98992 |
| index | 1 | 1915 | 1915 | 0 | 0 | 282 | 282 | 320 | 115 | 1734 | 7 | 7 | 0 | 7 | 14.50 | 30.30 | 199 |
| naive | 1 | 1915 | 1915 | 0 | 0 | 320 | 320 | 320 | 0 | 1915 | 0 | 0 | 0 | 0 | 15.71 | 30.31 | 99010 |
| live | 2 | 1915 | 1915 | 0 | 0 | 776 | 776 | 903 | 185 | 1744 | 0 | 0 | 0 | 0 | 8.74 | 21.34 | 98992 |
| index | 2 | 1915 | 1915 | 0 | 0 | 702 | 702 | 903 | 544 | 1318 | 29 | 29 | 0 | 29 | 15.00 | 30.37 | 199 |
| naive | 2 | 1915 | 1915 | 0 | 0 | 903 | 903 | 903 | 0 | 1915 | 0 | 0 | 0 | 0 | 15.67 | 31.09 | 99010 |

The reports, by road (every limit together):

- live: 3830 Finds: `memory:complete::current host_records:complete::current`
- index: 3830 Finds: `memory:complete::current host_references:complete::stale`
- naive: 3830 Finds: `memory:complete::current host_records:complete::current host_references:complete::stale`

The Find of all three sources by question family, every limit together:

| family | Finds | with a key twice | lacking a record of the target | equal to the target | with a reference behind whose live copy was sent | of them with that reference alone |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| w1 | 1852 | 0 | 0 | 1852 | 0 | 0 |
| w2 | 448 | 0 | 0 | 448 | 0 | 0 |
| w3 | 460 | 0 | 0 | 460 | 0 | 0 |
| w4 | 452 | 0 | 0 | 452 | 0 | 0 |
| st | 618 | 0 | 0 | 618 | 0 | 0 |
