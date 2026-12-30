# One line a reader and marker kind for a one-store run: entries of each sink, then the counts at four sinks.
def short: {"Absent":"A","AppliesToHer":"H","WrittenByHer":"W","Own":"O","Others":"X","Unnamed":"U"};
def cell($c): ($c // {}) | to_entries | map("\(short[.key])\(.value)") | join(" ");
. as $r
| ["ana","ben","nobody"][] as $who
| ["her marker","the team's marker","her later marker"][] as $m
| select(($r[$m]["\($who) | the block"] // {}) != {"Absent":60} or ($r[$m]["\($who) | the search and list page"] // {}) != {"Absent":60} or ($r[$m]["\($who) | listed to the extractor"] // {}) != {"Absent":60})
| "\($r.road) | \($who) | \($m) | block \(cell($r[$m]["\($who) | the block"])) | page \(cell($r[$m]["\($who) | the search and list page"])) | matching \(cell($r[$m]["\($who) | a matching page"])) | extractor \(cell($r[$m]["\($who) | listed to the extractor"]))"
