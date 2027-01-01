
## Run `tip-day-p30`: index `day` (1119 references, 50 behind the remote's metadata; the remote holds 1161 records), page 30, no variable

| road | limit | Finds | as the model of this gateway | answers with a key twice | places to second copies | host's places | distinct records of the remote | in the target | kept out | equal to the target | references behind among the results | of them with the live copy sent | ahead of it | alone | median ms | 95th ms | bytes a Find |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| live | 5 | 1915 | 1915 | 0 | 0 | 2435 | 2435 | 2904 | 564 | 1518 | 0 | 0 | 0 | 0 | 9.88 | 24.61 | 34544 |
| naive | 5 | 1915 | 1915 | 86 | 88 | 2973 | 2885 | 2904 | 27 | 1822 | 41 | 23 | 0 | 8 | 16.63 | 37.33 | 34562 |
| overask | 5 | 1915 | 1915 | 0 | 0 | 2904 | 2904 | 2904 | 0 | 1915 | 18 | 0 | 0 | 0 | 16.75 | 38.94 | 34563 |
| live | 10 | 1915 | 1915 | 0 | 0 | 6431 | 6431 | 7235 | 942 | 1407 | 0 | 0 | 0 | 0 | 9.87 | 25.53 | 34545 |
| naive | 10 | 1915 | 1915 | 174 | 213 | 7426 | 7213 | 7235 | 40 | 1725 | 84 | 50 | 0 | 18 | 17.34 | 37.73 | 34563 |
| overask | 10 | 1915 | 1915 | 0 | 0 | 7235 | 7235 | 7235 | 0 | 1915 | 34 | 0 | 0 | 0 | 17.77 | 38.05 | 34563 |
| live | 16 | 1915 | 1915 | 0 | 0 | 11338 | 11338 | 12521 | 1390 | 1338 | 0 | 0 | 0 | 0 | 9.71 | 25.50 | 34545 |
| naive | 16 | 1915 | 1915 | 296 | 438 | 12921 | 12483 | 12521 | 60 | 1601 | 135 | 71 | 0 | 22 | 17.77 | 37.51 | 34563 |
| overask | 16 | 1915 | 1915 | 0 | 0 | 12521 | 12521 | 12521 | 0 | 1915 | 64 | 0 | 0 | 0 | 18.61 | 40.63 | 34563 |
| live | 32 | 1915 | 1915 | 0 | 0 | 23957 | 23957 | 25898 | 2539 | 1185 | 0 | 0 | 0 | 0 | 10.66 | 27.24 | 34545 |
| naive | 32 | 1915 | 1915 | 581 | 1137 | 26978 | 25841 | 25898 | 93 | 1308 | 288 | 154 | 0 | 36 | 18.44 | 41.77 | 34563 |
| overask | 32 | 1915 | 1915 | 0 | 0 | 25805 | 25805 | 25898 | 93 | 1742 | 134 | 0 | 0 | 0 | 18.81 | 40.52 | 34563 |

The reports, by road (every limit together):

- live: 7660 Finds: `memory:complete::current host_records:complete::current`
- naive: 7660 Finds: `memory:complete::current host_records:complete::current host_references:complete::stale`
- overask: 7660 Finds: `memory:complete::current host_records:complete::current host_references:complete::stale`

The Find of all three sources by question family, every limit together:

| family | Finds | with a key twice | lacking a record of the target | equal to the target | with a reference behind whose live copy was sent | of them with that reference alone |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| w1 | 3704 | 779 | 24 | 2925 | 47 | 0 |
| w2 | 896 | 121 | 61 | 775 | 27 | 0 |
| w3 | 920 | 112 | 61 | 808 | 42 | 0 |
| w4 | 904 | 77 | 36 | 827 | 37 | 0 |
| st | 1236 | 48 | 0 | 1121 | 113 | 80 |

## Run `proto-day-p30`: index `day` (1119 references, 50 behind the remote's metadata; the remote holds 1161 records), page 30, the prototype's gateway with `EIDNARA_PROTOTYPE_SHADOW`

| road | limit | Finds | as the model of this gateway | answers with a key twice | places to second copies | host's places | distinct records of the remote | in the target | kept out | equal to the target | references behind among the results | of them with the live copy sent | ahead of it | alone | median ms | 95th ms | bytes a Find |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| live | 5 | 1915 | 1915 | 0 | 0 | 2435 | 2435 | 2904 | 564 | 1518 | 0 | 0 | 0 | 0 | 10.09 | 26.72 | 34544 |
| naive | 5 | 1915 | 1915 | 0 | 0 | 2904 | 2904 | 2904 | 0 | 1915 | 18 | 0 | 0 | 0 | 16.80 | 37.13 | 34562 |
| overask | 5 | 1915 | 1915 | 0 | 0 | 2904 | 2904 | 2904 | 0 | 1915 | 18 | 0 | 0 | 0 | 17.31 | 37.30 | 34563 |
| live | 10 | 1915 | 1915 | 0 | 0 | 6431 | 6431 | 7235 | 942 | 1407 | 0 | 0 | 0 | 0 | 9.46 | 26.32 | 34545 |
| naive | 10 | 1915 | 1915 | 0 | 0 | 7235 | 7235 | 7235 | 0 | 1915 | 34 | 0 | 0 | 0 | 16.96 | 38.41 | 34563 |
| overask | 10 | 1915 | 1915 | 0 | 0 | 7235 | 7235 | 7235 | 0 | 1915 | 34 | 0 | 0 | 0 | 17.46 | 39.97 | 34563 |
| live | 16 | 1915 | 1915 | 0 | 0 | 11338 | 11338 | 12521 | 1390 | 1338 | 0 | 0 | 0 | 0 | 10.54 | 26.76 | 34545 |
| naive | 16 | 1915 | 1915 | 0 | 0 | 12521 | 12521 | 12521 | 0 | 1915 | 64 | 0 | 0 | 0 | 17.13 | 40.33 | 34563 |
| overask | 16 | 1915 | 1915 | 0 | 0 | 12521 | 12521 | 12521 | 0 | 1915 | 64 | 0 | 0 | 0 | 18.03 | 38.88 | 34563 |
| live | 32 | 1915 | 1915 | 0 | 0 | 23957 | 23957 | 25898 | 2539 | 1185 | 0 | 0 | 0 | 0 | 10.45 | 26.75 | 34545 |
| naive | 32 | 1915 | 1915 | 0 | 0 | 25898 | 25898 | 25898 | 0 | 1915 | 134 | 0 | 0 | 0 | 17.86 | 39.57 | 34563 |
| overask | 32 | 1915 | 1915 | 0 | 0 | 25898 | 25898 | 25898 | 0 | 1915 | 134 | 0 | 0 | 0 | 17.76 | 40.40 | 34563 |

The reports, by road (every limit together):

- live: 7660 Finds: `memory:complete::current host_records:complete::current`
- naive: 7660 Finds: `memory:complete::current host_records:complete::current host_references:complete::stale`
- overask: 7660 Finds: `memory:complete::current host_records:complete::current host_references:complete::stale`

The Find of all three sources by question family, every limit together:

| family | Finds | with a key twice | lacking a record of the target | equal to the target | with a reference behind whose live copy was sent | of them with that reference alone |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| w1 | 3704 | 0 | 0 | 3704 | 0 | 0 |
| w2 | 896 | 0 | 0 | 896 | 0 | 0 |
| w3 | 920 | 0 | 0 | 920 | 0 | 0 |
| w4 | 904 | 0 | 0 | 904 | 0 | 0 |
| st | 1236 | 0 | 0 | 1236 | 0 | 0 |
