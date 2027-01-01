
## Run `tip-repair`: index `repair` (1161 references, 0 behind the remote's metadata; the remote holds 1161 records), page 100, no variable

| road | limit | Finds | as the model of this gateway | answers with a key twice | places to second copies | host's places | distinct records of the remote | in the target | kept out | equal to the target | references behind among the results | of them with the live copy sent | ahead of it | alone | median ms | 95th ms | bytes a Find |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| naive | 5 | 1915 | 1915 | 176 | 177 | 3549 | 3372 | 3441 | 69 | 1739 | 0 | 0 | 0 | 0 | 20.02 | 40.02 | 99010 |
| overask | 5 | 1915 | 1915 | 0 | 0 | 3441 | 3441 | 3441 | 0 | 1915 | 0 | 0 | 0 | 0 | 20.39 | 40.21 | 99011 |
| naive | 10 | 1915 | 1915 | 294 | 345 | 8736 | 8391 | 8486 | 95 | 1621 | 0 | 0 | 0 | 0 | 20.51 | 39.78 | 99011 |
| overask | 10 | 1915 | 1915 | 0 | 0 | 8486 | 8486 | 8486 | 0 | 1915 | 0 | 0 | 0 | 0 | 21.56 | 41.53 | 99011 |
| naive | 16 | 1915 | 1915 | 450 | 632 | 14999 | 14367 | 14500 | 133 | 1465 | 0 | 0 | 0 | 0 | 20.90 | 40.70 | 99011 |
| overask | 16 | 1915 | 1915 | 0 | 0 | 14500 | 14500 | 14500 | 0 | 1915 | 0 | 0 | 0 | 0 | 22.20 | 44.59 | 99011 |
| naive | 32 | 1915 | 1915 | 746 | 1432 | 30800 | 29368 | 29549 | 181 | 1169 | 0 | 0 | 0 | 0 | 22.34 | 42.41 | 99011 |
| overask | 32 | 1915 | 1915 | 0 | 0 | 29368 | 29368 | 29549 | 181 | 1593 | 0 | 0 | 0 | 0 | 22.03 | 43.12 | 99011 |

The reports, by road (every limit together):

- naive: 7660 Finds: `memory:complete::current host_records:complete::current host_references:complete::stale`
- overask: 7660 Finds: `memory:complete::current host_records:complete::current host_references:complete::stale`

The Find of all three sources by question family, every limit together:

| family | Finds | with a key twice | lacking a record of the target | equal to the target | with a reference behind whose live copy was sent | of them with that reference alone |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| w1 | 3704 | 757 | 0 | 2947 | 0 | 0 |
| w2 | 896 | 278 | 128 | 618 | 0 | 0 |
| w3 | 920 | 269 | 150 | 651 | 0 | 0 |
| w4 | 904 | 213 | 116 | 691 | 0 | 0 |
| st | 1236 | 149 | 1 | 1087 | 0 | 0 |
