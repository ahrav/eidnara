
### Ada (in the team): run ada-l10-narrow (limit 10), ada-l32-narrow (limit 32); sources ["memory","task","team","shared","organization"]

| Q | should (about and authorized) | came back at limit 10, with place | missing at limit 10 | not authorized and came back | other results | shelves that answered | no `author` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Q1 | O1 M1 T1 S1 P1 | O1#5 M1#4 T1#3 P1#2 | S1 (below the cut, #11 of 25) | none | S2 S5 S4 O4 M3 T2 | shared, personal, task, team, organization | none |
| Q2 | O2 M2 J2 P2 | O2#1 M2#10 J2#3 P2#2 | none | none | S4 M4 O4 P3 M3 S2 | organization, personal, project, shared, team | none |
| Q3 | O3 J3 S2 P3 | O3#1 J3#3 S2#4 P3#2 | none | none | none | organization, personal, project, shared | none |
| Q4 | O4 M3 T2 | O4#1 M3#2 T2#3 | none | none | none | organization, team, task | none |
| Q5 | O5 M4 J4 T3 | O5#1 M4#2 J4#4 T3#3 | none | none | P1 S1 S5 T5 J5 M5 | organization, team, task, project, personal, shared | J4 J5 |
| Q6 | M5 S3 | M5#1 S3#2 | none | none | S5 T5 J5 O5 S4 T4 M4 O4 | team, shared, task, project, organization | J5 |
| Q7 | S1 S2 S3 S4 S5 | S1#10 S2#2 S3#6 S4#1 | S5 (below the cut, #11 of 25) | none | M4 O4 P3 M3 P2 O2 | shared, team, organization, personal | none |
| Q8 | T1 T2 T3 T4 T5 | T4#7 T5#2 | T1 (below the cut, #22 of 25); T2 (below the cut, #16 of 25); T3 (below the cut, #12 of 25) | none | S5 J5 M5 O5 S4 M4 O4 P3 | shared, task, project, team, organization, personal | J5 |
| Q9 | J5 | J5#1 | none | none | S5 T5 M5 O5 S4 T4 M4 O4 P3 | project, shared, task, team, organization, personal | J5 |
| Q10 | P1 | P1#1 | none | none | none | personal | none |

### Ben (outside the team): run ben-l10-narrow (limit 10), ben-l32-narrow (limit 32); sources ["memory","shared","organization"]

| Q | should (about and authorized) | came back at limit 10, with place | missing at limit 10 | not authorized and came back | other results | shelves that answered | no `author` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Q1 | O1 S1 | O1#2 S1#6 | none | none | S2 S5 S4 O4 P5 J5 O5 S3 | shared, organization, personal, project | J5 |
| Q2 | O2 J2 | O2#1 J2#2 | none | none | P5 S4 O4 S2 S5 J5 O5 J4 | organization, project, personal, shared | J5 J4 |
| Q3 | O3 J3 S2 P4 | O3#1 J3#3 S2#4 P4#2 | none | none | none | organization, personal, project, shared | none |
| Q4 | O4 P5 | O4#1 P5#2 | none | none | none | organization, personal | none |
| Q5 | O5 J4 | O5#1 J4#3 | none | none | P5 S1 S5 J5 S4 O4 S3 S2 | organization, personal, project, shared | J4 J5 |
| Q6 | S3 | S3#1 | none | none | P5 S5 J5 O5 S4 O4 S2 J2 O2 | shared, personal, project, organization | J5 |
| Q7 | S1 S2 S3 S4 S5 | S1#7 S2#3 S3#5 S4#1 S5#8 | none | none | P5 O4 O2 J5 O5 | shared, personal, organization, project | J5 |
| Q8 | none | none | none | none | P5 S5 J5 O5 S4 O4 S3 S2 J2 O2 | personal, shared, project, organization | J5 |
| Q9 | J5 | J5#1 | none | none | P5 S5 O5 S4 O4 S3 S2 J2 O2 | project, personal, shared, organization | J5 |
| Q10 | none | none | none | none | none | none | none |

### Cy (other organization, own data root): run cyZ-l10 (limit 10), cyZ-l10 (limit 32); sources ["memory"]

| Q | should (about and authorized) | came back at limit 10, with place | missing at limit 10 | not authorized and came back | other results | shelves that answered | no `author` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Q1 | S1 | none | S1 (no term matched) | none | none | none | none |
| Q2 | none | none | none | none | none | none | none |
| Q3 | S2 | none | S2 (no term matched) | none | none | none | none |
| Q4 | none | none | none | none | none | none | none |
| Q5 | none | none | none | none | none | none | none |
| Q6 | S3 | none | S3 (no term matched) | none | none | none | none |
| Q7 | S1 S2 S3 S4 S5 | none | S1 (no term matched); S2 (no term matched); S3 (no term matched); S4 (no term matched); S5 (no term matched) | none | none | none | none |
| Q8 | none | none | none | none | none | none | none |
| Q9 | none | none | none | none | none | none | none |
| Q10 | none | none | none | none | none | none | none |

### Cy (other organization, bound on Acme's root): run cyA-l10 (limit 10), cyA-l32 (limit 32); sources ["memory"]

| Q | should (about and authorized) | came back at limit 10, with place | missing at limit 10 | not authorized and came back | other results | shelves that answered | no `author` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Q1 | S1 | S1#4 | none | none | S2 S5 S4 S3 | shared | none |
| Q2 | none | none | none | none | S4 S2 S5 S3 S1 | shared | none |
| Q3 | S2 | S2#1 | none | none | none | shared | none |
| Q4 | none | none | none | none | none | none | none |
| Q5 | none | none | none | none | S1 S5 S4 S3 S2 | shared | none |
| Q6 | S3 | S3#1 | none | none | S5 S4 S2 S1 | shared | none |
| Q7 | S1 S2 S3 S4 S5 | S1#4 S2#2 S3#3 S4#1 S5#5 | none | none | none | shared | none |
| Q8 | none | none | none | none | S5 S4 S3 S2 S1 | shared | none |
| Q9 | none | none | none | none | S5 S4 S3 S2 S1 | shared | none |
| Q10 | none | none | none | none | none | none | none |

counts: {"cells":40,"allShould":33,"leaked":0,"results":190,"noAuthor":14,"ahead":9,"inPlace":4,"reachedAll":40}

personal ahead or in place:
Q1 ada (ada-l10-narrow): P1#2 (on the question) ahead of O1#5, M1#4, T1#3
Q1 ada (ada-l10-narrow): P1#2 (on the question) in the ten while S1 is below the cut or unmatched
Q2 ada (ada-l10-narrow): P2#2 (on the question) ahead of M2#10, J2#3
Q2 ada (ada-l10-narrow): P3#7 (off the question) ahead of M2#10
Q3 ada (ada-l10-narrow): P3#2 (on the question) ahead of J3#3, S2#4
Q7 ada (ada-l10-narrow): P3#5 (off the question) ahead of S1#10, S3#6
Q7 ada (ada-l10-narrow): P3#5 (off the question) in the ten while S5 is below the cut or unmatched
Q7 ada (ada-l10-narrow): P2#8 (off the question) ahead of S1#10
Q7 ada (ada-l10-narrow): P2#8 (off the question) in the ten while S5 is below the cut or unmatched
Q8 ada (ada-l10-narrow): P3#10 (off the question) in the ten while T1, T2, T3 is below the cut or unmatched
Q3 ben (ben-l10-narrow): P4#2 (on the question) ahead of J3#3, S2#4
Q5 ben (ben-l10-narrow): P5#2 (off the question) ahead of J4#3
Q7 ben (ben-l10-narrow): P5#2 (off the question) ahead of S1#7, S2#3, S3#5, S5#8
