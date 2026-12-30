# One table row a road: the counts of what each of ben's sinks holds of the marker $m, then the stored rows that hold it.
def short: {"Absent":"A","AppliesToHer":"H","WrittenByHer":"W","Own":"O","Others":"X","Unnamed":"U"};
def cell($c): ($c // {}) | to_entries | map("\(short[.key])\(.value)") | join(" ");
def stored: .rows | to_entries | map(select(.key|startswith($word)) | select(.key|test("user-statements")|not)
  | (.key | capture("lineage=(?<l>\\S+) writer=(?<w>\\S+) readers=(?<r>.*) author=(?<a>\\S+) applies_to=(?<t>\\S+)")) as $k
  | "\(if $k.l=="eidnara_memory" then "note" else "statement" end): \($k.r | sub(" in the project";"") | sub("everyone";"all")), \($k.a), \($k.t)") | unique | join("; ");
. as $r
| "| \($r.road) | \(cell($r[$m]["\($who) | the block"])) | \(cell($r[$m]["\($who) | the automatic page"])) | \(cell($r[$m]["\($who) | the search and list page"])) | \(cell($r[$m]["\($who) | the automatic search page"])) | \(cell($r[$m]["\($who) | a matching page"])) | \(cell($r[$m]["\($who) | listed to the extractor"])) | \(stored) |"
