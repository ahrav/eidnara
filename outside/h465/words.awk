# Outside seat h465. Reads defined.tsv first, then the simple-word lines of every run, and writes the table of words by
# runner: for each word of the contract and each run, the count of case files that pass in the run and drew the word
# there, and the count of its answers in those files; then the count of files that pass on the scripted provider and on the
# tip's build and drew the word from both.
BEGIN { FS = "\t"; OFS = "\t"; nruns = split("scripted.v1 scripted.v2 tip.v1 tip.v2 pinned.v1", runs, " ") }
FNR == NR { order[++n] = $1 FS $2 FS $3; defined[$1 FS $2 FS $3] = 1; next }
{
  key = $5 FS $6 FS $7; run = $1 "." $2
  if (!(key in defined)) { undefined[key] = 1 }
  if ($4 != "pass") { other[key FS run] += $9; next }
  if (!((key FS run FS $3) in seen)) { seen[key FS run FS $3] = 1; files[key FS run]++ }
  answers[key FS run] += $9
  if ($1 == "scripted") inS[key FS $2 FS $3] = 1
  if ($1 == "tip") inT[key FS $2 FS $3] = 1
}
END {
  for (x in inS) if (x in inT) { split(x, a, FS); joint[a[1] FS a[2] FS a[3]]++ }
  printf "operation\tkind\tword"
  for (r = 1; r <= nruns; r++) printf "\t%s files\t%s answers", runs[r], runs[r]
  printf "\tjoint files (scripted and tip)\n"
  for (i = 1; i <= n; i++) {
    key = order[i]; printf "%s", key
    for (r = 1; r <= nruns; r++) printf "\t%d\t%d", files[key FS runs[r]], answers[key FS runs[r]]
    printf "\t%d\n", joint[key]
  }
  for (key in undefined) print "UNDEFINED", key > "/dev/stderr"
}
