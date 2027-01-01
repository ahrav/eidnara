# hostlib.sh: the small host of seat h524. It starts `eidnara-host gateway` processes and writes the
# contract's lines to them, one at a time, reading one answer for each line. No model, no harness.
# Usage in a walk script:  . env.sh; W=<case directory>; . hostlib.sh
#   gw_start NAME          start a gateway; its standard error goes to $W/NAME.err
#   gw_send NAME LINE      write one line, read one answer into $ANS, append both to $W/transcript.txt
#   gw_bind NAME WS PRINCIPAL SESSION SOURCES_JSON OPS_JSON   Bind of versions [1,2]; handle into H_NAME
#   gw_stop NAME           close the input, wait, print the exit status
# Every line sent and every answer stands word for word in $W/transcript.txt.

RID=0
nextid() { RID=$((RID + 1)); ID="r-$RID"; }

gw_start() {
    local n=$1
    rm -f "$W/$n.in" "$W/$n.out"
    mkfifo "$W/$n.in" "$W/$n.out"
    # the child closes the pipe ends of the other gateways, so that each gateway sees the end of its own input
    ( for fd in ${ALLFDS:-}; do eval "exec $fd>&-"; done; exec "$pkg/payload/bin/eidnara-host" gateway ${GW_ARGS:-} < "$W/$n.in" > "$W/$n.out" 2>> "$W/$n.err" ) &
    printf -v "GWPID_$n" '%s' "$!"
    local fdin fdout
    exec {fdin}> "$W/$n.in"
    exec {fdout}< "$W/$n.out"
    ALLFDS="${ALLFDS:-} $fdin $fdout"
    printf -v "GWIN_$n" '%s' "$fdin"
    printf -v "GWOUT_$n" '%s' "$fdout"
    printf '## gateway %s started (pid %s)\n' "$n" "$!" >> "$W/transcript.txt"
}

gw_send() {
    local n=$1 line=$2 inv="GWIN_$1" outv="GWOUT_$1"
    printf '%s\n' "$line" >&"${!inv}"
    if ! IFS= read -r -t "${GW_WAIT:-40}" -u "${!outv}" ANS; then ANS="<no answer within ${GW_WAIT:-40} s or output ended>"; fi
    printf '>> [%s] %s\n<< [%s] %s\n' "$n" "$line" "$n" "$ANS" >> "$W/transcript.txt"
    [ -n "${QUIET:-}" ] || printf '>> [%s] %s\n<< [%s] %s\n' "$n" "$line" "$n" "$ANS"
}

gw_bind() {
    local n=$1 ws=$2 pr=$3 ses=$4 sources=$5 ops=$6 versions=${7:-[1,2]}; nextid
    gw_send "$n" "$(jq -cn --arg id "$ID" --arg ws "$ws" --arg pr "$pr" --arg ses "$ses" --argjson so "$sources" --argjson op "$ops" --argjson v "$versions" \
        '{bind:{request_id:$id,versions:$v,workspace:$ws,principal:$pr,host_session:$ses,sources:$so,operations:$op}}')"
    printf -v "H_$n" '%s' "$(printf '%s' "$ANS" | jq -r '.handle // "no-handle"')"
}

# refer NAME KEY REVISION ORDER FIELDS_JSON
refer() {
    local n=$1 hv="H_$1"; nextid
    gw_send "$n" "$(jq -cn --arg id "$ID" --arg h "${!hv}" --arg wid "w-$RID-$RANDOM$RANDOM" --arg k "$2" --argjson rev "$3" --argjson ord "$4" --argjson f "$5" \
        '{write:{request_id:$id,handle:$h,source:"host_references",write_id:$wid,deadline_ms:5000,refer:{key:$k,revision:$rev,order:$ord,fields:$f}}}')"
}

# retire NAME KEY REVISION
retire() {
    local n=$1 hv="H_$1"; nextid
    gw_send "$n" "$(jq -cn --arg id "$ID" --arg h "${!hv}" --arg wid "w-$RID-$RANDOM$RANDOM" --arg k "$2" --argjson rev "$3" \
        '{write:{request_id:$id,handle:$h,source:"host_references",write_id:$wid,deadline_ms:5000,retire:{key:$k,revision:$rev}}}')"
}

# find NAME QUERY SOURCES_JSON [LIMIT]; sets ANS, NRES (count of results) and NREF (results of host_references)
find() {
    local n=$1 hv="H_$1"; nextid
    gw_send "$n" "$(jq -cn --arg id "$ID" --arg h "${!hv}" --arg q "$2" --argjson so "$3" --argjson lim "${4:-10}" \
        '{find:{request_id:$id,handle:$h,query:$q,sources:$so,limit:$lim,deadline_ms:5000}}')"
    NRES=$(printf '%s' "$ANS" | jq -r '(.results // []) | length' 2>/dev/null || echo '?')
    NREF=$(printf '%s' "$ANS" | jq -r '[(.results // [])[] | select(.source=="host_references")] | length' 2>/dev/null || echo '?')
}

# end_ NAME [SOURCE]
end_() {
    local n=$1 hv="H_$1"; nextid
    if [ -n "${2:-}" ]; then
        gw_send "$n" "$(jq -cn --arg id "$ID" --arg h "${!hv}" --arg s "$2" '{end:{request_id:$id,handle:$h,source:$s}}')"
    else
        gw_send "$n" "$(jq -cn --arg id "$ID" --arg h "${!hv}" '{end:{request_id:$id,handle:$h}}')"
    fi
}

gw_stop() {
    local n=$1 inv="GWIN_$1" outv="GWOUT_$1" pidv="GWPID_$1"
    eval "exec ${!inv}>&-"
    local rest
    while IFS= read -r -t 5 -u "${!outv}" rest; do printf '<< [%s] (late) %s\n' "$n" "$rest" >> "$W/transcript.txt"; done
    eval "exec ${!outv}<&-"
    wait "${!pidv}"; local st=$?
    printf '## gateway %s ended with status %s\n' "$n" "$st" >> "$W/transcript.txt"
    [ -n "${QUIET:-}" ] || printf '## gateway %s ended with status %s\n' "$n" "$st"
}

# row CASE ACT COUNT NOTE: one row of the result table
row() { printf '%s\t%s\t%s\t%s\n' "$1" "$2" "$3" "$4" >> "$S/table.tsv"; printf 'ROW\t%s\t%s\t%s\t%s\n' "$1" "$2" "$3" "$4"; }

# gw_batch NAME FILE_OF_LINES OUTFILE: write every line of the file, read as many answers; prints the seconds it took
gw_batch() {
    local n=$1 file=$2 out=$3 inv="GWIN_$1" outv="GWOUT_$1" count t0 t1 i=0 a
    count=$(wc -l < "$file")
    t0=$(date +%s%N)
    cat "$file" >&"${!inv}" &
    local catpid=$!
    : > "$out"
    while [ "$i" -lt "$count" ] && IFS= read -r -t 60 -u "${!outv}" a; do printf '%s\n' "$a" >> "$out"; i=$((i + 1)); done
    t1=$(date +%s%N)
    wait "$catpid"
    BATCH_S=$(awk -v a="$t0" -v b="$t1" 'BEGIN{printf "%.3f", (b-a)/1e9}')
    printf '## batch on %s: %s lines from %s, %s answers into %s, %s s\n' "$n" "$count" "$file" "$i" "$out" "$BATCH_S" >> "$W/transcript.txt"
}

# gw_step NAME FILE_OF_LINES OUTFILE: write one line, read its answer, then the next; prints the seconds it took
gw_step() {
    local n=$1 file=$2 out=$3 inv="GWIN_$1" outv="GWOUT_$1" t0 t1 line a i=0
    : > "$out"
    t0=$(date +%s%N)
    while IFS= read -r line; do
        printf '%s\n' "$line" >&"${!inv}"
        IFS= read -r -t 60 -u "${!outv}" a || a='<no answer>'
        printf '%s\n' "$a" >> "$out"; i=$((i + 1))
    done < "$file"
    t1=$(date +%s%N)
    STEP_S=$(awk -v a="$t0" -v b="$t1" 'BEGIN{printf "%.3f", (b-a)/1e9}')
    printf '## one at a time on %s: %s lines from %s into %s, %s s\n' "$n" "$i" "$file" "$out" "$STEP_S" >> "$W/transcript.txt"
}
