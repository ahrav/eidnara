# Of each later session of a run's Eidnara arms: the time from the end of the session's open to the first call of the
# extractor in it, and to the start of its first prompt.
.heard as $h | .given as $g | (.steps // []) as $s | .arms[] | select(.means=="eidnara") | .age as $age | .waits as $w |
("invented-harness-" + $age + "-eidnara") as $name |
[$s[] | select(.arm == $name and .step == "openSession")] as $opens |
[$s[] | select(.arm == $name and .step == "closeSession")] as $closes |
range(1; $opens | length) as $i |
$opens[$i].t1 as $o | ([$closes[] | select(.t0 > $o) | .t0] | first) as $c |
([$w[] | select(.at_ms >= $o and .at_ms < $c)] | first) as $first |
([$h[] | select(.caller == "memory_capture" and .t0 >= $o and .t0 < $c)] | first) as $call |
select($first != null and $call != null) |
[($g.harness // "opencode"), $g.open_pause_ms, $g.product_delay_ms, ($call.t0 - $o | floor), ($call.t1 - $o | floor), ($first.at_ms - $o | floor)] | @tsv
