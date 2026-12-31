# Seat h384: the census table made shorter for a request. Reads table.md (the output of table.awk) and prints it with
# the rows of bob and of the route with no name joined where both were answered the same in every column, and with
# the method names cut short. usage: awk -F'|' -f table2.awk table.md
function trim(text) { gsub(/^ +| +$/, "", text); return text }
NR <= 2 { print; next }
{
    edge = trim($2); who = trim($3); what = trim($4)
    answers = ""
    for (i = 5; i < NF; i++) answers = answers " | " trim($i)
    gsub(/kernel\.egress\.decide/, "egress.decide", what)
    gsub(/kernel\.commit /, "commit ", what)
    gsub(/kernel\.read /, "read ", what)
    gsub(/kernel\.artifact\.ingest\.begin, page and finish/, "artifact.ingest", what)
    gsub(/ asserted=sensitive/, "", what)
    canon = what
    if (who == "bob" || who == "none") gsub(/-(bob|none)-/, "-<who>-", canon)
    key = edge SUBSEP canon SUBSEP answers
    if (key in first) {
        whos[key] = whos[key] ", " who
        next
    }
    first[key] = ++count
    order[count] = key
    whos[key] = who
    edges[count] = edge
    whats[count] = canon
    answerof[count] = answers
}
END {
    for (i = 1; i <= count; i++) {
        key = order[i]
        print "| " edges[i] " | " whos[key] " | " whats[i] answerof[i] " |"
    }
}
