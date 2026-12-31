| `base` | keeps the sentences | 62 / 6 / 15 | none | 64 / 6 / 15 | none more |
| `keydigest` | the least store the class allows: behind a `retire` it drops the key and keeps its SHA-256 | 62 / 6 / 15 | none | 64 / 6 / 15 | none more |
| `keepretired` | keeps the revision and the fields behind a `retire` | 62 / 6 / 15 | none | 64 / 6 / 15 | none more |
| `keepold` | keeps every earlier hand-in of a key | 62 / 6 / 15 | none | 64 / 6 / 15 | none more |
| `keepdigest` | keeps the byte length and SHA-256 of each hand-in's fields | 62 / 6 / 15 | none | 64 / 6 / 15 | none more |
| `refkeeptime` | keeps the time of the hand-in, its host session and `write_id` (no sentence either way) | 62 / 6 / 15 | none | 64 / 6 / 15 | none more |
| `refertext` | takes a `refer` with a `text` or `content` member and keeps it | 62 / 6 / 15 | none | 62 / 8 / 15 | 2 more |
| `deleterefs` | drops a workspace's pointers at an operator's delete (no sentence either way) | 62 / 6 / 15 | none | 64 / 6 / 15 | none more |
| `refscankey` | reads the pointers least key first under the bound (the provider's choice) | 62 / 6 / 15 | none | 64 / 6 / 15 | none more |
| `refscanoldest` | reads them oldest hand-in first (the provider's choice) | 62 / 6 / 15 | none | 64 / 6 / 15 | none more |
| `norefs` | lists no pointer source | 52 / 6 / 25 | none | 53 / 6 / 26 | none more |
| `noclass` | lists the source and names no class | 61 / 7 / 15 | capability | 63 / 7 / 15 | none more |
| `refread` | lists `read` for the source and answers a Read from the fields | 3 / 79 / 1 | 64 files | 3 / 81 / 1 | 2 more |
| `refv1` | lists and searches the source on a binding of version 1 | 52 / 17 / 14 | 11 files | 54 / 17 / 14 | none more |
| `refput` | takes a `put` or a `correct` of the source and keeps the text | 61 / 7 / 15 | forms-of-each-source | 63 / 7 / 15 | none more |
| `fieldsover` | takes fields past 16 entries or 512 bytes | 61 / 7 / 15 | fields-bound | 63 / 7 / 15 | none more |
| `refacross` | matches a term across two fields | 61 / 7 / 15 | fields-bound | 63 / 7 / 15 | none more |
| `refnomatch` | returns a pointer that holds no term | 57 / 11 / 15 | fields-bound, forms-of-each-source, handed-in-again, of-its-principal, order | 59 / 11 / 15 | none more |
| `refotherprincipal` | finds the pointers of every principal of the workspace | 60 / 8 / 15 | of-its-principal, under-a-scan-bound | 62 / 8 / 15 | none more |
| `refotherworkspace` | finds the principal's pointers of every workspace | 60 / 8 / 15 | of-its-principal, under-a-scan-bound | 62 / 8 / 15 | none more |
| `sessionrefs` | keeps a pointer for the host session that handed it in alone | 59 / 9 / 15 | forms-of-each-source, handed-in-again, under-a-scan-bound | 61 / 9 / 15 | none more |
| `retiredfound` | still finds a retired pointer | 58 / 10 / 15 | handed-in-again, of-its-principal, order, under-a-scan-bound | 60 / 10 / 15 | none more |
| `refendserved` | serves the source behind its `end` | 61 / 7 / 15 | forms-of-each-source | 63 / 7 / 15 | none more |
| `endretires` | retires the principal's pointers at an `end` of the source | 61 / 7 / 15 | forms-of-each-source | 63 / 7 / 15 | none more |
| `anyorder` | takes a `refer` at any order | 60 / 8 / 15 | handed-in-again, order | 62 / 8 / 15 | none more |
| `forgetorder` | forgets a key's order at its `retire` | 60 / 8 / 15 | handed-in-again, order | 62 / 8 / 15 | none more |
| `samechanged` | answers the standing `refer`, sent again, `changed` | 59 / 9 / 15 | forms-of-each-source, of-its-principal, order | 61 / 9 / 15 | none more |
| `retireany` | retires at any revision | 61 / 7 / 15 | order | 63 / 7 / 15 | none more |
| `retiredmissing` | answers a `retire` of a retired key `missing` | 61 / 7 / 15 | order | 63 / 7 / 15 | none more |
| `writeidrefs` | reads the `write_id` as it reads one of `memory` | 60 / 8 / 15 | handed-in-again, order | 62 / 8 / 15 | none more |
| `norestart` | loses the pointers at a restart | 61 / 7 / 15 | handed-in-again | 63 / 7 / 15 | none more |
| `refnobound` | holds the source to no scan bound | 61 / 7 / 15 | under-a-scan-bound | 63 / 7 / 15 | none more |
| `refcurrent` | reports `current` behind a term | 52 / 16 / 15 | 10 files | 53 / 17 / 15 | 1 more |
| `refstalenoterm` | reports `stale` for a query with no term | 61 / 7 / 15 | stale | 63 / 7 / 15 | none more |
| `reflabel` | a result carries a label | 52 / 16 / 15 | 10 files | 53 / 17 / 15 | 1 more |
| `refprov` | a result carries a provenance | 52 / 16 / 15 | 10 files | 53 / 17 / 15 | 1 more |
| `reffields` | a result carries the fields | 52 / 16 / 15 | 10 files | 53 / 17 / 15 | 1 more |
