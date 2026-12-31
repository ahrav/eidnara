# Outside seat h390: the comparison's world: how many of the probes each road gave their statement within the first 1,
# 5, 10 and 32 results.
def at($k): map(select(. != null and . <= $k)) | length;
def row($name; $ranks): "\($name): @1 \($ranks|at(1)) @5 \($ranks|at(5)) @10 \($ranks|at(10)) @32 \($ranks|at(32)) of \($ranks|length)";
def state($label; $s):
  row("\($label) plugin limit 10 (not_set_up \($s.plugin_10.not_set_up), fallback \($s.plugin_10.fallback))"; $s.plugin_10.ranks),
  ($s.find | to_entries[] | row("\($label) find \(.key)"; .value.ranks));
"statements \(.statements), probes \(.probes), probes with no statement \(.probes_with_no_statement)",
state("standard"; .standard), state("ranked"; .ranked),
"ranked projection \(.ranked.projection | tostring), statements the dense lane never ranked by their closing words \(.ranked.statements_the_dense_lane_never_ranked_by_their_closing_words)"
