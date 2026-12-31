# A run's eidnara arms as one timeline: steps, turns and the product's calls, in ms from the arm's first step.
.heard as $h | .steps as $s | .arms[] | select(.means=="eidnara") | .age as $age | .waits as $w |
("invented-harness-" + $age + "-eidnara") as $name |
([$s[] | select(.arm == $name)]) as $mine |
($mine[0].t0) as $z | ($mine[-1].t1) as $end |
( [$mine[] | [$age, (.t0 - $z | floor), (.t1 - $z | floor), "step", .step]] +
  [$w[] | [$age, (.at_ms - $z | floor), (.at_ms + .prompt_ms - $z | floor), "turn", (.turn + " " + .kind)]] +
  [$h[] | select(.t0 >= $z and .t0 <= $end and .caller != "main" and .caller != "main_scripted") | [$age, (.t0 - $z | floor), (.t1 - $z | floor), "call", .caller]] )
| sort_by(.[1]) | .[] | @tsv
