#!/usr/bin/env bash
# case 20: the daemon of this data root is killed (SIGKILL, a process the seat started) right behind a retire that answered `written`
set -u
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../env.sh"; W="$S/case20"; rm -rf "$W"; mkdir -p "$W"; . "$HERE/../hostlib.sh"
WS=ws-c20-run${RUN:-1}; SRC='["memory","host_references"]'; OPS='["find","read","write","end"]'; QUIET=1
daemon_pid() { local p e; for p in /proc/[0-9]*; do e=$(readlink "$p/exe" 2>/dev/null) || continue; case "$e" in "$XDG_DATA_HOME"/*) grep -qa 'serve' "$p/cmdline" && echo "${p#/proc/}";; esac; done | head -1; }
stood=0; n=${N:-10}
for i in $(seq 1 "$n"); do
    gw_start A; gw_bind A "$WS" alice "s-$i" "$SRC" "$OPS"
    for t in 1 2 3 4 5 6; do refer A "docs/crash-$i" 1 1 '["pennywhistle crash note"]'; printf '%s' "$ANS" | grep -q unavailable || break; sleep 1; done
    r1=$(printf '%s' "$ANS" | jq -r '.outcome // .refusal')
    retire A "docs/crash-$i" 1; r2=$(printf '%s' "$ANS" | jq -r '.outcome // .refusal')
    pid=$(daemon_pid); kill -9 "$pid"
    gw_stop A > /dev/null 2>&1
    sleep 0.3
    st=$(host start < /dev/null | jq -r '.state + "/" + .reason')
    gw_start B; gw_bind B "$WS" alice "t-$i" "$SRC" "$OPS"
    for t in 1 2 3 4 5 6; do find B pennywhistle '["host_references"]'; printf '%s' "$ANS" | grep -q unavailable || break; sleep 1; done
    printf '%s\trefer %s\tretire %s\tkilled %s\tstart %s\tfound %s\t%s\n' "$i" "$r1" "$r2" "$pid" "$st" "$NREF" "$(printf '%s' "$ANS" | jq -c '.sources')" | tee -a "$W/rounds.tsv"
    stood=$((stood + NREF)); gw_stop B > /dev/null 2>&1
done
unset QUIET
row 20 "alice behind a retire answered written and a SIGKILL of the daemon right behind it, $n rounds: results summed" "$stood" "expected 0"
