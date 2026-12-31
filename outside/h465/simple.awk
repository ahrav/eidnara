# Outside seat h465. Reads the recorder's lines (runner, set, place of the case, file, result, operation, version,
# place, word, count) and writes one line for each simple word of the contract that the sample holds:
# runner, set, file, result, operation, kind, word, version, count.
BEGIN { FS = "\t"; OFS = "\t" }
function out(kind, word) { print $1, $2, $4, $5, $6, kind, word, $7, $10 }
{
  op = $6; place = $8; word = $9
  split(place, p, ":")
  if (op == "bind") {
    if (place == "refusal" && word != "versions_listed") out("refusal", word)
    else if (place == "outcome") out("outcome", word)
    else if (p[1] == "retention") out("retention", word)
    else if (p[1] == "unsupported") out("unsupported_reason", word)
  } else if (op == "find") {
    if (place == "refusal") out("refusal", word)
    else if (p[1] == "source") {
      n = split(word, w, "/")
      out("outcome", w[1])
      if (w[1] == "complete") out("freshness", w[2])
      if (w[1] == "partial") { out("gap", w[2]); out("freshness", w[3]) }
    }
    else if (p[1] == "result-label" && word != "none") out("label", word)
    else if (p[1] == "result-provenance" && word != "none") { split(word, s, "+"); out("scope", s[1]) }
  } else if (op == "read") {
    if (place == "refusal") out("refusal", word)
    else if (p[1] == "outcome") out("outcome", word)
    else if (place == "content-label" && word != "none") out("label", word)
    else if (place == "content-provenance") { split(word, s, "+"); out("scope", s[1]) }
  } else if (op == "reach" || op == "end" || op == "write" || op == "capture") {
    if (p[1] == "refusal") out("refusal", word)
    else if (p[1] == "outcome") out("outcome", word)
  }
}
