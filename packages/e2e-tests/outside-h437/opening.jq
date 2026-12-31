# Of each session of a paced run's Eidnara arms but the first: the time from the end of the session's first turn to
# the start of the first call of the extractor in that session, and from the session's open to that call.
.heard as $h | .given as $g | (.steps // []) as $s | .arms[] | select(.means=="eidnara") | .age as $age | .waits as $w |
("invented-harness-" + $age + "-eidnara") as $name |
[$s[] | select(.arm == $name and .step == "openSession")] as $opens |
[$s[] | select(.arm == $name and .step == "closeSession")] as $closes |
range(1; $opens | length) as $i |
$opens[$i].t1 as $o | ([$closes[] | select(.t0 > $o) | .t0] | first) as $c |
([$w[] | select(.at_ms >= $o and .at_ms < $c)] | first) as $first |
([$h[] | select(.caller == "memory_capture" and .t0 >= $o and .t0 < $c)] | first) as $call |
select($first != null and $call != null) |
[($g.harness // "opencode"), $g.pace_ms, $g.product_delay_ms, $age, $i, ($call.t0 - ($first.at_ms + $first.prompt_ms) | floor), ($call.t0 - $o | floor), ($first.at_ms - $o | floor)] | @tsv
