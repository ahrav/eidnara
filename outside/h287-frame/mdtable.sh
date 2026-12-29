#!/bin/bash
# mdtable.sh <order> <baseline snapshot of the answers>: the frame table of one order as Markdown, one line an
# operation (the step against the snapshot before it; the ".r" lines, a restart alone, are summed in the last line).
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
order="$1"; base="$2"; cd "$H287_REPO"
med() { bun "$TOOLS/times.ts" "$1" 2>/dev/null | awk -F'\t' -v r="$2" '$2==r {print $4}'; }
echo "| step (against the snapshot before it) | Kernel rows changed: B / both / shared name / no name | Memory Store rows: B / both / shared / none | B's files: changed, added, removed, rewritten equal | Kernel pages changed: B alone / B with A / none, of pages | B's Kernel cells: moved, changed, gone, new | Memory Store pages: B alone / B with A | B's Memory Store cells | B's answers equal to idle | Find v1, v2 median ms | Pi search median ms |"
echo "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |"
while IFS=$'\t' read -r step k m s fb fx fg fa rest; do
  cur="${step##* -> }"
  case "$cur" in *.r) continue;; esac
  kp="$(awk -F'\t' '{split($3,p,","); print p[2] " / " p[3] " / " p[5] ", of " $2}' <<< "$(cut -f2-4 <<< "x	$rest" | sed 's/^x\t//' | awk -F'\t' '{print $1 "\t" $2 "\t" $3}')")"
  kc="$(cut -f5 <<< "$rest")"; mp="$(cut -f11 <<< "$rest" | awk -F',' '{print $2 " / " $3}')"; mc="$(cut -f13 <<< "$rest")"
  ans="$SCR/snap/$cur/answers-zeta.t1"
  if [ -d "$ans" ]; then eq="$("$TOOLS/anscmp.sh" "$SCR/snap/$base/answers-zeta.i1" "$ans" | grep -c -P '\tequal\t') of 10"; t="$(med "$ans" gateway-v1-sam), $(med "$ans" gateway-v2-pat)"; p="$(med "$ans" pi-search)"; else eq="not asked"; t="-"; p="-"; fi
  IFS=, read -r _ kb kab kx kg <<< "$k"; IFS=, read -r _ mb mab mx mg <<< "$m"
  echo "| $cur | $kb / $kab / $kx / $kg | $mb / $mab / $mx / $mg | $fb | $kp | $kc | $mp | $mc | $eq | $t | $p |"
done < "$SCR/table-$order.tsv"
