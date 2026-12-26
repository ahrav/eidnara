# Prototype: a field's value directly behind the colon, with no blank

`no-blank-on-row9.patch` applies to the branch's sources alone (`git apply`) and holds row 9 of
`prototypes/line-end` with one change more: the lead of `magic-value-field` ends at its colon
(`conservative_overlay.yaml`, and the overlay's digest in `rules.rs`), the form skips the blanks
behind it, and a value with no blank between is read where its text holds a mixed run, at a
line's end and mid-line, and nowhere else. The build before does not read it. The second field
rule (`magic-value-passphrase-field`), the overlay's table and the recorded digests of the tests
are not changed, and the two crates' tests were not run with it.

Census of the generator's grammar, one run a value kind on an x86_64 host, against row 9:

| | row 9 | row 9 with the no-blank form |
| --- | --- | --- |
| value with a run in clear, of 15,228,560 | 10,011,962 | 5,443,384 |
| records broken, of 15,247,950 | 0 | 0 |
| outputs that differ from row 9: separator `:` | | 4,568,587 |
| outputs that differ from row 9: separator `: ` | | 0 |
| outputs that differ for a chosen value | | 0 |

On the branch without the line-end row the same form breaks 1,349,672 records (722,652 without
it): a value with no blank at its line's end takes the record's rest as every other does there.

The ignored test `a_value_with_no_blank_behind_the_colon_is_replaced_and_its_record_stays_whole`
of the generator (35,118 layouts) fails on the branch, where 35,114 values stay in clear, and
passes with the patch; the generator's two other tests pass with it as well.
