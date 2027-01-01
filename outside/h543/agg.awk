# medians and ranges of the timing table by rows and arm
function med(a, n,   i, j, t) { for (i = 1; i <= n; i++) for (j = i + 1; j <= n; j++) if (a[j] < a[i]) { t = a[i]; a[i] = a[j]; a[j] = t } return a[int((n + 1) / 2)] }
BEGIN { FS = " *[|] *" }
/^[|] [0-9]/ { k = $2 "|" $3; if (!(k in n)) order[++ko] = k; n[k]++; b[k, n[k]] = $5; e[k, n[k]] = $6; e9[k, n[k]] = $7; c[k, n[k]] = $9; l[k, n[k]] = $11; lc[k, n[k]] = $12; cp[k, n[k]] = $13 }
END {
  print "| rows | arm | runs | build ms, median (least to most) | one end us, median of the runs' medians (least to most) | 90th us, median | cleanup us a row, median | log bytes an end, median | log bytes a cleaned row, median | checkpoint ms, median |";
  print "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |";
  for (i = 1; i <= ko; i++) { k = order[i]; m = n[k];
    for (j = 1; j <= m; j++) { B[j] = b[k, j]; E[j] = e[k, j]; E9[j] = e9[k, j]; C[j] = c[k, j]; L[j] = l[k, j]; LC[j] = lc[k, j]; CP[j] = cp[k, j] }
    mb = med(B, m); me = med(E, m); split(k, p, "|");
    printf "| %s | %s | %d | %.1f (%.1f to %.1f) | %d (%d to %d) | %d | %.1f | %d | %d | %.2f |\n", p[1], p[2], m, mb, B[1], B[m], me, E[1], E[m], med(E9, m), med(C, m), med(L, m), med(LC, m), med(CP, m) }
}
