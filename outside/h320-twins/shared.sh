#!/bin/bash
# shared.sh <answers dir> <root a> <root b>: the places that both twins' process trees named, from four `strace -f`
# records (each twin's daemon and each twin's Pi process), the way a kernel's namespace work lists its global tables.
# A place is a path, a socket address or a memory name; its class is the strongest use either twin made of it:
# write (created, opened for writing, renamed, removed, changed), lock, socket (bound or connected), read.
# Places under a twin's own data root or work directory are left out of that twin's set first.
# Output: <dir>/twin-a.places.tsv, twin-b.places.tsv (class<TAB>place) and shared.tsv (class a, class b, place).
set -uo pipefail
out="$1"; ra="$2"; rb="$3"; scr="${H320_SCR:?}"
places() { # <letter> <root> <trace files...>
  local x="$1" root="$2"; shift 2
  cat "$@" 2>/dev/null | grep -aE '^[0-9]+ +[a-z0-9_]+\(' | grep -av ' = -1 ENOENT' | awk '
    {
      line = $0; call = $2; sub(/\(.*/, "", call)
      class = "read"
      if (call ~ /^(mkdir|mkdirat|rename|renameat|renameat2|unlink|unlinkat|rmdir|symlink|symlinkat|link|linkat|chmod|fchmodat|chown|truncate|utimensat|mknod|mknodat)$/) class = "write"
      else if (line ~ /O_WRONLY|O_RDWR|O_CREAT|O_TRUNC|O_APPEND/) class = "write"
      else if (call == "flock") class = "lock"
      else if (call == "bind" || call == "connect") class = "socket"
      else if (call == "memfd_create") class = "memory"
      n = 0; rest = line
      if (call == "flock") { if (match(rest, /<[^>]+>/)) print class "\t" substr(rest, RSTART + 1, RLENGTH - 2); next }
      while (match(rest, /"[^"]*"/)) {
        p = substr(rest, RSTART + 1, RLENGTH - 2); rest = substr(rest, RSTART + RLENGTH)
        if (call == "memfd_create") { print class "\tmemfd:" p; break }
        if (p ~ /^\// || call == "bind" || call == "connect") print class "\t" p
        n++; if (call !~ /^(rename|renameat|renameat2|link|linkat|symlink|symlinkat)$/) break
      }
    }' | grep -avF "$scr/$root/" | grep -avF "$out/$x/" | LC_ALL=C sort -u
}
places a "$ra" "$out/daemon-a.strace" "$out/pi-a.strace" > "$out/twin-a.places.tsv"
places b "$rb" "$out/daemon-b.strace" "$out/pi-b.strace" > "$out/twin-b.places.tsv"
rank() { awk -F'\t' '{ r = ($1 == "write") ? 1 : ($1 == "lock") ? 2 : ($1 == "socket") ? 3 : ($1 == "memory") ? 4 : 5; print $2 "\t" r "\t" $1 }' "$1" | LC_ALL=C sort -t "$(printf '\t')" -k1,1 -k2,2n | awk -F'\t' '!seen[$1]++ { print $1 "\t" $3 }'; }
rank "$out/twin-a.places.tsv" > "$out/a.best"; rank "$out/twin-b.places.tsv" > "$out/b.best"
LC_ALL=C join -t "$(printf '\t')" "$out/a.best" "$out/b.best" | awk -F'\t' '{ print $2 "\t" $3 "\t" $1 }' > "$out/shared.tsv"
rm -f "$out/a.best" "$out/b.best"
printf 'places named by A: %s, by B: %s, by both: %s\n' "$(cut -f2 "$out/twin-a.places.tsv" | sort -u | wc -l)" "$(cut -f2 "$out/twin-b.places.tsv" | sort -u | wc -l)" "$(wc -l < "$out/shared.tsv")"
printf 'shared, by the stronger class: '; awk -F'\t' '{ c = ($1 == "write" || $2 == "write") ? "write" : ($1 == "lock" || $2 == "lock") ? "lock" : ($1 == "socket" || $2 == "socket") ? "socket" : ($1 == "memory" || $2 == "memory") ? "memory" : "read"; n[c]++ } END { for (c in n) printf "%s=%d ", c, n[c]; print "" }' "$out/shared.tsv"
