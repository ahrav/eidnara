| run | session | passes in the log | requests the model got | of them with the daemon's output | facts `applied true` | facts `applied false` | said applied, sent as the harness made it | said not applied, sent with the output | passes the daemon ran |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| k1 | plain | 13 | 13 | 13 | 13 | 0 | 0 | 0 | 13 |
| k1 | crashed | 13 | 13 | 11 | 11 | 2 | 0 | 0 | 3 |
| k2 | plain | 13 | 13 | 13 | 13 | 0 | 0 | 0 | 13 |
| k2 | crashed | 13 | 13 | 11 | 11 | 2 | 0 | 0 | 3 |
| k3 | plain | 13 | 13 | 13 | 13 | 0 | 0 | 0 | 13 |
| k3 | crashed | 13 | 13 | 11 | 11 | 2 | 0 | 0 | 3 |
| uf1 | undone-first | 13 | 13 | 13 | 13 | 0 | 0 | 0 | 13 |
| uf2 | undone-first | 13 | 13 | 13 | 13 | 0 | 0 | 0 | 13 |
| uf3 | undone-first | 13 | 13 | 13 | 13 | 0 | 0 | 0 | 13 |

| run | report | exit | session-tagged lines in order | `applied true` in order | `applied false` in order | lines read | free text counted | process facts without a session |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| k1 | all | 0 | 35 | 19 | 2 | 393 | 346 | 5 |
| k1 | one | 0 | 27 | 11 | 2 | 393 | 155 | 7 |
| k2 | all | 0 | 35 | 19 | 2 | 395 | 348 | 5 |
| k2 | one | 0 | 27 | 11 | 2 | 395 | 155 | 7 |
| k3 | all | 0 | 35 | 19 | 2 | 393 | 346 | 5 |
| k3 | one | 0 | 27 | 11 | 2 | 393 | 155 | 7 |
| uf1 | one | 0 | 13 | 13 | 0 | 190 | 157 | 3 |
| uf2 | one | 0 | 13 | 13 | 0 | 190 | 157 | 3 |
| uf3 | one | 0 | 13 | 13 | 0 | 189 | 157 | 3 |
