# Joins the summary rows of the two arms (tip, prototype) into one compact table.
# usage: awk -f compact.awk table-proto.md.rows table-tip.md.rows
function short(s) {
    gsub(/ \(sweep retired [0-9]+ kept [0-9]+(; prototype released [0-9]+ rows, [0-9]+ artifacts gone)?, collector took [0-9]+\)/, "", s)
    gsub(/gone at the maintenance /, "", s)
    gsub(/ behind the last end/, " on", s)
    gsub(/gone with the end itself/, "with the end", s)
    if (s ~ /stands 100 d on; LEFT/) {
        n = s; sub(/^.*\(0 held, /, "", n); sub(/ live but unowned.*$/, "", n)
        s = "stands at 100 d: " n " live row(s) that nothing owns or cites"
    }
    if (s ~ /stands 100 d on; consistent/) { s = "stands at 100 d under a holder" }
    gsub(/ \(source eidnara_memory, revision 1\)/, " (rev 1)", s)
    gsub(/ \(source eidnara_memory, revision 2\)/, " (rev 2)", s)
    gsub(/available, erase pending \(claim_artifacts\); repeated: available, erase done/, "erase pending (claim_artifacts), repeated: done", s)
    gsub(/available, erase pending \(search_projection\); repeated: available, erase pending \(search_projection\)/, "erase pending (search_projection) twice", s)
    gsub(/available, erase done; repeated: available, erase done/, "erase done", s)
    gsub(/sweep retired ([0-9]+) kept ([0-9]+), collector took 0/, "swept at its deadline", s)
    gsub(/; prototype released [0-9]+ rows, [0-9]+ artifacts gone/, "", s)
    gsub(/evidence read: /, "evidence ", s)
    gsub(/cited evidence /, "cited evidence ", s)
    gsub(/ReferenceUnavailable/, "unavailable", s)
    gsub(/^ +| +$/, "", s)
    return s
}
BEGIN { FS = "|" }
FNR == NR { if ($2 ~ /^ [A-Z][0-9][0-9] $/) { id = $2; gsub(/ /, "", id); proto[id] = short($9) } ; next }
$2 ~ /^ [A-Z][0-9][0-9] $/ {
    id = $2; gsub(/ /, "", id)
    printf "| %s | %s | %s | %s | %s | %s | %s | %s |\n", id, short($4), short($5), short($6), short($7), short($8), short($9), proto[id]
}
