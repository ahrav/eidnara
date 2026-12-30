#!/bin/bash
# Seat h302: one pair of joint S read back: what B reads of A's root against what A read (b0 against a0), and what A
# reads behind B's writes against what B read (a1 against b1). Prints one line a difference, or "same".
S=/data/tsw/tmp/h302.eBtHty
norm='{v: .bind.version, refusal: .bind.refusal, finds: [.finds[]? | {q: .query, out: (.found.sources[0].outcome // .found.refusal // .found.h302 // "none"), r: [.reads[]? | (.content.summary // .outcome // .refusal // "?")]}]}'
for pair in "$@"; do
  O="$S/out/S/$pair"
  starts=$(grep -c '"ok":true,"state":"running"' "$O/walk.log")
  line="$pair starts_ok=$starts/5"
  for probe in p-1-v1 p-2-v1 p-1-v12 p-2-v12; do
    for cmp in "b0 a0" "a1 b1"; do
      set -- $cmp
      x=$(jq -c "$norm" "$O/$1-$probe.json" 2>/dev/null); y=$(jq -c "$norm" "$O/$2-$probe.json" 2>/dev/null)
      if [ "$x" != "$y" ]; then
        d=$(jq -n -c --argjson x "${x:-null}" --argjson y "${y:-null}" '[range(0; ([($x.finds|length), ($y.finds|length)]|max)) as $i | select($x.finds[$i] != $y.finds[$i]) | {q: ($x.finds[$i].q // $y.finds[$i].q), ($ARGS.named.l): ($x.finds[$i] | {out, r}), ($ARGS.named.m): ($y.finds[$i] | {out, r})}] ' --arg l "$1" --arg m "$2" 2>/dev/null)
        [ "$d" != "[]" ] && line="$line | DIFF $1/$2 $probe: $d"
      fi
    done
  done
  echo "$line" | cut -c1-1800
done
