# Outside seat h465. Reads the lines of bounds.jq behind the kept answers of the tip's runs, and writes for each field
# the smallest and the largest value that a case file states, the count of files that state the largest, and the same
# over the files that pass on the scripted provider and on the tip's build.
BEGIN { FS = "\t"; OFS = "\t" }
FILENAME ~ /answers/ { if ($3 == "pass") joint[($1 == "v1" ? "fixtures" : "fixtures-version-2") FS $2] = 1; next }
{
  f = $3; v = $4 + 0; file = $1 FS $2
  if (!(f in min) || v < min[f]) min[f] = v
  if (!(f in max) || v > max[f]) { max[f] = v; delete atmax; }
  vals[f FS v FS file] = 1
  if (file in joint) {
    if (!(f in jmin) || v < jmin[f]) jmin[f] = v
    if (!(f in jmax) || v > jmax[f]) jmax[f] = v
  }
}
END {
  for (k in vals) { split(k, a, FS); f = a[1]; v = a[2] + 0; file = a[3] FS a[4]
    if (v == max[f]) nmax[f]++
    if ((file in joint) && v == jmax[f]) njmax[f]++ }
  print "field", "smallest", "largest", "files at the largest", "smallest in joint files", "largest in joint files", "joint files at it"
  for (f in max) print f, min[f], max[f], nmax[f] + 0, jmin[f], jmax[f], njmax[f] + 0
}
