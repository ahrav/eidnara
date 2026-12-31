# Outside seat h465. Reads the recorder's kept answers of the scripted provider (the files named first) and of one other
# runner (the files named behind `other=1`), and holds the two to each other in each case file that passes on both:
# the count of files and of answers that stand alike, and for each file that parts the first answer at which it does.
# A line is: set, file, result, operation, gateway, answer.
BEGIN { FS = "\t"; OFS = "\t" }
{
  file = $1 FS $2; side = other ? "o" : "s"
  if ($3 == "pass") pass[side FS file] = 1
  n[side FS file]++
  line[side FS file FS n[side FS file]] = $4 FS $5 FS $6
  files[file] = 1
}
END {
  for (file in files) {
    if (!(("s" FS file) in pass) || !(("o" FS file) in pass)) { skipped++; continue }
    joint++
    most = n["s" FS file] > n["o" FS file] ? n["s" FS file] : n["o" FS file]
    parted = 0
    for (i = 1; i <= most; i++) {
      if (line["s" FS file FS i] != line["o" FS file FS i]) {
        print "PARTS", file, "answer " i, "scripted: " line["s" FS file FS i], "other: " line["o" FS file FS i]
        parted = 1; break
      }
      alike++
    }
    if (parted) partedfiles++
  }
  print "files that pass on both: " joint, "files that part: " partedfiles + 0, "answers alike: " alike, "files not joint: " skipped + 0
}
