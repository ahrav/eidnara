
### Ada

| Q | should | line mode v2, one Find | line mode v1, one Find | tool mode, one call a server | Pi `eidnara_search` | OpenCode `eidnara_search` |
| --- | --- | --- | --- | --- | --- | --- |
| Q1 | O1 M1 T1 S1 P1 | S2 P1 T1 M1 O1 S5 S4 O4 M3 T2 | J5 J2 J1 | memory: P1 J5 P3 P2 J2 J1; task: T1 T2 T5 T4 T3; team: M1 M3 M5 M4 M2; shared: S2 S5 S4 S1 S3; organization: O1 O4 O5 O2 | P1 J5 P3 P2 J2 J1 | P1 J5 P3 P2 J2 J1 |
| Q2 | O2 M2 J2 P2 | O2 P2 J2 S4 M4 O4 P3 M3 S2 M2 | J2 J5 J4 J1 | memory: P2 J2 P3 J5 J4 P1 J1; task: T5 T4 T3 T2 T1; team: M4 M3 M2 M5 M1; shared: S4 S2 S5 S3 S1; organization: O2 O4 O5 O1 | J2 P3 P2 J5 J4 J1 J3 P1 | J2 P3 P2 J5 J4 J1 J3 P1 |
| Q3 | O3 J3 S2 P3 | O3 P3 J3 S2 | J3 | memory: P3 J3; task: none; team: none; shared: S2; organization: O3 | P3 J3 J2 J5 J4 J1 | P3 J3 J2 J5 J4 J1 |
| Q4 | O4 M3 T2 | O4 M3 T2 | none | memory: none; task: T2; team: M3; shared: none; organization: O4 | J5 J4 P3 J2 J1 | J5 J4 P3 J2 J1 |
| Q5 | O5 M4 J4 T3 | O5 M4 T3 J4 P1 S1 S5 T5 J5 M5 | J4 J5 J2 J1 | memory: J4 P1 J5 P3 P2 J2 J1; task: T3 T5 T4 T2 T1; team: M4 M5 M3 M2 M1; shared: S1 S5 S4 S3 S2; organization: O5 O4 O2 O1 | J4 P1 J5 P3 P2 J2 J1 | J4 P1 J5 P3 P2 J2 J1 |
| Q6 | M5 S3 | M5 S3 S5 T5 J5 O5 S4 T4 M4 O4 | J5 J2 J1 | memory: J5 P3 P2 J2 P1 J1; task: T5 T4 T3 T2 T1; team: M5 M4 M3 M2 M1; shared: S3 S5 S4 S2 S1; organization: O5 O4 O2 O1 | J5 P3 P2 J2 P1 J1 | J5 P3 P2 J2 P1 J1 |
| Q7 | S1 S2 S3 S4 S5 | S4 S2 M4 O4 P3 S3 M3 P2 O2 S1 | J5 J2 J1 | memory: P3 P2 J5 J2 P1 J1; task: T5 T4 T3 T2 T1; team: M4 M3 M5 M2 M1; shared: S4 S2 S3 S1 S5; organization: O4 O2 O5 O1 | P3 P2 J5 J2 P1 J1 | P3 P2 J5 J2 P1 J1 |
| Q8 | T1 T2 T3 T4 T5 | S5 T5 J5 M5 O5 S4 T4 M4 O4 P3 | J5 J2 J1 | memory: J5 P3 P2 J2 P1 J1; task: T5 T4 T3 T2 T1; team: M5 M4 M3 M2 M1; shared: S5 S4 S3 S2 S1; organization: O5 O4 O2 O1 | J5 P3 P2 J2 P1 J1 | J5 P3 P2 J2 P1 J1 |
| Q9 | J5 | J5 S5 T5 M5 O5 S4 T4 M4 O4 P3 | J5 J2 J1 | memory: J5 P3 P2 J2 P1 J1; task: T5 T4 T3 T2 T1; team: M5 M4 M3 M2 M1; shared: S5 S4 S3 S2 S1; organization: O5 O4 O2 O1 | J5 P3 J2 J1 J4 P2 P1 | J5 P3 J2 J1 J4 P2 P1 |
| Q10 | P1 | P1 | none | memory: P1; task: none; team: none; shared: none; organization: none | P1 | P1 |

### Ben

| Q | should | line mode v2, one Find | line mode v1, one Find | tool mode, one call a server | Pi `eidnara_search` |
| --- | --- | --- | --- | --- | --- |
| Q1 | O1 S1 | S2 O1 S5 S4 O4 S1 P5 J5 O5 S3 | J5 J2 J1 | memory: P5 J5 J2 J1; shared: S2 S5 S4 S1 S3; organization: O1 O4 O5 O2 | P5 J5 J2 J1 |
| Q2 | O2 J2 | O2 J2 P5 S4 O4 S2 S5 J5 O5 J4 | J2 J5 J4 J1 | memory: J2 P5 J5 J4 J1; shared: S4 S2 S5 S3 S1; organization: O2 O4 O5 O1 | J2 P5 J5 J4 J1 P4 J3 |
| Q3 | O3 J3 S2 P4 | O3 P4 J3 S2 | J3 | memory: P4 J3; shared: S2; organization: O3 | P4 J3 J2 J5 J4 J1 |
| Q4 | O4 P5 | O4 P5 | none | memory: P5; shared: none; organization: O4 | P5 J5 J4 J2 J1 |
| Q5 | O5 J4 | O5 P5 J4 S1 S5 J5 S4 O4 S3 S2 | J4 J5 J2 J1 | memory: P5 J4 J5 J2 J1; shared: S1 S5 S4 S3 S2; organization: O5 O4 O2 O1 | P5 J4 J5 J2 J1 |
| Q6 | S3 | S3 P5 S5 J5 O5 S4 O4 S2 J2 O2 | J5 J2 J1 | memory: P5 J5 J2 J1; shared: S3 S5 S4 S2 S1; organization: O5 O4 O2 O1 | P5 J5 J2 J1 |
| Q7 | S1 S2 S3 S4 S5 | S4 P5 S2 O4 S3 O2 S1 S5 J5 O5 | J5 J2 J1 | memory: P5 J5 J2 J1; shared: S4 S2 S3 S1 S5; organization: O4 O2 O5 O1 | P5 J5 J2 J1 |
| Q8 | none | P5 S5 J5 O5 S4 O4 S3 S2 J2 O2 | J5 J2 J1 | memory: P5 J5 J2 J1; shared: S5 S4 S3 S2 S1; organization: O5 O4 O2 O1 | P5 J5 J2 J1 |
| Q9 | J5 | J5 P5 S5 O5 S4 O4 S3 S2 J2 O2 | J5 J2 J1 | memory: J5 P5 J2 J1; shared: S5 S4 S3 S2 S1; organization: O5 O4 O2 O1 | J5 J2 J1 P5 J4 |
| Q10 | none | none | none | memory: none; shared: none; organization: none | none |

ada: statements that should have come back and did, over ten questions: line mode v2 29 of 34; line mode v1 4 of 34; tool mode, all servers 34 of 34; tool mode, the one server of the project 8 of 34; Pi 8 of 34; OpenCode 8 of 34

ben: statements that should have come back and did, over ten questions: line mode v2 19 of 19; line mode v1 4 of 19; tool mode, all servers 19 of 19; tool mode, the one server of the project 6 of 19; Pi 6 of 19
