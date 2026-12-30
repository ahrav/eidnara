#!/usr/bin/env bash
# many.sh N: a host that holds N pointers (about 120 bytes of permitted metadata each) asks one question of them on
# today's road. The store keeps no pointer, so every pointer goes on a line of each question; a Find takes 1,024, so the
# host cuts its list, takes each part's best 32 and sends those winners once more. Prints the Finds, the bytes sent and
# the gateway's own time, and holds the last answer against a ranking that jq makes from the contract's sentences
# (more distinct terms first, then the lower key in byte order).
set -u
. /data/tsw/tmp/h360.eVDwVg/bin/env.sh
n=$1; out=$S/out/many-$n; mkdir -p "$out"
jq -cn --argjson n "$n" '[range($n)|{source:"host_records",key:("wiki/"+(.|tostring)),revision:(.+1),fields:["page \(.) of the port handbook","owner: port office",(if .%100==0 then "harbor schedule" elif .%7==0 then "harbor notes" else "tide table" end)]}]' > "$out/pointers.json"
jq -c '[.[]|{key,revision,terms:([("harbor","schedule") as $t | select(any(.fields[]; ascii_downcase|contains($t))) | $t]|length)}|select(.terms>0)]|sort_by([-.terms,.key])|.[:32]|map([.key,.revision])' "$out/pointers.json" > "$out/expected.json"
coproc GW { host gateway 2> "$out/gateway.err"; }
wfd=${GW[1]}; rfd=${GW[0]}
printf '%s\n' '{"bind":{"request_id":"b-1","versions":[2],"workspace":"ws-h360","principal":"engineer","host_session":"many","sources":["host_records"],"operations":["find"]}}' >&"$wfd"
IFS= read -r bound <&"$rfd"; handle=$(printf '%s' "$bound" | jq -r .handle)
finds=0; bytes=0; : > "$out/winners.jsonl"
ask() { # ask FILE-of-candidates -> answer in $out/answer
  finds=$((finds+1))
  jq -c --arg h "$handle" --arg id "many-$finds" '{find:{request_id:$id,handle:$h,query:"harbor schedule",sources:["host_records"],limit:32,deadline_ms:5000,candidates:.}}' "$1" > "$out/line"
  bytes=$((bytes+$(wc -c < "$out/line")))
  cat "$out/line" >&"$wfd"; IFS= read -r answer <&"$rfd"; printf '%s\n' "$answer" > "$out/answer"
}
if [ "$n" -le 1024 ]; then
  ask "$out/pointers.json"
else
  lo=0
  while [ "$lo" -lt "$n" ]; do
    jq -c --argjson lo "$lo" '.[$lo:$lo+1024]' "$out/pointers.json" > "$out/part.json"; ask "$out/part.json"
    jq -c '.results[]|[.key,.revision]' "$out/answer" >> "$out/winners.jsonl"; lo=$((lo+1024))
  done
  jq -c --slurpfile w "$out/winners.jsonl" '($w|map({(.[0]):true})|add // {}) as $keep | map(select($keep[.key]))' "$out/pointers.json" > "$out/final.json"
  ask "$out/final.json"
fi
eval "exec ${wfd}>&-"; wait "$GW_PID" 2>/dev/null
us=$(jq -s '[.[]|select(.event=="answered" and (.request_id|startswith("many")))|.duration_us]|add' "$out/gateway.err")
same=$(jq -n --slurpfile e "$out/expected.json" --slurpfile a "$out/answer" '($a[0].results|map([.key,.revision])) == $e[0]')
printf '%s pointers: %s Finds, %s bytes on the lines, %s microseconds in the gateway, last answer %s results, equal to the ranking made by hand: %s\n' "$n" "$finds" "$bytes" "$us" "$(jq '.results|length' "$out/answer")" "$same"
rm -f "$out/pointers.json" "$out/part.json" "$out/final.json" "$out/line"
