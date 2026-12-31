# Outside seat h465. Reads the recorder's lines of every run and writes the table of crosses: for each bin (operation,
# version of the binding, place, word) and each runner, the count of case files that pass there and hit the bin, and
# the count of files that pass on the scripted provider and on the tip's build and hit it on both.
BEGIN { FS = "\t"; OFS = "\t"; nrun = split("scripted tip pinned", runs, " ") }
$5 == "pass" {
  key = $6 FS $7 FS $8 FS $9
  keys[key] = 1
  if (!((key FS $1 FS $2 FS $4) in seen)) { seen[key FS $1 FS $2 FS $4] = 1; files[key FS $1]++ }
  if ($1 == "scripted") inS[key FS $2 FS $4] = 1
  if ($1 == "tip") inT[key FS $2 FS $4] = 1
}
END {
  for (x in inS) if (x in inT) { split(x, a, FS); joint[a[1] FS a[2] FS a[3] FS a[4]]++ }
  print "operation", "version", "place", "word", "scripted files", "tip files", "pinned files", "joint files"
  for (key in keys) print key, files[key FS "scripted"] + 0, files[key FS "tip"] + 0, files[key FS "pinned"] + 0, joint[key] + 0
}
