# One line a start of one telling: the start's name, its status, its reading, the gateway's outcomes with their causes,
# and whether a line of the log named a data root.
def outcomes: [ .stderr | split("\n")[] | select(startswith("{")) | (try fromjson catch empty)
  | select(.event == "answered") | .outcome + (if .cause then "(" + .cause + ")" else "" end) ] | join(" ");
def root: if (.stderr | test("\"data_root\"")) then "named" else "-" end;
.telling as $t | .starts[] | select(.name | test(", again ") | not)
| [$t, .name, (.status|tostring), .read, outcomes, root] | @tsv
