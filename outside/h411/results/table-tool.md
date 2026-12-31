| cell (call under test / what moved) | first | rows | retry at 3e3647d13c | rows | retry at the prototype | rows | repeat under a new id (either build) | rows | advice followed | rows | other hand |
|---|---|---|---|---|---|---|---|---|---|---|---|
| create/none | applied | 1/1 | already applied | 1/1 | already applied | 1/1 | applied | 2/2 |  |  |  |
| revise/none | applied | 1/1 | already applied | 1/1 | already applied | 1/1 | stands | 1/1 |  |  |  |
| merge/none | applied | 1/1 | already applied | 1/1 | already applied | 1/1 | stands | 1/1 |  |  |  |
| create/restart | applied | 1/1 | already applied | 1/1 | already applied | 1/1 | applied | 2/2 |  |  |  |
| revise/restart | applied | 1/1 | already applied | 1/1 | already applied | 1/1 | stands | 1/1 |  |  |  |
| merge/restart | applied | 1/1 | already applied | 1/1 | already applied | 1/1 | stands | 1/1 |  |  |  |
| create/pi-revise | applied | 1/1 | already applied | 1/0 | already applied | 1/0 | applied | 2/1 |  |  |  |
| revise/pi-revise | applied | 1/1 | refused:revise-the-newer | 1/0 | already applied | 1/0 | refused:revise-the-newer | 1/0 | applied | 2/1 | 1/0 |
| merge/pi-revise | applied | 1/1 | refused:revise-the-newer | 1/0 | already applied | 1/0 | refused:revise-the-newer | 1/0 | applied | 2/1 | 1/0 |
| create/pi-archive | applied | 1/1 | already applied | 1/0 | already applied | 1/0 | applied | 2/1 |  |  |  |
| revise/pi-archive | applied | 1/1 | refused:not-found | 1/0 | already applied | 1/0 | refused:not-found | 1/0 |  |  |  |
| merge/pi-archive | applied | 1/1 | refused:not-found | 1/0 | already applied | 1/0 | refused:not-found | 1/0 |  |  |  |
| create/pi-merge | applied | 1/1 | already applied | 1/0 | already applied | 1/0 | applied | 2/1 |  |  |  |
| revise/pi-merge | applied | 1/1 | refused:revise-the-newer | 1/0 | already applied | 1/0 | refused:revise-the-newer | 1/0 | applied | 2/1 | 1/0 |
| merge/pi-merge | applied | 1/1 | refused:revise-the-newer | 1/0 | already applied | 1/0 | refused:revise-the-newer | 1/0 | applied | 2/1 | 1/0 |
| create/user-stale | applied | 1/1 | already applied | 1/1 | already applied | 1/1 | applied | 2/2 |  |  |  |
| revise/user-stale | applied | 1/1 | already applied | 1/1 | already applied | 1/1 | stands | 1/1 |  |  |  |
| merge/user-stale | applied | 1/1 | already applied | 1/1 | already applied | 1/1 | stands | 1/1 |  |  |  |
| create/user-reject | applied | 1/1 | already applied | 1/1 | already applied | 1/1 | applied | 2/2 |  |  |  |
| revise/user-reject | applied | 1/1 | refused:not-found | 1/1 | already applied | 1/1 | refused:not-found | 1/1 |  |  |  |
| merge/user-reject | applied | 1/1 | refused:not-found | 1/1 | already applied | 1/1 | refused:not-found | 1/1 |  |  |  |
| create/named | applied | 1/1 | refused:other | 1/1 | refused:other | 1/1 | applied | 2/2 |  |  |  |
| revise/named | applied | 1/1 | refused:already-written-unmatched | 1/1 | refused:already-written-unmatched | 1/1 | stands | 1/1 |  |  |  |
| merge/named | applied | 1/1 | refused:already-written-unmatched | 1/1 | refused:already-written-unmatched | 1/1 | stands | 1/1 |  |  |  |
| create/unnamed | applied | 1/1 | refused:other | 1/1 | refused:other | 1/1 | applied | 2/2 |  |  |  |
| revise/unnamed | applied | 1/1 | refused:already-written-unmatched | 1/1 | refused:already-written-unmatched | 1/1 | stands | 1/1 |  |  |  |
| merge/unnamed | applied | 1/1 | refused:already-written-unmatched | 1/1 | refused:already-written-unmatched | 1/1 | stands | 1/1 |  |  |  |
| create-anti/none | applied | 1/1 | already applied | 1/1 | already applied | 1/1 | applied | 2/2 |  |  |  |
| revise-anti/none | applied | 1/1 | already applied | 1/1 | already applied | 1/1 | stands | 1/1 |  |  |  |
| create-anti/day | applied | 1/1 | already applied | 1/1 | already applied | 1/1 | applied | 2/2 |  |  |  |
| revise-anti/day | applied | 1/1 | already applied | 1/1 | already applied | 1/1 | stands | 1/1 |  |  |  |
| create-anti/day+pi-revise | applied | 1/1 | refused:key-reused | 1/0 | already applied | 1/0 | applied | 2/1 |  |  |  |
| revise-anti/day+pi-revise | applied | 1/1 | refused:revise-the-newer | 1/0 | already applied | 1/0 | refused:revise-the-newer | 1/0 | applied | 2/1 | 1/0 |
| create-anti/pi-revise | applied | 1/1 | already applied | 1/0 | already applied | 1/0 | applied | 2/1 |  |  |  |
| revise-anti/pi-revise | applied | 1/1 | refused:revise-the-newer | 1/0 | already applied | 1/0 | refused:revise-the-newer | 1/0 | applied | 2/1 | 1/0 |
| revise-inherit/none | applied | 4/3 | already applied | 4/3 | already applied | 4/3 | stands | 4/3 |  |  |  |
| revise-inherit/pi-revise | applied | 4/3 | stands | 4/2 | already applied | 4/2 | stands | 4/2 |  |  |  |
| revise-inherit/user-stale | applied | 4/3 | already applied | 4/3 | already applied | 4/3 | stands | 4/3 |  |  |  |
| archive/none | applied | 3/2 | already applied | 3/2 | already applied | 3/2 | refused:taken-out | 3/2 |  |  |  |
| archive/restart | applied | 3/2 | already applied | 3/2 | already applied | 3/2 | refused:taken-out | 3/2 |  |  |  |
| archive/named | applied | 3/2 | refused:taken-out | 3/2 | refused:taken-out | 3/2 | refused:taken-out | 3/2 |  |  |  |
| archive/unnamed | applied | 3/2 | refused:taken-out | 3/2 | refused:taken-out | 3/2 | refused:taken-out | 3/2 |  |  |  |
