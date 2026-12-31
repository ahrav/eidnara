# Outside seat h467: one table row a form from the walk's tab-separated record (Pi).
# Usage: awk -F'\t' -f table.awk walk-part*.md.tsv
function start(s) {
    if (s ~ /Unknown Eidnara configuration key/) { match(s, /key "[^"]*"/); return "off: unknown " substr(s, RSTART, RLENGTH) }
    if (s ~ /is written as a token/) return "off: \"is written as a token that Eidnara does not replace\""
    if (s ~ /cannot be read as a name/) return "off: the one sentence"
    if (s ~ /Ignoring principal from project config/) return "warning: \"Ignoring principal from project config ... No name is in force\""
    if (s ~ /that file is not read/) return "warning: \"<file> writes a \\\"principal\\\", and that file is not read\""
    if (s ~ /^\(nothing\)/) return "nothing"
    return substr(s, 1, 60)
}
function status(s) {
    if (s ~ /Name:/) { sub(/^.*Name:/, "Name:", s); sub(/ \(from .*$/, "", s); sub(/ \/ .*$/, "", s); return "`" s "`" }
    return "no answer (Eidnara is off)"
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
    if (s ~ /WARN \[project config\] Ignoring principal/) return "WARN: the project's key is ignored" name
    if (s ~ /stands more than once/) return "WARN: the key stands more than once" name
    if (s ~ /that file is not read/) return "WARN: the unread file" name
    if (FORM_OFF) return "FAIL with the refusal's sentence"
    return FORM_OFF ? "FAIL with the refusal's sentence" : (name == "" ? "no line on a name" : substr(name, 3))
}
$1 != "form" && NF >= 9 {
    FORM_OFF = ($2 ~ /Eidnara is off/)
    printf "| `%s` | %s | %s | %s | %s | %s | %s |\n", $1, start($2), status($3), $8, block($9), block($10), doctor($7)
}
