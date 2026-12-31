# For a waited run: of each turn of an Eidnara arm, the time from the turn's end to the end of the first capture call behind it.
.heard as $h | .given as $g | .arms[] | select(.means=="eidnara") | .waits as $w |
range(0; $w|length) as $i | $w[$i] as $t |
($t.at_ms + $t.prompt_ms) as $e |
(if $i+1 < ($w|length) then $w[$i+1].at_ms else $e + 60000 end) as $next |
[$h[] | select(.caller=="memory_capture" and .t0 >= $t.at_ms and .t0 < $next)] as $c |
select(($c|length) > 0) |
[($g.harness // "opencode"), (if ($t.turn | endswith(":0")) then "first" else "later" end), ($c[0].t0 - $e | floor), ($c[0].t1 - $e | floor), $t.wait_ms] | @tsv
