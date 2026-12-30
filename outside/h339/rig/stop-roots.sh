#!/bin/bash
# Seat h339: stops the daemon of each named data root with `eidnara daemon stop` under its operator's home, then
# removes the root: stop-roots.sh <tag>:<name> ...   (the root is $S/d/<tag><name>, the home $S/h-<tag>-op-<name>)
S=/data/tsw/tmp/h339.XSr9SL
cd $S/i || exit 9
for spec in "$@"; do
  tag=${spec%%:*}; name=${spec##*:}
  root=$tag$name; home=h-$tag-op-$name
  [ "$spec" = "r1:" ] && { root=r1; home=h-op; }
  [ -d "$S/d/$root" ] || { echo "$root: no such root"; continue; }
  out=$($S/rig/pe.sh $home $root 18339 eidnara daemon stop 2>&1 | head -1)
  status=$($S/rig/pe.sh $home $root 18339 eidnara daemon status 2>&1 | head -1)
  case "$status" in
    *stopped*) rm -rf "$S/d/$root"; echo "$root: $out; $status; removed";;
    *) echo "$root: $out; $status; LEFT";;
  esac
done
