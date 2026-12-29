### OpenCode 1.19.6: kind by place, listed / unlisted, at the run's end (behind the fold and the harness's compaction)

| kind | request that carried it | memory store | kernel store | artifacts | logs | other Eidnara, config, cache, workdir, temp | harness store | harness other | last request |
|---|---|---|---|---|---|---|---|---|---|
| 01binary | whole (a:esc) | size alone / whole (a:plain) +size | absent / digest+size alone | absent / whole (a:plain) | absent / size alone | absent | whole (a:esc) | absent | absent |
| 02image | whole (a:esc i:b64) | absent / part (a:plain) | absent / digest alone | absent / part (a:plain) | absent | absent | whole (a:esc i:b64) | absent | absent |
| 03fivemb | part (h:esc) | absent / part (h:plain) | absent | absent / part (h:plain) | absent | absent | part (h:esc) | whole (h:plain m:plain t:plain) | absent |
| 04longline | absent | absent / size alone | absent | absent / size alone | absent | absent | absent | whole (h:plain m:plain t:plain) | absent |
| 05notebook | whole (a:esc2 i:b64) | absent / whole (a:esc i:b64) | absent / digest alone | absent / whole (a:esc i:b64) | absent | absent | whole (a:esc2 i:b64) | absent | absent |
| 06ansidiff | whole (a:esc) | absent | absent | absent | absent | absent | whole (a:esc) | absent | absent |
| 07base64 | whole (a:b64) | absent / whole (a:b64) | absent / digest alone | absent / whole (a:b64) | absent | absent | whole (a:b64) | absent | absent |
| 08bomnul | whole (a:esc) | absent / whole (a:plain) | absent / digest alone | absent / whole (a:plain) | absent | absent | whole (a:esc) | absent | absent |
| 09split | part (a:esc) | absent / part (a:plain) | absent / digest alone | absent / part (a:plain) | absent | absent | whole (a:esc c:b64 d:esc x:esc t:esc f:raw) | absent | absent |
| 10error | whole (a:esc) | absent / whole (a:plain) | absent / digest alone | absent / whole (a:plain) | absent | absent | whole (a:esc) | absent | absent |

### Pi 1.10.0: kind by place, listed / unlisted, at the run's end (behind the fold and the harness's compaction)

| kind | request that carried it | memory store | kernel store | artifacts | logs | other Eidnara, config, cache, workdir, temp | harness store | harness other | last request |
|---|---|---|---|---|---|---|---|---|---|
| 01binary | whole (a:esc) | size alone / whole (a:plain) +size | absent / digest+size alone | absent / whole (a:plain) | absent / size alone | absent | whole (a:esc) | absent | absent |
| 02image | whole (a:esc i:b64) | absent / part (a:plain) | absent | absent | absent | absent | whole (a:esc i:b64) | absent | absent |
| 03fivemb | whole (h:esc m:esc t:esc) | absent | absent | absent | absent / size alone | absent | whole (h:esc m:esc t:esc) | absent | absent |
| 04longline | whole (h:esc m:esc t:esc) | absent / whole (h:plain m:plain t:plain) | absent | absent | absent / size alone | absent | whole (h:esc m:esc t:esc) | absent | absent |
| 05notebook | whole (a:esc2 i:b64) | absent / whole (a:esc i:b64) | absent / digest alone | absent / whole (a:esc i:b64) | absent | absent | whole (a:esc2 i:b64) | absent | absent |
| 06ansidiff | whole (a:esc) | absent | absent | absent | absent | absent | whole (a:esc) | absent | absent |
| 07base64 | whole (a:b64) | absent / whole (a:b64) | absent / digest alone | absent / whole (a:b64) | absent | absent | whole (a:b64) | absent | absent |
| 08bomnul | whole (a:esc) | absent / whole (a:plain) | absent / digest alone | absent / whole (a:plain) | absent | absent | whole (a:esc) | absent | absent |
| 09split | part (a:esc b:esc c:esc) | absent / part (a:plain b:raw c:raw) | absent / digest alone | absent / part (b:plain a:plain c:plain) | absent | absent | whole (a:esc b:esc c:esc d:esc x:esc) | absent | absent |
| 10error | whole (a:esc) | absent / whole (a:plain) | absent / digest alone | absent / whole (a:plain) | absent | absent | whole (a:esc) | absent | absent |

Listed: 0 of 100 cells of Eidnara's own places (5 places by 20 runs) hold a marker of the result. Unlisted: 16 of 20 runs hold one in at least one of them. The word that the assistant's answer repeated stands in an Eidnara file in 20 of 20 listed runs.
