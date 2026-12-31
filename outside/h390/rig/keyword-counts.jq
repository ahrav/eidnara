# Outside seat h390: for each set of keyword queries and each road, how many of the 60 queries gave their memory within
# the first 1, 5, 10 and 32 results, and the mean place of those found.
def at($k): map(select(. != null and . <= $k)) | length;
def mean: map(select(. != null)) | if length == 0 then null else (add / length * 100 | round / 100) end;
def row($name; $ranks): "\($name): @1 \($ranks|at(1)) @5 \($ranks|at(5)) @10 \($ranks|at(10)) @32 \($ranks|at(32)) of \($ranks|length), mean place \($ranks|mean)";
def state($label; $s):
  $s | to_entries[] | select(.key != "projection") | . as $set
  | row("\($label) \($set.key) plugin limit 10 (not_set_up \($set.value.plugin_10.not_set_up))"; $set.value.plugin_10.ranks),
    ($set.value.find | to_entries[] | row("\($label) \($set.key) find \(.key)"; .value.ranks));
state("standard"; .standard), (if .ranked then state("ranked"; .ranked) else empty end)
