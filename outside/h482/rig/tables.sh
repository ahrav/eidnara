#!/bin/bash
# tables.sh: the six table requests of the seat h482 from the logs, into t/table-<n>.md.
S=/data/tsw/tmp/h482.IDlIqV; cd $S
for p in "W1 walk" "W2 walk2" "W3 walk3" "W4 walk4" "W5 walk5" "RP replay-r1" "BT both-tip" "BP both-prototype" "R2 replay2"; do set -- $p; rig/table.sh $1 out/$2.log > t/tab-$(echo $1 | tr A-Z a-z).txt; done
for f in w1 wd w2 w2h replay-r1; do rig/looks.sh out/looks-$f.log > t/looks-$f.txt; done
n() { grep -c '^[A-Z][A-Z0-9]-R' t/tab-$1.txt; }
head1() { printf 'OUTSIDE use: both-sides table, part %s of 6: %s\n\n## What I need\n\nNothing. This is an outside seat\x27s result table for the lead, in six parts; the findings are requests of their own.%s\n\n## What I have\n\n' "$1" "$2" "$3"; }
R1=" Part 1 says how to read a record and what the short names stand for."
{ head1 1 "the first walk (roots a to b, c, d), $(n w1) records" ""; cat rig/table-1-head.txt; cat t/tab-w1.txt; printf '```\n'; } > t/table-1.md
{ head1 2 "the second walk (roots f to e and h) and the prototype's case, $(( $(n w2) + $(n bt) + $(n bp) )) records" "$R1"; cat rig/table-2-head.txt; cat t/tab-w2.txt; cat rig/table-3-end.txt; cat t/tab-bt.txt; cat t/tab-bp.txt; printf '```\n'; } > t/table-2.md
{ head1 3 "roots d to i (a later file, damaged files, folders, the way back to a root that kept its memory) and roots g and m, $(( $(n w4) + $(n w3) )) records" "$R1"; cat rig/table-3-head.txt; cat t/tab-w4.txt; printf '```\n\n'; sed -n '3,$p' rig/table-4-head.txt; cat t/tab-w3.txt; printf '```\n'; } > t/table-3.md
{ head1 4 "a workspace of 300, an interrupt, odd texts, masked values, a writer whom no line counts, $(n w5) records" "$R1"; cat rig/table-4w5-head.txt; cat t/tab-w5.txt; printf '```\n'; } > t/table-4.md
{ head1 5 "the second pass on roots that no line was typed under (j to k and l, u to v), $(( $(n rp) + $(n r2) )) records" "$R1"; printf 'Seat h482 (use, usability), the build and the form of a record as in part 1.\n\n'; sed -n '3,$p' rig/table-4-mid.txt; cat t/tab-rp.txt; cat rig/table-5r2-mid.txt; cat t/tab-r2.txt; printf '```\n'; } > t/table-5.md
{ head1 6 "the neighbours at $(cat t/looks-*.txt | grep -c '^[0-9][0-9]:') looks: rows and answers equal around every act typed right" "$R1"; cat rig/table-5-head.txt; cat t/looks-w1.txt; printf '```\n\n### `looks-wd.log`: roots a and d\n\n```\n'; cat t/looks-wd.txt; printf '```\n\n### `looks-w2.log`: roots f and e\n\n```\n'; cat t/looks-w2.txt; printf '```\n\n### `looks-w2h.log`: roots f and h\n\n```\n'; cat t/looks-w2h.txt; printf '```\n\n### `looks-replay-r1.log`: roots j and k\n\n```\n'; cat t/looks-replay-r1.txt; printf '```\n'; } > t/table-6.md
wc -c t/table-[1-6].md
echo "records: $(( $(n w1) + $(n w2) + $(n bt) + $(n bp) + $(n w4) + $(n w5) + $(n w3) + $(n rp) + $(n r2) ))"
