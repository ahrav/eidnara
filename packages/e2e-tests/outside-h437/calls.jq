# Of each Eidnara arm of a run: its turns, the calls of the extractor that the gateways forwarded in the arm's life,
# their request bytes, and how many of them ended behind the close of the session that began them.
.heard as $h | .given as $g | (.steps // []) as $s | .arms[] | select(.means=="eidnara") | .age as $age | .waits as $w |
("invented-harness-" + $age + "-eidnara") as $name |
([$s[] | select(.arm == $name)]) as $mine |
(if ($mine | length) > 0 then $mine[0].t0 else $w[0].at_ms - 6000 end) as $z |
(if ($mine | length) > 0 then $mine[-1].t1 else $w[-1].at_ms + 60000 end) as $end |
[$h[] | select(.caller == "memory_capture" and .t0 >= $z and .t0 <= $end)] as $c |
[$mine[] | select(.step == "closeSession") | .t0] as $closes |
[($g.harness // "opencode"), $g.workflow, $g.wait, $g.pace_ms, $g.product_delay_ms, $age, ($w | length), ($c | length), ([$c[].bytes] | add // 0),
 ([$c[] | . as $call | select(any($closes[]; . >= $call.t0 and . < $call.t1))] | length)] | @tsv
