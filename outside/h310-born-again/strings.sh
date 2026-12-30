#!/bin/bash
# strings.sh <root dir> <prefix>: the same search as scan.sh by `strings -a` in the place of `grep -a`: for each file
# under the stopped data root, the count of marker hits that each of the two finds. A line is printed for a file in
# which either finds one.
set -uo pipefail
dir="$1"; p="$2"
printf 'file\tgrep -a hits\tstrings -a hits\n'
find "$dir" -type f | LC_ALL=C sort | while IFS= read -r f; do
  g="$(grep -aoE "${p}u?[a-h]0[1-5]" "$f" | wc -l)"
  s="$(strings -a "$f" | grep -oE "${p}u?[a-h]0[1-5]" | wc -l)"
  [ "$g" = 0 ] && [ "$s" = 0 ] && continue
  printf '%s\t%s\t%s\n' "${f#"$dir"/}" "$g" "$s"
done
