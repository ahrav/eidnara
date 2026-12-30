# One line a road and reader: for each sink the counts of what it holds of the marker named by $m.
# A absent, H says that it applies to her, W names her as its writer and nobody it applies to,
# O marked as the reader's own, X names another person, U names nobody.
def short: {"Absent":"A","AppliesToHer":"H","WrittenByHer":"W","Own":"O","Others":"X","Unnamed":"U"};
def cell($c): ($c // {}) | to_entries | map("\(short[.key])\(.value)") | join(" ");
. as $r
| $readers[] as $who
| [ $r.road, $who,
    cell($r[$m]["\($who) | the block"]),
    cell($r[$m]["\($who) | the automatic page"]),
    cell($r[$m]["\($who) | the search and list page"]),
    cell($r[$m]["\($who) | the automatic search page"]),
    cell($r[$m]["\($who) | a matching page"]),
    cell($r[$m]["\($who) | listed to the extractor"]) ]
| join(" | ")
