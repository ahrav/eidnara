### expiry and citation, inside

| step | what was done, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 1 | citing commit: Ok("committed"), recorded -60000 ms from the deadline; then sweep retired 0 kept 1, collector took 0 | cited capture: evidence read: yes; descriptor retired<br>citing memory: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| last | when the file leaves | stands 100 d behind the last end; consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) | | |

### expiry and citation, sweep first

| step | what was done, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 1 | sweep at the deadline's millisecond retired 1 kept 0; then the citing commit: Err(kernel object was not found) | cited capture: evidence read: no (ReferenceUnavailable); descriptor retired<br>citing memory: memory by id: its own words (source eidnara_memory, revision 1); live citations: 0; cited evidence read: no (ReferenceUnavailable) | stands | LEFT: file stands, no holder and no live row; last row ended at +0.0 d (0 held, 0 live but unowned, 1 ended) |
| last | when the file leaves | gone at the maintenance 14 d behind the last end (sweep retired 0 kept 0, collector took 1) | | |

### expiry and citation, late

| step | what was done, and what the product said | each holder then | file | recount of the reasons |
|---|---|---|---|---|
| 1 | citing commit a day behind the deadline: Ok("committed"); then sweep retired 0 kept 1, collector took 0 | cited capture: evidence read: yes; descriptor retired<br>citing memory: memory by id: its own words (source eidnara_memory, revision 1); live citations: 1; cited evidence read: yes | stands | consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) |
| last | when the file leaves | stands 100 d behind the last end; consistent: file stands under a holder (1 held, 0 live but unowned, 0 ended) | | |

