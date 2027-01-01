#!/bin/sh
# names.sh: the case files of version 2 and version 1 by their names, as "name<TAB>file".
D=/data/tsw/tmp/h492.ZLDs6F
for f in $D/tree/crates/portable-conformance/fixtures-version-2/*.json $D/tree/crates/portable-conformance/fixtures/*.json; do
  printf '%s\t%s\n' "$(jq -r .name "$f")" "$(basename "$f" .json)"
done
