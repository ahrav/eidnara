# Outside seat h390: how many of the 24 questions each road gives their memory within the first 1, 5, 8, 10 and 32.
def at($k): map(select(. != null and . <= $k)) | length;
def row($name; $ranks): "\($name): @1 \($ranks|at(1)) @5 \($ranks|at(5)) @8 \($ranks|at(8)) @10 \($ranks|at(10)) @32 \($ranks|at(32))";
row("standard plugin opencode limit 10"; .standard.plugin_opencode_10.ranks),
row("standard plugin pi limit 10"; .standard.plugin_pi_10.ranks),
row("standard plugin opencode limit 32"; .standard.plugin_opencode_32.ranks),
row("standard find limit 32"; .standard.find.ranks),
row("standard tool limit 32"; .standard.tool.ranks),
row("ranked plugin opencode limit 10"; .ranked.plugin_opencode_10.ranks),
row("ranked plugin pi limit 10"; .ranked.plugin_pi_10.ranks),
row("ranked plugin opencode limit 32"; .ranked.plugin_opencode_32.ranks),
row("ranked find limit 32"; .ranked.find.ranks),
row("ranked tool limit 32"; .ranked.tool.ranks),
(if .ranked.orders then
  row("ranked find order=matching"; .ranked.orders.matching.find.ranks),
  row("ranked find order=append"; .ranked.orders.append.find.ranks),
  row("ranked find order=any"; .ranked.orders.any.find.ranks),
  (if .ranked.orders.behind then row("ranked find order=behind"; .ranked.orders.behind.find.ranks), row("standard find order=behind"; .standard.orders.behind.find.ranks) else empty end),
  row("standard find order=matching"; .standard.orders.matching.find.ranks),
  row("standard find order=append"; .standard.orders.append.find.ranks),
  row("standard find order=any"; .standard.orders.any.find.ranks)
 else empty end)
