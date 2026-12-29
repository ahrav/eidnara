#!/bin/bash
# show.sh <table.tsv>...: the tables of analyze.sh, cut to what is B's or could be: for each step the rows that
# changed in the Kernel store and the Memory Store (B, both names, a shared name, no name), the files (B's: changed,
# added, removed, rewritten with equal content; then those under a shared name and under no name), and below the row
# for each store: pages changed (B, both, shared, none) of the pages before, and B's cells (moved, changed, gone, new).
for t in "$@"; do
  awk -F'\t' 'BEGIN { OFS=" | " } {
    split($2, k, ","); split($3, s, ","); split($4, q, ",");
    out = $1 OFS "K " k[2] "/" k[3] "/" k[4] "/" k[5] OFS "M " s[2] "/" s[3] "/" s[4] "/" s[5];
    if (q[1] + q[2] + q[3] + q[4] + q[5] > 0) out = out OFS "S " q[1] "/" q[2] "/" q[3] "/" q[4] "/" q[5];
    out = out OFS "files B " $5 " X " $6 " G " $7;
    for (i = 9; i + 7 <= NF; i += 8) { split($(i + 2), p, ","); out = out OFS $i " " $(i + 1) "p: " p[2] "/" p[3] "/" p[4] "/" p[5] " Bp " $(i + 3) " Bc " $(i + 4) " ABc " $(i + 5) }
    print out }' "$t" | sed 's/ -> /→/'
done
