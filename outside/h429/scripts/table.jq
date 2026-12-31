# The table of seat h429: one line a step, reader, door and id handed in, over the cells given with --slurp.
# Columns: cells; in how many the answer holds the value of the rule that stands at that step ("stands");
# in how many it names the id that the harnesses list at that step ("newest id"); the kind of the answer in the first cell.
def standing: {"1":"zq17","2":"zq17","3":"kw83","4":"kw83","5":"pm29","6":"pm29","7":"pm29","8":"pm29","9":"pm29","10":"zq17","11":"zq17","12":"zq17","13":"zq17"};
def kind:
  if contains("\\\"memories\\\":[]") then "get: no memory, the word named as missing"
  elif contains("\\\"memories\\\":[{") then (if contains("is an earlier version of") then "get: the newest version, and the sentence on the earlier id" else "get: the memory" end)
  elif contains("No results found") then "search: no result"
  elif contains("Found 1 result") then (if contains("is an earlier version of") then "search: the newest version, and the sentence on the earlier id" else "search: the memory" end)
  elif test("invalid:not_found") then "refused: not_found"
  elif test("No memory of") then "no memory of the project has it"
  elif test("has no memory to list") then "no memory to list"
  elif test("Invalid Arguments") then "usage"
  elif test("needs no mark") then "replaced, needs no mark"
  elif test("is an earlier version of") then "earlier version: answers for the newest"
  elif test("Confirmation Needed|^confirm: ") then "asks to confirm"
  elif test("Unchanged") then "unchanged"
  elif test(": Applied") then "applied"
  elif test("\"outcome\":\"content\"") then (if test("\"label\"") then "content, labelled" else "content" end)
  elif test("\"outcome\":\"changed\"") then "changed, with the key and the revision"
  elif test("\"outcome\":\"missing\"") then "missing"
  elif test("\"results\":\\[\\]") then "Find: no result"
  elif test("\"results\":\\[") then (if test("\"label\"") then "Find: one result, labelled" else "Find: one result" end)
  elif test("\"status\":0") then "task: status 0, a result"
  elif test("\"status\":1") then "task: status 1"
  elif test("SIGKILL") then "task: half way"
  elif test("page 1 of|1 of 1 memory") then "the list's row"
  elif test("Source, as the stored line") then "the row and its source"
  else "other" end;
[ .[] as $cell | $cell.asked[] | . + {cell: $cell.cell, newest: ($cell.ids.restated // "" | if . == "" then $cell.ids.newest else . end)} ]
| group_by([(.step | split(" ")[0] | tonumber), .reader, .door, .handed, (.revision // -1)])
| map({
    step: (.[0].step | split(" ")[0]), reader: .[0].reader, door: .[0].door, handed: .[0].handed, revision: .[0].revision,
    cells: length,
    stands: (map(. as $e | select($e.answer | contains(standing[$e.step | split(" ")[0]]))) | length),
    kinds: (map(.answer | kind) | group_by(.) | map("\(.[0]) (\(length))") | join("; "))
  })
| .[] | "| \(.step) | \(.reader) | \(.door) | \(.handed)\(if .revision != null then " r=\(.revision)" else "" end) | \(.stands)/\(.cells) | \(.kinds) |"
