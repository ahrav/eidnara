#!/bin/bash
# The median, the least and the greatest wall time of each arm of a table that time-series.sh wrote: bash stats.sh <tsv>
awk -F'\t' 'NR>1 && $4==0 { n[$2]++; v[$2, n[$2]] = $3 } NR>1 && $4!=0 { bad[$2]++ }
END { for (a in n) { m = n[a]; for (i = 1; i <= m; i++) s[i] = v[a, i]; for (i = 1; i <= m; i++) for (j = i + 1; j <= m; j++) if (s[j] < s[i]) { t = s[i]; s[i] = s[j]; s[j] = t }
  med = (m % 2) ? s[(m + 1) / 2] : (s[m / 2] + s[m / 2 + 1]) / 2; printf "%-8s n=%d median=%.0f ms least=%d greatest=%d failed=%d\n", a, m, med, s[1], s[m], bad[a] + 0 } }' "$1" | sort
