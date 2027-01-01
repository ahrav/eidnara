#!/bin/bash
# Outside seat h582 (use, ergonomics; O3.2). Drives one `eidnara-host gateway` process a line at a time and keeps, for
# each case, the line as sent, the answer line and the gateway's log line on standard error that holds its request id.
# Usage: drive.sh <eidnara-host> <data root> <config home> <home> <cases.tsv> <out prefix> [gateway option...]
# A case is one line `id<TAB>name<TAB>request line`; `@ID@` stands for the id and `@H@` for the handle that the last
# bound Bind of the session answered. Lines that begin with `#` are skipped, and a line whose id is `!stop` stops the
# daemon of the data root at that place.
host=$1; root=$2; config=$3; home=$4; cases=$5; out=$6; shift 6
log=$out.gateway.stderr; tsv=$out.answers.tsv; : > "$tsv"
coproc GW { env -i PATH=/usr/bin:/bin HOME="$home" XDG_CONFIG_HOME="$config" XDG_DATA_HOME="$root" "$host" gateway "$@" 2> "$log"; }
handle=no-binding-yet
while IFS=$'\t' read -r id name line; do
  if [ "$id" = '!stop' ]; then env -i PATH=/usr/bin:/bin HOME="$home" XDG_CONFIG_HOME="$config" XDG_DATA_HOME="$root" "$host" stop > "$out.stop.out" 2> "$out.stop.err"; continue; fi
  case $id in ''|'#'*) continue ;; esac
  line=${line//@H@/$handle}; line=${line//@ID@/$id}
  printf '%s\n' "$line" >&"${GW[1]}"
  IFS= read -r -t 70 answer <&"${GW[0]}" || answer='(no answer: the gateway had ended, or 70 s passed)'
  h=$(printf '%s' "$answer" | jq -r '.handle // empty' 2>/dev/null)
  [ -n "$h" ] && handle=$h
  printf '%s\t%s\t%s\t%s\n' "$id" "$name" "$line" "$answer" >> "$tsv"
done < "$cases"
exec {GW[1]}>&-
wait "$GW_PID"; status=$?
printf '%s\n' "$status" > "$out.status"
# The table: id, name, answer with the request id and the handle taken out, log line with the id and the two times taken out.
while IFS=$'\t' read -r id name line answer; do
  logline=$(grep -F "\"request_id\":\"$id\"" "$log" | head -1)
  a=$(printf '%s' "$answer" | sed -e "s/\"request_id\":\"$id\",\{0,1\}//" -e 's/"handle":"[0-9a-f]\{64\}"/"handle":"<handle>"/')
  l=$(printf '%s' "$logline" | sed -e "s/\"request_id\":\"$id\",\{0,1\}//" -e 's/"duration_us":[0-9]*/"duration_us":N/' -e 's/"wait_us":[0-9]*/"wait_us":N/')
  printf '%s\t%s\t%s\t%s\n' "$id" "$name" "$a" "${l:-(no line)}"
done < "$tsv" > "$out.table.tsv"
grep -v '"request_id"' "$log" > "$out.other-log-lines.txt"
exit 0
