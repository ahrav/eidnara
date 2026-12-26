# Prototypes for a field's value at its line's end

Each patch is one row of the table, a whole variant by itself, and applies to
`crates/secret-scanner/src/evaluator.rs` as it stands on this branch (the prototype of the clause
for a value mid-line, commit `ecb846e05`):

```
git apply prototypes/line-end/<row>.patch
cargo test --locked --release -p context-core --test field_form_layouts -- --include-ignored --nocapture
```

The counts are records that are not whole after the redaction, of the 15,247,950 records of the
generator's grammar, for a value with a run of twelve and for a chosen value
(`FIELD_LAYOUTS_VALUE=chosen`). One run a row and value on an x86_64 host; every layout's faults
and output were compared line for line with those of the default branch at `613744667`.

| Row | Rule for a WORD at its line's end | Broken, value with a run | Broken, chosen value | Whole on the default branch, broken here | Tests of the two crates that fail (of 284) |
| --- | --- | --- | --- | --- | --- |
| 1 | the default branch at `613744667`: the WORD whole | 722,652 | 722,652 | | 0 |
| 2 | this branch without a patch: the WORD whole | 722,652 | 722,652 | 0 | 2 |
| 3 | `row3-clause-bare-half.patch`: the mid-line clause's half for a bare WORD | 309,396 | 722,652 | 0 | not run |
| 4 | `row4-clause-both-halves.patch`: both halves of the mid-line clause | 81,192 | 722,652 | 0 | 3 |
| 5 | `row5-gates-text.patch`: the value ends where the text the gates read ends | 91,584 | 91,584 | 10,392 | 10 |
| 6 | `row6-gates-text-and-string-ends.patch`: row 5, and a string's end is read behind three backslashes and before a scalar | 80,560 | 80,560 | 0 | 10 |
| 7 | `row7-section-over-a-string-is-left.patch`: row 6, and a quoted section that holds a member's separator behind a quote of the other kind is left as written | 20,160 | 20,160 | 0 | not run |
| 8 | `row8-quoted-name-opens-no-value.patch`: row 6, and a quote behind the colon opens no value where the same quote stands directly ahead of the field's name | 0 | 0 | 0 | 10 |
| 9 | `row9-quoted-name-before-a-blank-opens-no-value.patch`: row 8, where a blank or the text's end follows that quote | 0 | 0 | 0 | 10 |

Rows 3 and 4 need a run in the value and leave a chosen value's record broken. Row 7 leaves a
quoted value that is itself a serialized record (`password: '{"a":"b"}'`), which the default
branch replaces. Row 8 leaves a value written directly behind a quoted name
(`echo 'password: 'VALUE`), which the default branch replaces, and reads one name only
(`'db password: '` still runs on). Row 9 gives the same output as row 8 on every layout of the
grammar and replaces that value as the default branch does; the name of several words stays.

The ignored test `a_value_that_ends_its_string_is_replaced_and_its_record_stays_whole` of the
generator fails at rows 1 to 5 (at row 4 on the chosen value alone) and passes at rows 6 to 9.
