
### One Find against a tournament of small batches (limit 32; 48 memories in the binding, 96 hidden from it)

| records | road | cases | differ | places lacked | places of memory | Finds a case | request bytes a case | reports not complete | ms median | ms longest |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 300 | one Find against the document's order | 24 | 15 | 106 of 675 | 0 | 1.0 | 56515 | 0 | 0.0 | 0.0 |
| 300 | tournament of batches of 100 against one Find | 24 | 4 | 0 of 675 | 0 | 4.0 | 69046 | 0 | 1.5 | 1.8 |
| 300 | one Find against the document's order, beside memory | 24 | 15 | 77 of 680 | 94 | 1.0 | 56524 | 0 | 0.0 | 0.0 |
| 300 | tournament of batches of 100 against one Find, beside memory | 24 | 4 | 0 of 680 | 94 | 4.0 | 69055 | 0 | 2.5 | 3.1 |
| 300 | control: the same Find for the second principal against the first one, beside memory | 24 | 23 | 124 of 680 | 193 | 1.0 | 56524 | 0 | 0.0 | 0.0 |
| 300 | one Find under version 2 against the one under version 1, beside memory | 24 | 0 | 0 of 680 | 94 | 1.0 | 56524 | 0 | 0.0 | 0.0 |
| 300 | tournament of batches of 100 against one Find, under version 2, beside memory | 24 | 4 | 0 of 680 | 94 | 4.0 | 69055 | 0 | 2.5 | 3.2 |
| 1000 | one Find against the document's order | 24 | 21 | 198 of 751 | 0 | 1.0 | 185149 | 0 | 0.0 | 0.0 |
| 1000 | tournament of batches of 100 against one Find | 24 | 19 | 96 of 751 | 0 | 14.3 | 255169 | 0 | 5.8 | 6.8 |
| 1000 | one Find against the document's order, beside memory | 24 | 21 | 167 of 752 | 53 | 1.0 | 185158 | 0 | 0.0 | 0.0 |
| 1000 | tournament of batches of 100 against one Find, beside memory | 24 | 19 | 82 of 752 | 53 | 14.3 | 255178 | 0 | 6.8 | 8.1 |
| 1000 | control: the same Find for the second principal against the first one, beside memory | 24 | 19 | 57 of 752 | 96 | 1.0 | 185158 | 0 | 0.0 | 0.0 |
| 1000 | one Find under version 2 against the one under version 1, beside memory | 24 | 0 | 0 of 752 | 53 | 1.0 | 185158 | 0 | 0.0 | 0.0 |
| 1000 | tournament of batches of 100 against one Find, under version 2, beside memory | 24 | 19 | 82 of 752 | 53 | 14.3 | 255178 | 0 | 6.9 | 8.5 |
