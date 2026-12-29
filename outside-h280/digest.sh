#!/bin/sh
# Seat h280: one cell in a few lines, for the table. Usage: RUNS=<dir> outside-h280/digest.sh <cell>...
for cell in "$@"; do
    out=$RUNS/$cell
    act=$(cat "$out/act-time.txt" 2>/dev/null)
    [ -z "$act" ] && { echo "=== $cell: no act recorded"; continue; }
    echo "=== $cell  act $(echo "$act" | cut -c12-23)  $(grep -c . "$out/timeline.txt") notes; $(grep "NOT REACHED\|stopped (SIG\|second time\|opened again\|reachable again" "$out/timeline.txt" | cut -c14-110 | tr '\n' ';')"
    jq -r --arg act "$act" '
      def t(x): if x == null then null else ((x | sub("\\.[0-9]+Z$"; "Z") | fromdateiso8601) + ((x | capture("\\.(?<f>[0-9]+)Z$").f | tonumber) / 1000)) end;
      def rel(x): if x == null then "-" else ((t(x) - t($act)) * 10 | round / 10 | tostring) end;
      select(.seq > 0 and .outcome != "arrived" and .outcome != "silent_net_down_begin")
      | select((t(.end) - t($act)) > -3)
      | "  \(.seq) \(.door) \(.purpose) \(.outcome) [\(rel(.start)) .. \(rel(.end))] in=\(.statedInput) out=\(.statedOutput)\(if .resendOfSeq then " RESEND-OF-" + (.resendOfSeq|tostring) else "" end)\(if .model and (.model | test("haiku") | not) then " model=" + .model else "" end)"' "$out/meter.jsonl"
    jq -r -s 'group_by(.seq)[] | select(length == 1 and (.[0].outcome == "arrived" or .[0].outcome == "silent_net_down_begin")) | .[0] | "  \(.seq) \(.door) \(.purpose) NEVER ENDED (\(.outcome))"' "$out/meter.jsonl"
    for s in before after-3s settled reopened later later3; do
        f=$out/screen-$s.txt
        [ -f "$f" ] || continue
        printf '  [%s] ' "$s"
        grep -v "ballast words\|^[─ ]*$\|▀▀▀\|^  ┃ *$\|tmux extended-keys\|~/work\|LSP\|/data/tsw/tmp/opencode-e2e-[a-z0-9]*$\|Seat h244\|^ *Context$\|^ *┃ *Context$" "$f" | tail -5 | sed 's/  */ /g' | cut -c1-150 | tr '\n' '|'
        echo
    done
    for l in settled later later3; do
        f=$out/ledger-$l.json
        [ -f "$f" ] || continue
        jq -r --arg l "$l" '.sessions | to_entries[] | "  {\($l)} \(.key[0:13]) seg=\(.value.history_segment_count) cap=\(.value.captureStatus | if .h280_error then "ERR" else "c\(.completed)/f\(.failed)/p\(.pending)" end) \(.value.statusLines[1:-1] | join(" / ") | .[0:160])"' "$f" 2>/dev/null
    done
    for p in after-3s settled; do
        [ -f "$out/processes-$p.txt" ] && echo "  <$p> $(sed 's|/data/tsw/tmp/[^ ]*/||g; s|--state-root.*||' "$out/processes-$p.txt" | awk '{print $1 ":" $3 ":" $5}' | tr '\n' ' ')"
    done
    [ -f "$out/left-processes.txt" ] && echo "  <left at end> $(cut -c1-100 "$out/left-processes.txt" | tr '\n' ';')"
done
