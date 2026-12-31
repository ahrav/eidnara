# Seat h446 (seat h403's helpers, with the model in the ledger's short line): helpers for a cell driven by lines. Source with S, RUNS, C (the cell's name) and D (the rpc door's
# address, for Pi) set. After outside-h280/h.sh, without the terminal.
CLEAN="env -i PATH=/opt/node/line-24/bin:/home/tsw/.local/bin:/usr/local/bin:/usr/bin:/bin HOME=$S/home TMPDIR=$TMPDIR XDG_CACHE_HOME=$S/cache TERM=xterm-256color LANG=C.UTF-8"
out=$RUNS/$C
note() { printf '%s %s\n' "$(date -u +%H:%M:%S.%3N)" "$*" >> "$out/timeline.txt"; }
ctl() { # ctl <jq-filter>: change the meter's control file
    jq -c "$1" "$out/control.json" > "$out/control.json.new" && mv "$out/control.json.new" "$out/control.json"
}
meter() { # the supplier's ledger, one short line a record
    jq -r '[.seq, .door, .purpose, (.model // "-"), (.status // "-"), .outcome, (.start|.[11:23]), (.ms // "-"), (.callerGoneMs // "-"), (.resendOfSeq // "-"), (.statedInput // "-"), (.statedOutput // "-")] | @tsv' "$out/meter.jsonl"
}
waitmeter() { # waitmeter <purpose> <outcome> <count> <seconds>
    n=0
    while [ $n -lt $(($4 * 4)) ]; do
        c=$(jq -c "select(.purpose==\"$1\" and .outcome==\"$2\")" "$out/meter.jsonl" | wc -l)
        [ "$c" -ge "$3" ] && return 0
        sleep 0.25
        n=$((n + 1))
    done
    echo "NOT REACHED: $1 $2 x$3 in $4 s"
    return 1
}
stage() { # stage <path-and-query>: the stage's control door
    curl -s --max-time 200 "http://127.0.0.1:$(jq -r .controlPort "$out/where.json")$1"
}
# Pi over RPC
send() { # send <json>: one command line to the harness; prints the record's number
    curl -s -X POST --data-binary "$1" "$D/send"
}
recs() { curl -s "$D/n"; }
waitrec() { # waitrec <query> [ms]: the first record that matches, e.g. 'type=agent_settled&after=12'
    curl -s --max-time 250 "$D/wait?$1&ms=${2:-60000}"
}
brief() { # the door's records, one short line each
    jq -c '[.n, (.at|.[11:23]), .dir, (.rec.type // ""), (.rec.command // .rec.method // ""), ((.rec.message // .rec.statusText // .rec.error // .rec.data // .text // "") | tostring | .[0:'"${1:-160}"'])]' "$out/${2:-rpc}.jsonl"
}
