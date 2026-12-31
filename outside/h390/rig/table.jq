# Outside seat h390: the table of question by road from three runs' reports (tip-1, tip-2, proto-1).
def r: if . == null then "-" else tostring end;
. as [$a, $b, $c]
| [range(0; 24)]
| map(
    [ (.+1 | tostring),
      ($a.standard.plugin_opencode_10.ranks[.] | r),
      ($a.standard.plugin_pi_10.ranks[.] | r),
      ($a.standard.plugin_opencode_32.ranks[.] | r),
      ($a.standard.find.ranks[.] | r),
      ($a.standard.tool.ranks[.] | r),
      ([$a.ranked.plugin_opencode_10.ranks[.], $b.ranked.plugin_opencode_10.ranks[.], $c.ranked.plugin_opencode_10.ranks[.]] | map(r) | join("/")),
      ([$a.ranked.plugin_opencode_32.ranks[.], $b.ranked.plugin_opencode_32.ranks[.], $c.ranked.plugin_opencode_32.ranks[.]] | map(r) | join("/")),
      ($c.ranked.find.ranks[.] | r),
      ($c.ranked.orders.matching.find.ranks[.] | r),
      ($c.ranked.orders.append.find.ranks[.] | r),
      ($c.ranked.orders.any.find.ranks[.] | r),
      ($c.ranked.orders.behind.find.ranks[.] // null | r),
      ($c.ranked.plugin_opencode_10.lanes[.] // "-")
    ] | join(" | ")
  )
| .[]
