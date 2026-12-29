# Seat h280: helpers for a hand-driven cell. Source with S and RUNS set.
T="env -i PATH=/opt/node/line-24/bin:/home/tsw/.local/bin:/usr/local/bin:/usr/bin:/bin HOME=$S/home TMPDIR=$TMPDIR XDG_CACHE_HOME=$S/cache TERM=xterm-256color LANG=C.UTF-8 tmux -S $S/tmux.sock"
BALLAST=$(printf 'ballast words %.0s' $(seq 1 "${BALLAST_REPEAT:-400}"))
say() { # say <cell> <text>: type a line and press Enter; a long text is pasted as a person pastes it (bracketed)
    if [ "${#2}" -gt 8000 ]; then
        printf %s "$2" > "$RUNS/$1/paste.txt"
        $T load-buffer -b "h280-$1" "$RUNS/$1/paste.txt"
        $T paste-buffer -p -d -b "h280-$1" -t "$1"
        sleep 1.5
    else
        $T send-keys -t "$1" -l "$2"
    fi
    sleep 0.4
    $T send-keys -t "$1" Enter
}
key() { $T send-keys -t "$1" "$2"; }
screen() { $T capture-pane -p -t "$1" | grep -v '^[[:space:]]*$'; }
ctl() { # ctl <cell> <jq-filter>: change the meter's control file
    jq -c "$2" "$RUNS/$1/control.json" > "$RUNS/$1/control.json.new" && mv "$RUNS/$1/control.json.new" "$RUNS/$1/control.json"
}
meter() { # meter <cell>: the supplier's ledger, one short line a record
    jq -r '[.seq, .door, .purpose, .outcome, (.start|.[11:23]), (.ms // "-"), (.callerGoneMs // "-"), (.resendOfSeq // "-"), (.statedInput // "-"), (.statedOutput // "-")] | @tsv' "$RUNS/$1/meter.jsonl"
}
waitmeter() { # waitmeter <cell> <purpose> <outcome> <count> <seconds>
    n=0
    while [ $n -lt $(($5 * 4)) ]; do
        c=$(jq -c "select(.purpose==\"$2\" and .outcome==\"$3\")" "$RUNS/$1/meter.jsonl" | wc -l)
        [ "$c" -ge "$4" ] && return 0
        sleep 0.25
        n=$((n + 1))
    done
    echo "NOT REACHED: $2 $3 x$4 in $5 s"
    return 1
}
door() { # door <cell> <path-and-query>: the stage's control door
    port=$(jq -r .controlPort "$RUNS/$1/where.json")
    curl -s --max-time 200 "http://127.0.0.1:$port$2"
}
waitscreen() { # waitscreen <cell> <pattern> <seconds>
    n=0
    while [ $n -lt $(($3 * 2)) ]; do
        screen "$1" 2>/dev/null | grep -q "$2" && return 0
        sleep 0.5
        n=$((n + 1))
    done
    echo "NOT SEEN: $2 in $3 s"
    return 1
}
