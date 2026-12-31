# The compact table of seat h429, over the cells given with --slurp: one line for each step, reader and door and each
# set of ids that were answered alike. "stands" counts the answers that hold the value of the rule that stands at
# that step (zq17 in steps 1, 2 and 10 to 12, kw83 in 3 and 4, pm29 in 5 to 9).
def standing: {"1":"zq17","2":"zq17","3":"kw83","4":"kw83","5":"pm29","6":"pm29","7":"pm29","8":"pm29","9":"pm29","10":"zq17","11":"zq17","12":"zq17","13":"zq17"};
def kind:
  if contains("\\\"memories\\\":[]") then "get: no memory, the word named as missing"
  elif contains("\\\"memories\\\":[{") then (if contains("is an earlier version of") then "get: the newest version, and the sentence on the earlier id" else "get: the memory" end)
  elif contains("No results found") then "search: no result"
  elif contains("Found 1 result") then (if contains("is an earlier version of") then "search: the newest version, and the sentence on the earlier id" else "search: the memory" end)
  elif test("invalid:not_found") then "refused, not_found"
  elif test("No memory of") then "no memory has it"
  elif test("has no memory to list") then "no memory to list"
  elif test("Invalid Arguments") then "usage"
  elif test("needs no mark") then "replaced, needs no mark"
  elif test("is an earlier version of") then "earlier version, answer for the newest"
  elif test("Confirmation Needed|^confirm: ") then "asks to confirm"
  elif test("Unchanged") then "unchanged"
  elif test(": Applied") then "applied"
  elif test("\"outcome\":\"content\"") then (if test("\"label\"") then "content, labelled outdated" else "content" end)
  elif test("\"outcome\":\"changed\"") then "changed, with key and revision"
  elif test("\"outcome\":\"missing\"") then "missing"
  elif test("\"results\":\\[\\]") then "no result"
  elif test("\"results\":\\[") then (if test("\"label\"") then "one result, labelled outdated" else "one result" end)
  elif test("\"status\":0") then "status 0, a result"
  elif test("\"status\":1") then "status 1"
  elif test("SIGKILL") then "stopped half way"
  elif test("page 1 of|1 of 1 memory") then "the row"
  elif test("Source, as the stored line") then "the row and its source"
  else "other" end;
[ .[] | .asked[] | . + {n: (.step | split(" ")[0]), r2: (if (.reader == "Pi" or .reader == "OpenCode") and ((.step | split(" ")[0]) as $n | $n != "8" and $n != "12") and (.door | test("--yes") | not) then "Pi, OpenCode" else .reader end)} ]
| group_by([(.n | tonumber), .r2, .door, .handed])
| map({ n: .[0].n, r2: .[0].r2, door: .[0].door, handed: .[0].handed, asked: length,
        stands: (map(. as $e | select($e.answer | contains(standing[$e.n]))) | length),
        kinds: (map(.answer | kind) | group_by(.) | map("\(.[0]) \(length)") | join("; ")) })
| group_by([(.n | tonumber), .r2, .door, .kinds, (.stands == .asked)])
| map({ n: .[0].n, r2: .[0].r2, door: .[0].door, handed: (map(.handed) | join(", ")), asked: (map(.asked) | add), stands: (map(.stands) | add), kinds: .[0].kinds, sets: length })
| .[] | "| \(.n) | \(.r2) | \(.door) | \(.handed) | \(.stands)/\(.asked) | \(if .sets > 1 then "each: " else "" end)\(.kinds) |"
