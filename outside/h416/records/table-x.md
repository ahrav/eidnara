| run | session | passes in the log | requests the model got | of them with the daemon's output | facts `applied true` | facts `applied false` | said applied, sent as the harness made it | said not applied, sent with the output | passes the daemon ran |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| x1 | plain | 13 | 13 | 13 | 13 | 0 | 0 | 0 | 13 |
| x1 | twins | 19 | 19 | 19 | 19 | 0 | 0 | 0 | 19 |
| x1 | short1 | 3 | 3 | 3 | 3 | 0 | 0 | 0 | 3 |
| x2 | plain | 13 | 13 | 13 | 13 | 0 | 0 | 0 | 13 |
| x2 | twins | 19 | 19 | 19 | 19 | 0 | 0 | 0 | 19 |
| x2 | short1 | 3 | 3 | 3 | 3 | 0 | 0 | 0 | 3 |
| x3 | plain | 13 | 13 | 13 | 13 | 0 | 0 | 0 | 13 |
| x3 | twins | 19 | 19 | 19 | 19 | 0 | 0 | 0 | 19 |
| x3 | short1 | 3 | 3 | 3 | 3 | 0 | 0 | 0 | 3 |
| s1 | plain | 13 | 13 | 13 | 13 | 0 | 0 | 0 | 13 |
| s1 | short1 | 3 | 3 | 3 | 3 | 0 | 0 | 0 | 3 |
| s2 | plain | 13 | 13 | 13 | 13 | 0 | 0 | 0 | 13 |
| s2 | short1 | 3 | 3 | 3 | 3 | 0 | 0 | 0 | 3 |
| s3 | plain | 13 | 13 | 13 | 13 | 0 | 0 | 0 | 13 |
| s3 | short1 | 3 | 3 | 3 | 3 | 0 | 0 | 0 | 3 |

| run | report | exit | session-tagged lines in order | `applied true` in order | `applied false` in order | lines read | free text counted | process facts without a session |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| x1 | all | 0 | 30 | 30 | 0 | 534 | 487 | 10 |
| x1 | gh-notitle | 0 | 3 | 3 | 0 | 534 | 37 | 12 |
| x1 | no-sessions-yes | 0 | 30 | 30 | 0 | 534 | 487 | 10 |
| x1 | no-sessions | 0 | 0 | 0 | 0 | 534 | 0 | 12 |
| x1 | one | 0 | 3 | 3 | 0 | 534 | 37 | 12 |
| x1 | paths | 0 | 3 | 3 | 0 | 534 | 37 | 12 |
| x1 | secret-again | 0 | 3 | 3 | 0 | 534 | 37 | 12 |
| x1 | secret-bearer | 0 | 3 | 3 | 0 | 534 | 37 | 12 |
| x1 | secret-curl | 0 | 3 | 3 | 0 | 534 | 37 | 12 |
| x1 | secret-mysql | 0 | 3 | 3 | 0 | 534 | 37 | 12 |
| x1 | secret-provider | 0 | 3 | 3 | 0 | 534 | 37 | 12 |
| x1 | secret-pwd | 0 | 3 | 3 | 0 | 534 | 37 | 12 |
| x1 | secret-token | 0 | 3 | 3 | 0 | 534 | 37 | 12 |
| x1 | secret-unnamed | 0 | 3 | 3 | 0 | 534 | 37 | 12 |
| x1 | secret-url | 0 | 3 | 3 | 0 | 534 | 37 | 12 |
| x1 | session-2 | 0 | 19 | 19 | 0 | 534 | 230 | 12 |
| x1 | session-3 | 0 | 13 | 13 | 0 | 534 | 157 | 12 |
| x2 | all | 0 | 30 | 30 | 0 | 536 | 489 | 10 |
| x2 | gh-notitle | 0 | 3 | 3 | 0 | 536 | 37 | 12 |
| x2 | no-sessions-yes | 0 | 30 | 30 | 0 | 536 | 489 | 10 |
| x2 | no-sessions | 0 | 0 | 0 | 0 | 536 | 0 | 12 |
| x2 | one | 0 | 3 | 3 | 0 | 536 | 37 | 12 |
| x2 | paths | 0 | 3 | 3 | 0 | 536 | 37 | 12 |
| x2 | secret-again | 0 | 3 | 3 | 0 | 536 | 37 | 12 |
| x2 | secret-bearer | 0 | 3 | 3 | 0 | 536 | 37 | 12 |
| x2 | secret-curl | 0 | 3 | 3 | 0 | 536 | 37 | 12 |
| x2 | secret-mysql | 0 | 3 | 3 | 0 | 536 | 37 | 12 |
| x2 | secret-provider | 0 | 3 | 3 | 0 | 536 | 37 | 12 |
| x2 | secret-pwd | 0 | 3 | 3 | 0 | 536 | 37 | 12 |
| x2 | secret-token | 0 | 3 | 3 | 0 | 536 | 37 | 12 |
| x2 | secret-unnamed | 0 | 3 | 3 | 0 | 536 | 37 | 12 |
| x2 | secret-url | 0 | 3 | 3 | 0 | 536 | 37 | 12 |
| x2 | session-2 | 0 | 19 | 19 | 0 | 536 | 230 | 12 |
| x2 | session-3 | 0 | 13 | 13 | 0 | 536 | 157 | 12 |
| x3 | all | 0 | 30 | 30 | 0 | 537 | 490 | 10 |
| x3 | gh-notitle | 0 | 3 | 3 | 0 | 537 | 37 | 12 |
| x3 | no-sessions-yes | 0 | 30 | 30 | 0 | 537 | 490 | 10 |
| x3 | no-sessions | 0 | 0 | 0 | 0 | 537 | 0 | 12 |
| x3 | one | 0 | 3 | 3 | 0 | 537 | 37 | 12 |
| x3 | paths | 0 | 3 | 3 | 0 | 537 | 37 | 12 |
| x3 | secret-again | 0 | 3 | 3 | 0 | 537 | 37 | 12 |
| x3 | secret-bearer | 0 | 3 | 3 | 0 | 537 | 37 | 12 |
| x3 | secret-curl | 0 | 3 | 3 | 0 | 537 | 37 | 12 |
| x3 | secret-mysql | 0 | 3 | 3 | 0 | 537 | 37 | 12 |
| x3 | secret-provider | 0 | 3 | 3 | 0 | 537 | 37 | 12 |
| x3 | secret-pwd | 0 | 3 | 3 | 0 | 537 | 37 | 12 |
| x3 | secret-token | 0 | 3 | 3 | 0 | 537 | 37 | 12 |
| x3 | secret-unnamed | 0 | 3 | 3 | 0 | 537 | 37 | 12 |
| x3 | secret-url | 0 | 3 | 3 | 0 | 537 | 37 | 12 |
| x3 | session-2 | 0 | 19 | 19 | 0 | 537 | 230 | 12 |
| x3 | session-3 | 0 | 13 | 13 | 0 | 537 | 157 | 12 |
| s1 | all | 0 | 16 | 16 | 0 | 244 | 222 | 6 |
| s1 | session-2 | 0 | 13 | 13 | 0 | 244 | 157 | 6 |
| s2 | all | 0 | 16 | 16 | 0 | 244 | 222 | 6 |
| s2 | session-2 | 0 | 13 | 13 | 0 | 244 | 157 | 6 |
| s3 | all | 0 | 16 | 16 | 0 | 244 | 222 | 6 |
| s3 | session-2 | 0 | 13 | 13 | 0 | 244 | 157 | 6 |
