| run | session | passes in the log | requests the model got | of them with the daemon's output | facts `applied true` | facts `applied false` | said applied, sent as the harness made it | said not applied, sent with the output | passes the daemon ran |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| c1 | caught | 19 | 19 | 15 | 15 | 4 | 0 | 0 | 19 |
| c2 | caught | 19 | 19 | 15 | 15 | 4 | 0 | 0 | 18 |
| c3 | caught | 19 | 19 | 15 | 15 | 4 | 0 | 0 | 19 |

| run | report | exit | session-tagged lines in order | `applied true` in order | `applied false` in order | lines read | free text counted | process facts without a session |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| c1 | one | 0 | 23 | 15 | 4 | 253 | 209 | 3 |
| c2 | one | 0 | 23 | 15 | 4 | 253 | 209 | 3 |
| c3 | one | 0 | 23 | 15 | 4 | 253 | 209 | 3 |

| run | daemon held, ms behind the turn's start | the daemon received the pass | the daemon completed it | coverage ordinal, ahead of the hold to two seconds behind it | row version | the request the model got | the plugin's fact |
| --- | --- | --- | --- | --- | --- | --- | --- |
| c1 | 10 | yes | yes, 49 ms behind the turn's end | 8 to 10 | 30 to 40 | 15 messages, without the daemon's output | `{"decision":"error","served_from":"raw","applied":false,"elapsed_ms":5009,"daemon_ms":0,"messages":15}` |
| c1 | 20 | yes | yes, 30 ms behind the turn's end | 12 to 14 | 42 to 52 | 19 messages, without the daemon's output | `{"decision":"error","served_from":"raw","applied":false,"elapsed_ms":5005,"daemon_ms":0,"messages":19}` |
| c1 | 30 | yes | yes, 20 ms behind the turn's end | 16 to 18 | 54 to 64 | 23 messages, without the daemon's output | `{"decision":"error","served_from":"raw","applied":false,"elapsed_ms":5005,"daemon_ms":0,"messages":23}` |
| c1 | 40 | yes | yes, 8 ms behind the turn's end | 20 to 22 | 67 to 72 | 27 messages, without the daemon's output | `{"decision":"error","served_from":"raw","applied":false,"elapsed_ms":5006,"daemon_ms":0,"messages":27}` |
| c1 | 50 | yes | yes, -17 ms behind the turn's end | 22 to 24 | 75 to 84 | 9 messages, with the daemon's output | `{"decision":"HARD","served_from":"transform","applied":true,"summary_begun":true,"elapsed_ms":44,"daemon_ms":36,"messages":31}` |
| c1 | 60 | yes | yes, -28 ms behind the turn's end | 26 to 28 | 87 to 96 | 9 messages, with the daemon's output | `{"decision":"HARD","served_from":"transform","applied":true,"summary_begun":true,"elapsed_ms":42,"daemon_ms":35,"messages":35}` |
| c2 | 10 | no | no | 6 to 6 | 25 to 29 | 15 messages, without the daemon's output | `{"decision":"error","served_from":"raw","applied":false,"elapsed_ms":5008,"daemon_ms":0,"messages":15}` |
| c2 | 20 | yes | yes, 42 ms behind the turn's end | 8 to 12 | 31 to 41 | 19 messages, without the daemon's output | `{"decision":"error","served_from":"raw","applied":false,"elapsed_ms":5006,"daemon_ms":0,"messages":19}` |
| c2 | 30 | yes | yes, 17 ms behind the turn's end | 14 to 16 | 43 to 53 | 23 messages, without the daemon's output | `{"decision":"error","served_from":"raw","applied":false,"elapsed_ms":5006,"daemon_ms":0,"messages":23}` |
| c2 | 40 | yes | yes, 8 ms behind the turn's end | 18 to 20 | 55 to 61 | 27 messages, without the daemon's output | `{"decision":"error","served_from":"raw","applied":false,"elapsed_ms":5005,"daemon_ms":0,"messages":27}` |
| c2 | 50 | yes | yes, -14 ms behind the turn's end | 20 to 24 | 64 to 73 | 9 messages, with the daemon's output | `{"decision":"HARD","served_from":"transform","applied":true,"summary_begun":true,"elapsed_ms":47,"daemon_ms":39,"messages":31}` |
| c2 | 60 | yes | yes, -28 ms behind the turn's end | 26 to 28 | 76 to 85 | 9 messages, with the daemon's output | `{"decision":"HARD","served_from":"transform","applied":true,"summary_begun":true,"elapsed_ms":42,"daemon_ms":35,"messages":35}` |
| c3 | 10 | yes | yes, 53 ms behind the turn's end | 8 to 10 | 30 to 40 | 15 messages, without the daemon's output | `{"decision":"error","served_from":"raw","applied":false,"elapsed_ms":5008,"daemon_ms":0,"messages":15}` |
| c3 | 20 | yes | yes, 27 ms behind the turn's end | 12 to 14 | 42 to 52 | 19 messages, without the daemon's output | `{"decision":"error","served_from":"raw","applied":false,"elapsed_ms":5006,"daemon_ms":0,"messages":19}` |
| c3 | 30 | yes | yes, 20 ms behind the turn's end | 16 to 18 | 54 to 64 | 23 messages, without the daemon's output | `{"decision":"error","served_from":"raw","applied":false,"elapsed_ms":5005,"daemon_ms":0,"messages":23}` |
| c3 | 40 | yes | yes, 3 ms behind the turn's end | 20 to 22 | 67 to 76 | 27 messages, without the daemon's output | `{"decision":"error","served_from":"raw","applied":false,"elapsed_ms":5006,"daemon_ms":0,"messages":27}` |
| c3 | 50 | yes | yes, -18 ms behind the turn's end | 24 to 26 | 79 to 88 | 7 messages, with the daemon's output | `{"decision":"HARD","served_from":"transform","applied":true,"summary_begun":true,"elapsed_ms":42,"daemon_ms":34,"messages":31}` |
| c3 | 60 | yes | yes, -28 ms behind the turn's end | 28 to 30 | 91 to 100 | 7 messages, with the daemon's output | `{"decision":"HARD","served_from":"transform","applied":true,"summary_begun":true,"elapsed_ms":42,"daemon_ms":35,"messages":35}` |
