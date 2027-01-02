# joins two score tables of faults.ts by line class, depth and fault: lines, and for each table the count of lines
# whose log line leaves one place, with the median and the most places left
BEGIN { FS = "\t"; OFS = "\t" }
FNR == 1 { file++; next }
$2 !~ /^[0-9]$/ { next }
{ key = $1 OFS $2 OFS $3 }
file == 1 { order[++n] = key; lines[key] = $4; refused[key] = $5; a[key] = $14 OFS $15 OFS $16 }
file == 2 { b[key] = $13 OFS $14 OFS $15 OFS $16 }
END {
  print "line", "depth", "fault", "lines", "refused", "tip: one place left", "tip: median left", "tip: most left", "prototype: at in the fault's text", "prototype: one place left", "prototype: median left", "prototype: most left"
  for (i = 1; i <= n; i++) { key = order[i]; print key, lines[key], refused[key], a[key], b[key] }
}
