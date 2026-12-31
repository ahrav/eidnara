# compact.awk: a record of table.sh's output in three lines (a pair of operators: one line an operator).
function flush() {
  if (id == "") return
  printf "%s | %s\n", id, state
  if (cmd != "") {
    printf "  %s\n", cmd
    s = "  exit " ex " | stdout: " (out == "" ? "(none)" : out) " | stderr: " (err == "" ? "(none)" : err)
    if (before != "") s = s " | show: " before "-> " behind
    print s
  }
  for (i = 1; i <= n; i++) print "  " extra[i]
  if (cmd == "" && before != "") print "  show: " before "-> " behind
  id = ""; state = ""; cmd = ""; out = ""; err = ""; ex = ""; before = ""; behind = ""; n = 0
}
/^## /            { flush(); id = substr($0, 4); next }
/^state: /        { state = substr($0, 8); next }
/^\$ /            { cmd = $0; next }
/^stdout: ?/      { out = substr($0, 9); next }
/^stderr: ?/      { err = substr($0, 9); next }
/^exit: /         { ex = substr($0, 7); gsub(/   wall: /, ", ", ex); next }
/^show before: /  { before = substr($0, 14); next }
/^show behind: /  { behind = substr($0, 14); next }
/^operator [12] / { extra[++n] = $0; next }
/^  stdout: /     { extra[n] = extra[n] " | stdout: " substr($0, 11); next }
/^  stderr: /     { extra[n] = extra[n] " | stderr: " substr($0, 11); next }
/^  exit: /       { e = substr($0, 9); gsub(/   wall: /, ", ", e); extra[n] = extra[n] " | exit " e; next }
/^the neighbour, / { extra[++n] = $0; next }
/^  answer: /     { a = substr($0, 11); if (length(a) > 150) a = substr(a, 1, 60) "...}" substr(a, length(a) - 12); extra[n] = extra[n] " answer: " a; next }
/^  a bound gateway/ { extra[n] = extra[n] " |" substr($0, 2); next }
                  { if (id != "") extra[++n] = $0; else print }
END               { flush() }
