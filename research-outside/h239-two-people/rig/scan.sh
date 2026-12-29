#!/bin/bash
# scan.sh <tag> <who> : where the made-up words of each person stand in the files this person's account holds:
# the data home (eidnara, .eidnara-coordination, search-*, opencode), the plugin logs under the temp directory, and
# Pi's own session files. One line a file that holds a word: mode, owner, M-words found, O-words found, path.
. /home/tsw/research/outside/rig/drv.sh
tag=$1 who=$2
dh=$(dh_of $who)
out=$R/runs/$tag-$who-scan.txt; : > $out
scan_dir() {
  local d=$1 f m o w
  [ -e "$d" ] || return
  find "$d" -type f -not -path '*/node_modules/*' -not -path '*/harness-closures/*' -not -path '*/host-bootstrap/*' -not -path '*/model_execution/*' -not -path '*/pi-runner/*' -not -name '*.so' -size -200M 2>/dev/null | while read -r f; do
    m=""; o=""
    for w in $MW; do grep -a -q -F -- "$w" "$f" 2>/dev/null && m="$m $w"; done
    for w in $OW; do grep -a -q -F -- "$w" "$f" 2>/dev/null && o="$o $w"; done
    [ -n "$m$o" ] && echo "$(stat -c '%a %U' "$f") | M:${m:- -} | O:${o:- -} | ${f#$S/}"
  done
}
{
echo "# scan $tag as $who (data home $dh) at $(date -u +%T)"
scan_dir $dh/eidnara
scan_dir $dh/.eidnara-coordination
scan_dir $dh/search-families
scan_dir $dh/search-lifecycle
scan_dir $dh/opencode
scan_dir $S/t-$who
scan_dir $S/h/$who/.pi/agent/sessions
scan_dir $S/h/$who/.local/state
} >> $out
cat $out
