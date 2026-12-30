# What a reader of a stored size learns: for a list of "bytes<TAB>tokens<TAB>name" lines, how well each observable
# tells the items apart. Outside seat h362.
# usage: awk -F'\t' -v floor_bytes=64 -v floor_tokens=16 -f stats.awk LIST.counted
function flog2(x,   e) { e = 0; while (x >= 2) { x = int(x / 2); e++ } return e }
# The Padme padding of PURBs (Nikitin et al. 2019): at most 11.2 percent over, O(log log n) bits of the length left.
function padme(len,   e, s, last, step) {
  if (len < 2) return len
  e = flog2(len); s = flog2(e) + 1; last = e - s
  if (last <= 0) return len
  step = 2 ^ last
  return int((len + step - 1) / step) * step
}
function bucket(len, least,   padded) { padded = padme(len); return padded < least ? least : padded }
function report(name, seen,   key, classes, unique, entropy, share, alone, largest) {
  classes = 0; unique = 0; entropy = 0; largest = 0
  for (key in seen) {
    classes++
    if (seen[key] == 1) unique++
    if (seen[key] > largest) largest = seen[key]
    share = seen[key] / NR
    entropy -= share * log(share) / log(2)
  }
  printf "%-34s classes %6d; items alone in their class %6d (%5.1f%%); bits learned %6.2f of %6.2f; largest class %6d\n", name, classes, unique, 100 * unique / NR, entropy, log(NR) / log(2), largest
}
{
  bytes[$1]++; tokens[$2]++; both[$1 " " $2]++
  padded[bucket($1, floor_bytes)]++; padded_tokens[bucket($2, floor_tokens)]++
  padded_both[bucket($1, floor_bytes) " " bucket($2, floor_tokens)]++
  over += bucket($1, floor_bytes) - $1; total += $1
  over_tokens += bucket($2, floor_tokens) - $2; total_tokens += $2
}
END {
  printf "items %d\n", NR
  report("exact bytes", bytes)
  report("exact tokens", tokens)
  report("exact bytes and tokens", both)
  report("bucketed bytes", padded)
  report("bucketed tokens", padded_tokens)
  report("bucketed bytes and tokens", padded_both)
  printf "bucketing adds %.2f%% to the sum of bytes and %.2f%% to the sum of tokens\n", 100 * over / total, 100 * over_tokens / total_tokens
}
