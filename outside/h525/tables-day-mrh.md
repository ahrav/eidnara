
## Run `tip-day-mrh`: index `day` (1119 references, 50 behind the remote's metadata; the remote holds 1161 records), page 100, no variable

| road | limit | Finds | as the model of this gateway | answers with a key twice | places to second copies | host's places | distinct records of the remote | in the target | kept out | equal to the target | references behind among the results | of them with the live copy sent | ahead of it | alone | median ms | 95th ms | bytes a Find |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| naive | 5 | 1915 | 1915 | 248 | 252 | 3543 | 3291 | 3441 | 1069 | 1151 | 91 | 91 | 17 | 74 | 20.64 | 40.62 | 99010 |
| overask | 5 | 1915 | 1915 | 0 | 0 | 3133 | 3133 | 3441 | 308 | 1767 | 0 | 0 | 0 | 0 | 21.55 | 44.07 | 99011 |
| naive | 10 | 1915 | 1915 | 492 | 617 | 8735 | 8118 | 8486 | 2209 | 916 | 175 | 175 | 34 | 141 | 21.39 | 43.64 | 99011 |
| overask | 10 | 1915 | 1915 | 0 | 0 | 8193 | 8193 | 8486 | 293 | 1818 | 0 | 0 | 0 | 0 | 22.77 | 43.26 | 99011 |
| naive | 16 | 1915 | 1915 | 742 | 1139 | 14985 | 13846 | 14500 | 3152 | 779 | 263 | 263 | 71 | 192 | 21.79 | 42.58 | 99011 |
| overask | 16 | 1915 | 1915 | 0 | 0 | 14294 | 14294 | 14500 | 206 | 1857 | 0 | 0 | 0 | 0 | 22.97 | 44.38 | 99011 |
| naive | 32 | 1915 | 1915 | 1112 | 2553 | 30780 | 28227 | 29549 | 4715 | 575 | 510 | 510 | 158 | 342 | 22.47 | 44.31 | 99011 |
| overask | 32 | 1915 | 1915 | 0 | 0 | 23938 | 23938 | 29549 | 5611 | 967 | 0 | 0 | 0 | 0 | 22.13 | 44.18 | 99011 |

The reports, by road (every limit together):

- naive: 7660 Finds: `memory:complete::current host_references:complete::stale host_records:complete::current`
- overask: 7660 Finds: `memory:complete::current host_references:complete::stale host_records:complete::current`

The Find of all three sources by question family, every limit together:

| family | Finds | with a key twice | lacking a record of the target | equal to the target | with a reference behind whose live copy was sent | of them with that reference alone |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| w1 | 3704 | 1587 | 2154 | 807 | 316 | 249 |
| w2 | 896 | 318 | 270 | 492 | 63 | 42 |
| w3 | 920 | 288 | 254 | 564 | 76 | 43 |
| w4 | 904 | 227 | 203 | 620 | 73 | 34 |
| st | 1236 | 174 | 113 | 938 | 239 | 173 |

## Run `proto-day-mrh`: index `day` (1119 references, 50 behind the remote's metadata; the remote holds 1161 records), page 100, the prototype's gateway with `EIDNARA_PROTOTYPE_SHADOW`

| road | limit | Finds | as the model of this gateway | answers with a key twice | places to second copies | host's places | distinct records of the remote | in the target | kept out | equal to the target | references behind among the results | of them with the live copy sent | ahead of it | alone | median ms | 95th ms | bytes a Find |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| naive | 5 | 1915 | 1915 | 0 | 0 | 3441 | 3441 | 3441 | 0 | 1915 | 0 | 0 | 0 | 0 | 20.37 | 40.84 | 99010 |
| overask | 5 | 1915 | 1915 | 0 | 0 | 3441 | 3441 | 3441 | 0 | 1915 | 0 | 0 | 0 | 0 | 20.77 | 41.39 | 99011 |
| naive | 10 | 1915 | 1915 | 0 | 0 | 8486 | 8486 | 8486 | 0 | 1915 | 0 | 0 | 0 | 0 | 20.60 | 42.74 | 99011 |
| overask | 10 | 1915 | 1915 | 0 | 0 | 8486 | 8486 | 8486 | 0 | 1915 | 0 | 0 | 0 | 0 | 21.16 | 42.92 | 99011 |
| naive | 16 | 1915 | 1915 | 0 | 0 | 14500 | 14500 | 14500 | 0 | 1915 | 0 | 0 | 0 | 0 | 21.34 | 42.24 | 99011 |
| overask | 16 | 1915 | 1915 | 0 | 0 | 14500 | 14500 | 14500 | 0 | 1915 | 0 | 0 | 0 | 0 | 21.51 | 44.18 | 99011 |
| naive | 32 | 1915 | 1915 | 0 | 0 | 29549 | 29549 | 29549 | 0 | 1915 | 0 | 0 | 0 | 0 | 22.28 | 43.35 | 99011 |
| overask | 32 | 1915 | 1915 | 0 | 0 | 29549 | 29549 | 29549 | 0 | 1915 | 0 | 0 | 0 | 0 | 22.10 | 42.10 | 99011 |

The reports, by road (every limit together):

- naive: 7660 Finds: `memory:complete::current host_references:complete::stale host_records:complete::current`
- overask: 7660 Finds: `memory:complete::current host_references:complete::stale host_records:complete::current`

The Find of all three sources by question family, every limit together:

| family | Finds | with a key twice | lacking a record of the target | equal to the target | with a reference behind whose live copy was sent | of them with that reference alone |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| w1 | 3704 | 0 | 0 | 3704 | 0 | 0 |
| w2 | 896 | 0 | 0 | 896 | 0 | 0 |
| w3 | 920 | 0 | 0 | 920 | 0 | 0 |
| w4 | 904 | 0 | 0 | 904 | 0 | 0 |
| st | 1236 | 0 | 0 | 1236 | 0 | 0 |
