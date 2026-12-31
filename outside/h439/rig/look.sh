#!/bin/bash
# look.sh <label> <ws:dir-or-->...: one look behind an event (seat h439): the list of `eidnara projects --json` as
# digest8=count pairs, and for each named workspace the line of `workspace show` and what one Find for "harbor" names.
# One block in out/looks.log.
S=$(cat ~/research/outside/scratch-path.txt)
label=$1; shift; R=${ROOT:-a}
{
  echo "## $label ($(date -u +%H:%M:%SZ))"
  echo "projects: $($S/rig/pj.sh $R)"
  for pair in "$@"; do
    ws=${pair%%:*}; dir=${pair#*:}
    if [ "$dir" = "-" ]; then sh=$($S/rig/host.sh $R workspace show --workspace $ws 2>/dev/null); else sh=$($S/rig/host.sh $R workspace show --workspace $ws --directory $dir 2>/dev/null); fi
    echo "  $pair show: $sh | $($S/rig/find.sh $R $ws $dir harbor)"
  done
  echo
} | sed "s|$S|\$S|g" | tee -a ${LOOKS:-$S/out/looks.log}
