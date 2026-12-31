# Seat h384: one line a cell from the three tables of the census (default branch, floor on citations, floor on all).
# usage: awk -F'|' -f table.awk table-tip.txt table-cite.txt table-all.txt table-born.txt
function short(answer,    n, parts, word) {
    if (answer ~ /^\{"state":\{"kind":"invalid","reason":"/) {
        word = answer; sub(/^.*"reason":"/, "", word); sub(/".*$/, "", word)
        return "invalid: " word
    }
    if (answer ~ /"decision":"allowed"/) return "allowed"
    if (answer ~ /"decision":\{"refused":"/) {
        word = answer; sub(/^.*"refused":"/, "", word); sub(/".*$/, "", word)
        return "refused: " word
    }
    if (answer ~ /^\{"dispositions":/) {
        word = answer; sub(/^.*"disposition":"/, "", word); sub(/".*$/, "", word)
        return "applied: " word
    }
    if (answer ~ /"receipt":\{"commit_seq":/) return "applied"
    if (answer ~ /^\{"rows":/) {
        n = gsub(/"object_id":/, "&", answer)
        return n " rows"
    }
    if (answer ~ /^\{"anchor_id"/) {
        word = answer
        gsub(/project:<project>:principal:[0-9a-f]+/, "hers", word)
        gsub(/project:<project>/, "the project's", word)
        return word
    }
    gsub(/"created_commit_seq":[0-9]+/, "\"created_commit_seq\":N", answer)
    gsub(/"known_as_of":[0-9]+/, "\"known_as_of\":N", answer)
    if (length(answer) > 90) return substr(answer, 1, 90) "..."
    return answer
}
{
    key = $2 " | " $3 " | " $4
    answer = $0
    sub(/^[^|]*\|[^|]*\|[^|]*\|[^|]*\|/, "", answer)
    if (!(key in seen)) { seen[key] = 1; order[++count] = key }
    cellof[key, FILENAME] = short(answer)
    if (!(FILENAME in files)) { files[FILENAME] = 1; names[++filecount] = FILENAME }
}
END {
    header = "| edge | who | what was sent"
    for (f = 1; f <= filecount; f++) { name = names[f]; sub(/^.*table-/, "", name); sub(/\.txt$/, "", name); if (name == "tip") name = "default branch"; else name = "floor `" name "`"; header = header " | " name }
    print header " |"
    rule = "| --- | --- | ---"
    for (f = 1; f <= filecount; f++) rule = rule " | ---"
    print rule " |"
    for (i = 1; i <= count; i++) {
        key = order[i]
        line = "| " key
        for (f = 1; f <= filecount; f++) {
            value = cellof[key, names[f]]
            if (value == "") value = "(no such cell)"
            line = line " | " value
        }
        print line " |"
    }
}
