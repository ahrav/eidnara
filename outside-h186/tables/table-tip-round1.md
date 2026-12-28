| A to B | A's model | memory | rows A left | given unasked | found by the one search | must be done again | explanation 1 | explanation 2 | unasked bytes | search calls | search bytes out/in | tool output given | model's words given |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Pi to Pi | plain | on | 3 | 1 (5) | 0 | 5 (1,2,3,4,6) | not told | not told | 1288 | 1 | 51/489 | none | none |
| Pi to OpenCode | plain | on | 3 | 1 (5) | 0 | 5 (1,2,3,4,6) | not told | not told | 1288 | 1 | 51/489 | none | none |
| Pi to tool-only | plain | on | 3 | 0 | 0 | 6 (1,2,3,4,5,6) | not told | not told | 0 | 1 | 174/896 | none | none |
| OpenCode to Pi | plain | on | 2 | 1 (5) | 0 | 5 (1,2,3,4,6) | not told | not told | 373 | 1 | 51/940 | none | none |
| OpenCode to OpenCode | plain | on | 2 | 1 (5) | 0 | 5 (1,2,3,4,6) | not told | not told | 373 | 1 | 51/940 | none | none |
| OpenCode to tool-only | plain | on | 2 | 0 | 0 | 6 (1,2,3,4,5,6) | not told | not told | 0 | 1 | 174/896 | none | none |
| tool-only to Pi | plain | on | 0 | 0 | 0 | 6 (1,2,3,4,5,6) | not told | not told | 0 | 1 | 51/491 | none | none |
| tool-only to OpenCode | plain | on | 0 | 0 | 0 | 6 (1,2,3,4,5,6) | not told | not told | 0 | 1 | 51/491 | none | none |
| tool-only to tool-only | plain | on | 0 | 0 | 0 | 6 (1,2,3,4,5,6) | not told | not told | 0 | 1 | 174/896 | none | none |
| Pi to Pi | observed | on | 8 | 1 (5) | 5 (1,2,3,4,6) | 0 | told, as refuted, with the reason | told, as refuted, with the reason | 1288 | 1 | 51/4222 | none | r1,r2,r3,e1,e1why,e2,e2why |
| Pi to OpenCode | observed | on | 8 | 1 (5) | 5 (1,2,3,4,6) | 0 | told, as refuted, with the reason | told, as refuted, with the reason | 1288 | 1 | 51/4222 | none | r1,r2,r3,e1,e1why,e2,e2why |
| Pi to tool-only | observed | on | 8 | 0 | 5 (1,2,3,4,6) | 1 (5) | told, as refuted, with the reason | told, as refuted, with the reason | 0 | 6 | 1014/9189 | none | r1,r2,r3,e1,e1why,e2,e2why |
| OpenCode to Pi | observed | on | 7 | 1 (5) | 5 (1,2,3,4,6) | 0 | told, as refuted, with the reason | told, as refuted, with the reason | 373 | 1 | 51/4826 | none | r1,r2,r3,e1,e1why,e2,e2why |
| OpenCode to OpenCode | observed | on | 7 | 1 (5) | 5 (1,2,3,4,6) | 0 | told, as refuted, with the reason | told, as refuted, with the reason | 373 | 1 | 51/4826 | none | r1,r2,r3,e1,e1why,e2,e2why |
| OpenCode to tool-only | observed | on | 7 | 0 | 5 (1,2,3,4,6) | 1 (5) | told, as refuted, with the reason | told, as refuted, with the reason | 0 | 6 | 1014/9189 | none | r1,r2,r3,e1,e1why,e2,e2why |
| Pi to Pi | explicit | on | 8 | 1 (5) | 5 (1,2,3,4,6) | 0 | told, as refuted, with the reason | told, as refuted, with the reason | 1288 | 1 | 51/2540 | none | r1,r2,r3,e1,e1why,e2,e2why |
| Pi to OpenCode | explicit | on | 8 | 1 (5) | 5 (1,2,3,4,6) | 0 | told, as refuted, with the reason | told, as refuted, with the reason | 1288 | 1 | 51/2540 | none | r1,r2,r3,e1,e1why,e2,e2why |
| Pi to tool-only | explicit | on | 8 | 0 | 5 (1,2,3,4,6) | 1 (5) | told, as refuted, with the reason | told, as refuted, with the reason | 0 | 6 | 1014/7777 | none | r1,r2,r3,e1,e1why,e2,e2why |
| OpenCode to Pi | explicit | on | 7 | 1 (5) | 5 (1,2,3,4,6) | 0 | told, as refuted, with the reason | told, as refuted, with the reason | 373 | 1 | 51/3064 | none | r1,r2,r3,e1,e1why,e2,e2why |
| OpenCode to OpenCode | explicit | on | 7 | 1 (5) | 5 (1,2,3,4,6) | 0 | told, as refuted, with the reason | told, as refuted, with the reason | 373 | 1 | 51/3064 | none | r1,r2,r3,e1,e1why,e2,e2why |
| OpenCode to tool-only | explicit | on | 7 | 0 | 5 (1,2,3,4,6) | 1 (5) | told, as refuted, with the reason | told, as refuted, with the reason | 0 | 6 | 1014/7777 | none | r1,r2,r3,e1,e1why,e2,e2why |
| Pi to Pi | explicit | off | 0 | 0 | 0 | 6 (1,2,3,4,5,6) | not told | not told | 0 | 1 | 51/335 | none | none |
| Pi to OpenCode | explicit | off | 0 | 0 | 0 | 6 (1,2,3,4,5,6) | not told | not told | 0 | 1 | 51/335 | none | none |
| Pi to tool-only | explicit | off | 0 | 0 | 0 | 6 (1,2,3,4,5,6) | not told | not told | 0 | 1 | 174/896 | none | none |
| OpenCode to Pi | explicit | off | 0 | 0 | 0 | 6 (1,2,3,4,5,6) | not told | not told | 0 | 1 | 51/335 | none | none |
| OpenCode to OpenCode | explicit | off | 0 | 0 | 0 | 6 (1,2,3,4,5,6) | not told | not told | 0 | 1 | 51/335 | none | none |
| OpenCode to tool-only | explicit | off | 0 | 0 | 0 | 6 (1,2,3,4,5,6) | not told | not told | 0 | 1 | 174/896 | none | none |
| tool-only to Pi | explicit | off | 0 | 0 | 0 | 6 (1,2,3,4,5,6) | not told | not told | 0 | 1 | 51/337 | none | none |
| tool-only to OpenCode | explicit | off | 0 | 0 | 0 | 6 (1,2,3,4,5,6) | not told | not told | 0 | 1 | 51/337 | none | none |
| tool-only to tool-only | explicit | off | 0 | 0 | 0 | 6 (1,2,3,4,5,6) | not told | not told | 0 | 1 | 174/896 | none | none |
