# Outside seat h467: one table row a form from the OpenCode walk's tab-separated record.
# Usage: awk -F'\t' -f table-oc.awk walk-a.md.tsv walk-b.md.tsv
function status(s) {
    if (s ~ /Name:/) { sub(/^.*Name:/, "Name:", s); sub(/ \(from .*$/, "", s); return "`" s "`" }
    return "`UnknownError` (the command is not there: Eidnara is off)"
}
function block(s) {
    if (s ~ /^0 \(not opened/) return "0 (not opened)"
    n = s; sub(/ line.*$/, "", n)
    if (s ~ /for this user alone/) return n " line, `(for this user alone)`"
    if (s ~ /User stated/) return n " line, `User stated:`"
    return n " lines"
}
function doctor(s) {
    name = ""
    if (s ~ /Name: none\./) name = "; `Name: none.`"
    else if (match(s, /Name: "[^"]*"/)) name = "; `" substr(s, RSTART, RLENGTH) "`"
    if (s ~ /is written as a token/) return "FAIL: \"is written as a token that Eidnara does not replace\""
    if (s ~ /Could not load Eidnara config: Unknown/) return "FAIL: unknown key"
    if (s ~ /Could not load Eidnara config: The "principal"/) return "FAIL: the one sentence"
    if (s ~ /WARN \[project config\] Ignoring principal/) return "WARN: the project's key is ignored" name
    if (s ~ /that file is not read/) return "WARN: the unread file" name
    return (name == "" ? "no line on a name" : substr(name, 3))
}
$1 != "form" && NF >= 8 {
    printf "| `%s` | %s | %s | %s | %s | %s |\n", $1, ($2 ~ /^\(none\)/ ? "0 toasts" : substr($2, 1, 80)), status($3), $7, block($8), doctor($6)
}
