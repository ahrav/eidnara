| write under test / what moved | first | rows | retry, same write_id | rows | repeat, new write_id | rows |
|---|---|---|---|---|---|---|
| put/none | written 90bd.. r1 | 1/1 | written 90bd.. r1 | 1/1 | written af83.. r1 | 2/2 |
| correct/none | written 540f.. r2 | 1/1 | written 540f.. r2 | 1/1 | changed 540f.. r2 | 1/1 |
| put/restart | written a2f7.. r1 | 1/1 | written a2f7.. r1 | 1/1 | written 726d.. r1 | 2/2 |
| correct/restart | written 69cc.. r2 | 1/1 | written 69cc.. r2 | 1/1 | changed 69cc.. r2 | 1/1 |
| put/gw-correct | written d41c.. r1 | 1/1 | written d41c.. r1 | 1/0 | written 9f03.. r1 | 2/1 |
| correct/gw-correct | written 757e.. r2 | 1/1 | written 757e.. r2 | 1/0 | changed 757e.. r3 | 1/0 |
| put/gw-retire | written 42bd.. r1 | 1/1 | written 42bd.. r1 | 1/0 | written 78ac.. r1 | 2/1 |
| correct/gw-retire | written b50a.. r2 | 1/1 | written b50a.. r2 | 1/0 | missing | 1/0 |
| put/pi-revise | written ee60.. r1 | 1/1 | written ee60.. r1 | 1/0 | written df3c.. r1 | 2/1 |
| correct/pi-revise | written 9d7e.. r2 | 1/1 | written 9d7e.. r2 | 1/0 | changed 9d7e.. r3 | 1/0 |
| put/pi-archive | written b461.. r1 | 1/1 | written b461.. r1 | 1/0 | written 5bc9.. r1 | 2/1 |
| correct/pi-archive | written cb49.. r2 | 1/1 | written cb49.. r2 | 1/0 | missing | 1/0 |
| put/user-stale | written d597.. r1 | 1/1 | written d597.. r1 | 1/1 | written 62d0.. r1 | 2/2 |
| correct/user-stale | written 4d7d.. r2 | 1/1 | written 4d7d.. r2 | 1/1 | changed 4d7d.. r2 | 1/1 |
| put/user-reject | written 5eb8.. r1 | 1/1 | written 5eb8.. r1 | 1/1 | written 911a.. r1 | 2/2 |
| correct/user-reject | written 4560.. r2 | 1/1 | written 4560.. r2 | 1/1 | missing | 1/1 |
| put/other-principal | written 4001.. r1 | 1/1 | written 22bf.. r1 | 2/2 | written 4a61.. r1 | 3/3 |
| correct/other-principal | written a575.. r2 | 1/1 | changed a575.. r2 | 1/1 | changed a575.. r2 | 1/1 |
| retire/none | written e7cf.. r1 | 1/0 | written e7cf.. r1 | 1/0 | missing | 1/0 |
| retire/restart | written 7b27.. r1 | 1/0 | written 7b27.. r1 | 1/0 | missing | 1/0 |
| retire/other-principal | written 9b3d.. r1 | 1/0 | missing | 1/0 | missing | 1/0 |
