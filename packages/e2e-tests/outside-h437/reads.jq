# Of each Eidnara arm of a run: its turns, the extractor's calls in its life and their bytes, and how many of the
# user's messages those calls read once, twice and more often (a message is told by a digest of its text).
.heard as $h | .given as $g | (.steps // []) as $s | .arms[] | select(.means=="eidnara") | .age as $age | .waits as $w |
("invented-harness-" + $age + "-eidnara") as $name |
([$s[] | select(.arm == $name)]) as $mine | $mine[0].t0 as $z | $mine[-1].t1 as $end |
[$h[] | select(.caller == "memory_capture" and .t0 >= $z and .t0 <= $end)] as $c |
([$c[].reads // [] | .[]] | group_by(.) | map(length)) as $times |
[($g.harness // "opencode"), $g.wait, $g.pace_ms, $g.product_delay_ms, $age, ($w | length), ($c | length), ([$c[].bytes] | add),
 ($times | length), ([$times[] | select(. == 1)] | length), ([$times[] | select(. == 2)] | length), ([$times[] | select(. > 2)] | length), ($times | max),
 ($times | add)] | @tsv
