# Outside seat h465. Reads the recorder's lines of the scripted provider and of one other runner, and writes each bin
# whose count of answers differs between the two in a case file that passes on both: set, file, operation, version,
# place, word, the scripted provider's count, the other runner's count.
BEGIN { FS = "\t"; OFS = "\t" }
{
  file = $2 FS $4; key = file FS $6 FS $7 FS $8 FS $9
  if ($5 == "pass") pass[$1 FS file] = 1
  count[$1 FS key] += $10; keys[key] = 1; runner[$1] = 1
}
END {
  for (r in runner) if (r != "scripted") other = r
  for (key in keys) {
    split(key, a, FS); file = a[1] FS a[2]
    if (!(("scripted" FS file) in pass) || !((other FS file) in pass)) continue
    s = count["scripted" FS key] + 0; t = count[other FS key] + 0
    if (s != t) print key, s, t
  }
}
