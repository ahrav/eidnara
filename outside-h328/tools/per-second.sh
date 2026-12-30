#!/bin/sh
# per-second.sh <reader> <samples files...>: for each second of the role, the reader's answers: how many, the
# median, the 95th and the longest wait in ms, and how many answered deadline.
reader=$1; shift
cat "$@" | awk -F'\t' -v reader="$reader" '
$2==reader {
  sec=int($4/1000); n[sec]++; v[sec,n[sec]]=$5/1000
  if ($6 ~ /deadline/) d[sec]++
}
END {
  for (s in n) {
    m=n[s]; for (i=1;i<=m;i++) a[i]=v[s,i]
    asort(a)
    q=int(m*0.95); if (q<1) q=1
    printf "%d\tn=%d\tp50=%.1f\tp95=%.1f\tmax=%.1f\tdeadline=%d\n", s, m, a[int((m+1)/2)], a[q], a[m], d[s]+0
    delete a
  }
}' | sort -n
