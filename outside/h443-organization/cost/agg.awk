# agg.awk : the rows `sum` of cost.sh's output, one line for each arrangement and count of organizations, with the least,
# the middle and the greatest of the repetitions for each field. Fields come as name=value.
BEGIN { FS = "\t" }
$1 == "sum" {
  key = $2 "\t" $3
  if (!(key in seen)) { order[++n] = key; seen[key] = 1 }
  reps[key]++
  for (i = 5; i <= NF; i++) {
    split($i, kv, "=")
    vals[key, kv[1], reps[key]] = kv[2] + 0
    if (!(kv[1] in fseen)) { forder[++nf] = kv[1]; fseen[kv[1]] = 1 }
  }
}
function stats(key, field,    r, c, a, i, j, t) {
  c = reps[key]
  for (r = 1; r <= c; r++) a[r] = vals[key, field, r]
  for (i = 1; i <= c; i++) for (j = i + 1; j <= c; j++) if (a[j] < a[i]) { t = a[i]; a[i] = a[j]; a[j] = t }
  lo = a[1]; hi = a[c]; mid = a[int((c + 1) / 2)]
}
END {
  for (k = 1; k <= n; k++) {
    key = order[k]
    printf "%s\treps=%d", key, reps[key]
    for (f = 1; f <= nf; f++) {
      stats(key, forder[f])
      if (lo == hi) printf "\t%s=%s", forder[f], mid
      else printf "\t%s=%s[%s..%s]", forder[f], mid, lo, hi
    }
    printf "\n"
  }
}
