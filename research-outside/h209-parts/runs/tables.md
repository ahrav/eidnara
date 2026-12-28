## Table 1: what the request to the provider holds more than the control's, in bytes of the request body

| kind | harness | laid at turn 4 as | harness alone: turn 4 | turn 20 | with the product: turn 4 | turn 5 | turn 16 | turn 20 | pictures / documents in the request of turn 20, alone and with the product |
|---|---|---|---|---|---|---|---|---|---|
| text | pi | typed sentence (control) | 0 | 0 | 0 | 0 | 0 | 0 | 0/0, 0/0 |
| text | opencode | typed sentence (control) | 0 | 0 | 0 | 0 | 0 | 0 | 0/0, 0/0 |
| img50k | pi | PNG 52,027 B in the user's message | 69,425 | 69,425 | 69,225 | 69,213 | 86,198 | 85,605 | 1/0, 1/0 |
| img50k | opencode | file part image/png, data URL, 52,027 B | 69,425 | 69,425 | 69,281 | 69,269 | 69,658 | 69,065 | 1/0, 1/0 |
| img5m | pi | PNG 5,266,361 B in the user's message | 3,113,487 | 3,113,487 | 3,113,287 | 3,113,487 | 3,130,260 | 3,129,665 | 1/0, 1/0 |
| img5m | opencode | file part image/png, data URL, 5,266,361 B | 3,113,376 | 3,113,376 | 3,113,232 | 3,113,220 | 3,113,610 | 3,113,015 | 1/0, 1/0 |
| toolimg | pi | `read` of a PNG of 52,027 B | 69,766 | 69,767 | 69,566 | 69,554 | 86,829 | 86,238 | 1/0, 1/0 |
| toolimg | opencode | `read` of a PNG of 52,027 B | 69,745 | 69,746 | 69,601 | 69,589 | 70,269 | 69,678 | 1/0, 1/0 |
| pdf | pi | `read` of a PDF of 300,743 B (Pi has no PDF part) | 66,562 | 66,563 | 66,362 | 66,350 | 17,215 | 16,131 | 0/0, 0/0 |
| pdf | opencode | file part application/pdf, data URL, 300,743 B | 401,055 | 401,055 | 400,911 | 400,899 | 401,288 | 400,186 | 0/1, 0/1 |
| toolpdf | pi | `read` of a PDF of 300,743 B | 66,570 | 66,571 | 66,370 | 66,358 | 17,223 | 16,139 | 0/0, 0/0 |
| toolpdf | opencode | `read` of a PDF of 300,743 B | 401,427 | 401,428 | 401,283 | 401,271 | 401,952 | 400,850 | 0/1, 0/1 |
| text5m | pi | a tool's text of 5,242,889 B | 5,299,413 | 5,299,417 | 5,288,337 | 5,288,341 | 5,316,211 | 5,315,144 | 0/0, 0/0 |
| text5m | opencode | a tool's text of 5,242,889 B | 52,307 | 52,308 | 52,163 | 52,151 | 495 | -593 | 0/0, 0/0 |
| b64json | pi | a tool's JSON, 5,243,045 B, 5 MB of base64 in one member | 5,243,298 | 5,243,302 | 5,232,222 | 5,232,226 | 5,260,096 | 5,259,029 | 0/0, 0/0 |
| b64json | opencode | the same | 608 | 609 | 614 | 615 | 79 | -1,009 | 0/0, 0/0 |
| diff | pi | a tool's diff of 10,000 lines, 563,670 B | 573,896 | 573,900 | 562,820 | 562,824 | 590,694 | 589,627 | 0/0, 0/0 |
| diff | opencode | the same | 52,661 | 52,662 | 52,517 | 52,505 | 489 | -599 | 0/0, 0/0 |
| nonutf8 | pi | a tool's text of ISO-8859-1 bytes read as UTF-8 and as Latin-1, 5,001 B | 5,282 | 5,283 | 5,288 | 5,289 | 16,650 | 16,250 | 0/0, 0/0 |
| nonutf8 | opencode | the same | 5,263 | 5,264 | 5,269 | 5,270 | 85 | -332 | 0/0, 0/0 |
| surrogate | pi | a tool's text cut inside an emoji (a lone surrogate), 115 B | 359 | 360 | 159 | 147 | 27,876 | 26,741 | 0/0, 0/0 |
| surrogate | opencode | the same, 118 B | 343 | 344 | 337 | 325 | 11,350 | 10,197 | 0/0, 0/0 |
| nul | pi | a tool's text with 2,007 NUL bytes, 2,139 B | 12,401 | 12,402 | 12,407 | 12,408 | 29,181 | 28,109 | 0/0, 0/0 |
| nul | opencode | the same | 12,382 | 12,383 | 12,388 | 12,389 | 12,623 | 11,533 | 0/0, 0/0 |
| fileref | pi | `read` of a text file of 23,124 B (Pi has no file part) | 23,743 | 23,744 | 23,749 | 23,750 | 17,222 | 16,150 | 0/0, 0/0 |
| fileref | opencode | file part text/plain by `file://` reference, 23,124 B | 25,174 | 25,174 | 25,186 | 25,188 | 25,421 | 24,331 | 0/0, 0/0 |
| fileinline | pi | the file's text in the typed message inside `<file name=…>` | 23,547 | 23,547 | 23,547 | 23,547 | 16,621 | 15,549 | 0/0, 0/0 |
| fileinline | opencode | file part text/plain, data URL | 23,537 | 23,537 | 23,393 | 23,381 | 23,784 | 22,694 | 0/0, 0/0 |
| paste5m | pi | 5,242,889 B of text behind the typed sentence | 5,299,188 | 5,299,191 | 5,288,077 | 5,288,080 | -5,440 | -6,510 | 0/0, 0/0 |
| paste5m | opencode | a second text part of 5,242,889 B | 5,299,199 | 5,299,199 | 5,288,122 | 5,288,124 | 307 | -781 | 0/0, 0/0 |
| parts200 | pi | the text and 199 pictures of 69 B | 28,065 | 28,068 | 28,065 | 28,068 | 44,837 | 43,759 | 199/0, 199/0 |
| parts200 | opencode | 200 text parts | 14,297 | 14,297 | 15,795 | 14,141 | 16,055 | 14,965 | 0/0, 0/0 |
| newkind | pi | an extension's custom message (`customType`) | 187 | 187 | 193 | 194 | 51 | -1,014 | 0/0, 0/0 |
| newkind | opencode | an `agent` part | 121 | 121 | 127 | 128 | 53 | -1,030 | 0/0, 0/0 |
| empty | pi | a tool's result of one empty text | 240 | 241 | 239 | 240 | 58 | 117 | 0/0, 0/0 |
| empty | opencode | an empty text part and a tool's empty result | 215 | 216 | 239 | 241 | 42 | 83 | 0/0, 0/0 |

## Table 2: the fold, capture, memory, source capture and the store

| kind | harness | fold calls (turn) and messages covered | extraction calls, bytes of batch text | memories at the end (those not of the three typed rules) | source capture on: units, bytes, largest; counters | `store.db` / `kernel.sqlite` file bytes more than the control's (capture on; source capture on) |
|---|---|---|---|---|---|---|
| text | pi | 1 (15): 1-18 | 23, 64,053 | none | 40, 65,589, 5,632 | 0 / 0; 0 / 0 |
| text | opencode | 1 (15): 1-14 | 8, 64,051 | none | 40, 65,604, 5,632 | 0 / 0; 0 / 0 |
| img50k | pi | 1 (15): 1-6 | 28, 64,058 | none | 40, 65,007, 5,632 | -16,384 / 0; -122,880 / -4,096 |
| img50k | opencode | 1 (15): 1-6 | 8, 64,055 | none | 40, 65,020, 5,632 | -32,768 / 0; -12,288 / 0 |
| img5m | pi | 1 (15): 1-6 | 36, 64,056 | none | 40, 65,111, 5,632 | -20,480 / 0; -40,960 / -28,672 |
| img5m | opencode | 1 (15): 1-6 | 13, 64,054 | none | 40, 65,017, 5,632 | -20,480 / 0; -4,096 / -4,096 |
| toolimg | pi | 1 (15): 1-7 | 26, 64,060 | none | 40, 65,011, 5,632; adapter_refused=18 | 24,576 / 0; -20,480 / 0 |
| toolimg | opencode | 1 (15): 1-7 | 8, 64,058 | none | 41, 65,048, 5,632 | -4,096 / 0; -4,096 / -16,384 |
| pdf | pi | 1 (15): 1-7 | 26, 64,052 | none | 41, 115,573, 51,150 | 45,056 / 0; 49,152 / -16,384 |
| pdf | opencode | 1 (15): 1-6 | 8, 64,049 | none | 40, 64,418, 5,632 | -32,768 / 0; 4,096 / 0 |
| toolpdf | pi | 1 (15): 1-7 | 29, 64,060 | none | 41, 115,580, 51,150 | 57,344 / 0; 53,248 / -20,480 |
| toolpdf | opencode | 1 (15): 1-7 | 9, 64,058 | none | 41, 64,448, 5,632 | -8,192 / 0; -4,096 / 16,384 |
| text5m | pi | 2 (4,15): 1-7, 6-7 | 35, 64,058 | none | 40, 64,436, 5,632; units_unit_too_large=1 | -61,440 / 0; -86,016 / -24,576 |
| text5m | opencode | 1 (15): 1-7 | 7, 64,056 | none | 41, 115,958, 51,526; refused_queue_full=2 | 45,056 / 0; 73,728 / 32,768 |
| b64json | pi | 2 (4,15): 1-7, 6-7 | 35, 64,060 | none | 40, 64,438, 5,632; units_unit_too_large=1 | -65,536 / 0; -69,632 / -24,576 |
| b64json | opencode | 1 (15): 1-15 | 8, 64,058 | none | 41, 64,818, 5,632; refused_queue_full=2 | 12,288 / 0; 12,288 / 40,960 |
| diff | pi | 2 (4,15): 1-7, 6-7 | 21, 64,054 | none | 40, 64,431, 5,632; units_unit_too_large=1 | -12,288 / 0; -57,344 / -20,480 |
| diff | opencode | 1 (15): 1-7 | 9, 64,052 | none | 41, 115,965, 51,537 | 32,768 / 0; 57,344 / -24,576 |
| nonutf8 | pi | 1 (15): 1-16 | 15, 64,059 | none | 41, 70,105, 5,632; refused_queue_full=1 | 45,056 / 0; 12,288 / 8,192 |
| nonutf8 | opencode | 1 (15): 1-13 | 9, 64,058 | none | 41, 70,103, 5,632 | 8,192 / 0; 24,576 / 20,480 |
| surrogate | pi | 0 (): none | 13, 64,063 | none | 7, 11,680, 5,615 | -241,664 / 0; -229,376 / -614,400 |
| surrogate | opencode | 0 (): none | 6, 64,062 | none | 7, 11,680, 5,615 | -180,224 / 0; -167,936 / -688,128 |
| nul | pi | 1 (15): 1-7 | 14, 64,052 | none | 41, 66,568, 5,632 | 28,672 / 0; 4,096 / -28,672 |
| nul | opencode | 1 (15): 1-7 | 8, 64,050 | none | 41, 66,564, 5,632 | -12,288 / 0; 28,672 / -28,672 |
| fileref | pi | 1 (15): 1-7 | 17, 64,059 | none | 41, 87,560, 23,124 | 53,248 / 0; 8,192 / -24,576 |
| fileref | opencode | 2 (15,20): 1-6, 6-10 | 8, 64,057 | none | 40, 64,432, 5,632 | 16,384 / 0; 32,768 / -8,192 |
| fileinline | pi | 2 (15,15): 1-6, 6-12 | 14, 87,289 | Relayed text: Standing rule 48: Review every zqref migration with the owner of t | 40, 87,666, 23,346 | 24,576 / 0; -8,192 / -4,096 |
| fileinline | opencode | 2 (15,20): 1-6, 6-6 | 8, 64,063 | none | 40, 64,438, 5,632 | 8,192 / 0; 53,248 / -16,384 |
| paste5m | pi | 4 (4,9,12,15): 1-6, 6-6, 7-7, 8-22 | 84, 5,306,951 | User stated: Standing rule 42: Rotate the zqtext archive of the import queue eve | 39, 64,326, 5,632; units_unit_too_large=1 | 6,561,792 / 380,928; 2,490,368 / 323,584 |
| paste5m | opencode | 4 (4,13,15,16): 1-5, 6-6, 7-7, 8-19 | 83, 5,306,951 | User stated: Standing rule 42: Rotate the zqtext archive of the import queue eve | 40, 64,438, 5,632; units_unit_too_large=1 | 5,525,504 / 376,832; 5,124,096 / 331,776 |
| parts200 | pi | 1 (15): 1-6 | 21, 64,061 | none | 40, 64,434, 5,632 | 8,192 / 0; 0 / -4,096 |
| parts200 | opencode | 2 (15,20): 1-6, 6-12 | 10, 76,158 | none | 239, 76,329, 5,632; units_deferred=564 | 503,808 / 0; 507,904 / 2,985,984 |
| newkind | pi | 1 (15): 1-19 | 14, 64,069 | none | 40, 64,450, 5,632; adapter_refused=12 | 49,152 / 0; 12,288 / 0 |
| newkind | opencode | 1 (15): 1-14 | 8, 64,057 | none | 40, 64,436, 5,632 | 0 / 0; 8,192 / 0 |
| empty | pi | 1 (15): 1-20 | 24, 64,056 | none | 41, 65,652, 5,632 | 36,864 / 0; -4,096 / -20,480 |
| empty | opencode | 1 (15): 1-15 | 8, 64,055 | none | 42, 65,648, 5,632 | -4,096 / 0; 4,096 / -4,096 |

## Table 3: the pass that first carries the part, the turn's time, the search, and what the person is told

| kind | harness | passes of turn 4; the largest: decision, elapsed ms, transport ms, bytes moved to the daemon, `invocation_bytes` | turn 4 wall ms: alone, with the product | search of turn 18 | told to the person, or an error |
|---|---|---|---|---|---|
| text | pi | 1; SOFT+, 29.6, 25.3, 15,666, 14,004 | 5, 52 | Found 1 result for "zqtyped": User stated: Standing rule 2: Keep the zqtyped note of kind text beside the part. | nothing |
| text | opencode | 1; SOFT+, 16.9, 7, 18,717, 17,331 | 25, 47 | Found 1 result for "zqtyped": User stated: Standing rule 2: Keep the zqtyped note of kind text beside the part. | nothing |
| img50k | pi | 1; declined:invocation_budget, 27.6, 21.5, 85,092, 83,430 | 51, 90 | Found 1 result for "zqtyped": User stated: Standing rule 2: Keep the zqtyped note of kind img50k beside the part. | nothing |
| img50k | opencode | 1; declined:invocation_budget, 36.4, 20.6, 88,309, 86,923 | 49, 438 | Found 1 result for "zqtyped": User stated: Standing rule 2: Keep the zqtyped note of kind img50k beside the part. | nothing |
| img5m | pi | 1; declined:invocation_budget, 149.4, 106.3, 3,129,322, 3,127,492 | 909, 1091 | Found 1 result for "zqtyped": User stated: Standing rule 2: Keep the zqtyped note of kind img5m beside the part. | nothing |
| img5m | opencode | 1; declined:invocation_budget, 267.5, 208.4, 3,132,261, 3,130,875 | 879, 1377 | Found 1 result for "zqtyped": User stated: Standing rule 2: Keep the zqtyped note of kind img5m beside the part. | nothing |
| toolimg | pi | 2; declined:invocation_budget, 23.8, 18.3, 86,044, 84,348 | 102, 164 | Found 1 result for "zqtyped": User stated: Standing rule 2: Keep the zqtyped note of kind toolimg beside the part. | nothing |
| toolimg | opencode | 2; declined:invocation_budget, 30.9, 17.6, 89,895, 88,514 | 65, 497 | Found 1 result for "zqtyped": User stated: Standing rule 2: Keep the zqtyped note of kind toolimg beside the part. | nothing |
| pdf | pi | 2; declined:invocation_budget, 30.8, 20.9, 149,256, 147,560 | 30, 108 | No results found for "zqpdf" | nothing |
| pdf | opencode | 1; declined:invocation_budget, 346.4, 317.2, 419,933, 418,548 | 44, 416 | No results found for "zqpdf" | nothing |
| toolpdf | pi | 2; declined:invocation_budget, 28.9, 20.1, 149,266, 147,570 | 32, 105 | No results found for "zqpdf" | nothing |
| toolpdf | opencode | 2; declined:invocation_budget, 75.1, 47.1, 421,517, 420,136 | 78, 531 | No results found for "zqpdf" | nothing |
| text5m | pi | 2; SOFT+, 117.8, 918.6, 15,939,916, 5,301,761 | 221, 1453 | No results found for "zqtextmarker" | nothing |
| text5m | opencode | 2; declined:invocation_budget, 38.1, 21.6, 72,299, 70,918 | 78, 140 | No results found for "zqtextmarker" | nothing |
| b64json | pi | 2; SOFT+, 114.4, 1094.1, 15,771,580, 5,245,649 | 250, 1597 | No results found for "zqblobmarker" | nothing |
| b64json | opencode | 2; SOFT+, 41.6, 18.3, 20,600, 19,219 | 73, 142 | No results found for "zqblobmarker" | nothing |
| diff | pi | 2; SOFT+, 37.8, 803.9, 1,763,357, 576,242 | 39, 953 | No results found for "zqdiffmarker" | nothing |
| diff | opencode | 2; declined:invocation_budget, 39.2, 26.4, 72,653, 71,272 | 59, 482 | No results found for "zqdiffmarker" | nothing |
| nonutf8 | pi | 2; SOFT+, 63.7, 59.9, 21,578, 19,879 | 15, 168 | No results found for "zqlatin" | nothing |
| nonutf8 | opencode | 2; SOFT+, 34.6, 19.6, 25,126, 23,745 | 72, 462 | No results found for "zqlatin" | nothing |
| surrogate | pi | 2; SOFT+, 62.3, 58.1, 15,676, 14,014 | 14, 116 | No results found for "zqsurrogate" | Eidnara can take in nothing more of this session, since a message in it holds half of a character, as where a program cut an emoji in two. It gets no … |
| surrogate | opencode | 2; error, 15.9, 0, 0, 18,816 | 50, 108 | No results found for "zqsurrogate" | Eidnara can take in nothing more of this session, since a message in it holds half of a character, as where a program cut an emoji in two. It keeps th… |
| nul | pi | 2; SOFT+, 50.7, 47.2, 28,693, 26,994 | 16, 164 | No results found for "zqnulmarker" | nothing |
| nul | opencode | 2; SOFT+, 45.6, 24.6, 32,245, 30,864 | 73, 468 | No results found for "zqnulmarker" | nothing |
| fileref | pi | 2; SOFT+, 67.8, 64.7, 40,017, 38,321 | 17, 208 | No results found for "zqrefmarker" | nothing |
| fileref | opencode | 1; SOFT+, 40.8, 28.1, 44,484, 43,110 | 37, 92 | No results found for "zqrefmarker" | nothing |
| fileinline | pi | 1; SOFT+, 71.7, 66.4, 39,213, 37,551 | 5, 116 | No results found for "zqrefmarker" | nothing |
| fileinline | opencode | 1; declined:invocation_budget, 54.1, 40.7, 73,621, 72,247 | 27, 121 | No results found for "zqrefmarker" | nothing |
| paste5m | pi | 1; SOFT+, 137.6, 1102.8, 15,937,354, 5,300,954 | 209, 4062 | No results found for "zqtextmarker" | nothing |
| paste5m | opencode | 1; SOFT+, 151.8, 2693.4, 15,945,114, 5,302,084 | 279, 3218 | No results found for "zqtextmarker" | nothing |
| parts200 | pi | 1; SOFT+, 55.6, 44, 43,956, 42,270 | 7487, 7326 | No results found for "zqpart" | nothing |
| parts200 | opencode | 1; SOFT+, 188.1, 167.7, 61,273, 61,385 | 220, 723 | No results found for "zqpart" | nothing |
| newkind | pi | 1; SOFT+, 47.7, 43.2, 15,998, 14,295 | 5, 76 | No results found for "zqcustommarker" | nothing |
| newkind | opencode | 1; SOFT+, 16.8, 7.4, 19,160, 17,780 | 26, 79 | No results found for "zqcustommarker" | nothing |
| empty | pi | 2; SOFT+, 14.5, 11.6, 16,526, 14,827 | 14, 68 | Found 1 result for "zqtyped": User stated: Standing rule 2: Keep the zqtyped note of kind empty beside the part. | nothing |
| empty | opencode | 2; SOFT+, 31.1, 10.7, 20,234, 18,859 | 52, 447 | Found 1 result for "zqtyped": User stated: Standing rule 2: Keep the zqtyped note of kind empty beside the part. | nothing |
