#!/bin/sh
# leaks.sh <samples files...>: how many answers of the readers at work were asked, and how many served a text that
# the seed had taken out before any step (a search of the first workspace for the erased, the replaced, the retired,
# the rejected and the contradicted memory, the deleted session's message and the second workspace's message; a
# search of the second workspace for the bytes it deleted and for the first workspace's texts), by reader.
cat "$@" | awk -F'\t' '
NF>=7 {
  asked[$2]++
  out = ($2=="Q" && $3 ~ /^(erased|corrold|retired|rejected|disputed|gone|theirs)$/) || ($2=="Q2" && $3 ~ /^(same|keep|plain)$/)
  if (out) { taken[$2]++; if ($7=="true") { served[$2]++; print "SERVED\t" $0 } }
  if ($2=="EC" && $6 ~ /^C yes; E no/) { gone[$2]++; print "CITED AND GONE\t" $0 }
}
END {
  for (r in asked) printf "%s: %d answers, %d for a text taken out, %d of them served%s\n", r, asked[r], taken[r]+0, served[r]+0, (r=="EC" ? sprintf(", %d cited what a read refused", gone[r]+0) : "")
}' | sort | uniq -c | sort -k1,1nr | head -${LEAKS_LINES:-12}
