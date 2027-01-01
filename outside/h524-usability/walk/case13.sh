#!/usr/bin/env bash
# case 13: one record that P readers were each granted is deleted: the host takes the reference from each principal, a gateway each
set -u
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../env.sh"; W="$S/case13"; rm -rf "$W"; mkdir -p "$W"; . "$HERE/../hostlib.sh"
P=$1; RUN=$2; WS="ws-c13-p$P-run$RUN"; SRC='["host_references"]'; OPS='["find","write","end"]'; QUIET=1
t0=$(date +%s%N)
for i in $(seq 1 "$P"); do gw_start "G"; gw_bind G "$WS" "reader-$i" "s-$i" "$SRC" "$OPS"; refer G wiki/handbook 1 1 '["ashgrovewell handbook"]'; gw_stop G; done
t1=$(date +%s%N)
gw_start C; gw_bind C "$WS" "reader-$P" s-check "$SRC" "$OPS"; find C ashgrovewell '["host_references"]'; BEFORE=$NREF; gw_stop C
ok=0; t2=$(date +%s%N)
for i in $(seq 1 "$P"); do gw_start "G"; gw_bind G "$WS" "reader-$i" "t-$i" "$SRC" "$OPS"; retire G wiki/handbook 1; printf '%s' "$ANS" | grep -q '"written"' && ok=$((ok + 1)); gw_stop G; done
t3=$(date +%s%N)
gw_start C; gw_bind C "$WS" "reader-$P" s-check2 "$SRC" "$OPS"; find C ashgrovewell '["host_references"]'; AFTER=$NREF; gw_stop C
printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$P" "$RUN" "$(awk -v a="$t0" -v b="$t1" 'BEGIN{printf "%.2f", (b-a)/1e9}')" "$BEFORE" "$ok" "$(awk -v a="$t2" -v b="$t3" 'BEGIN{printf "%.2f", (b-a)/1e9}')" "$AFTER" | tee -a "$S/case13.tsv"
