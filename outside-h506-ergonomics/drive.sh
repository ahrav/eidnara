#!/bin/bash
# Drives one `eidnara-host gateway` process by hand, a line at a time, and prints each case with its answer line and
# the line of the gateway's log that holds its request id, in the form of the seat's test. The cases are version 1's.
# Usage: drive.sh <eidnara-host> <data root> <config home> <home> <key of a stored memory> <scratch dir> [gateway option...]
host=$1; root=$2; config=$3; home=$4; key=$5; scratch=$6; shift 6
log=$scratch/gateway.stderr; cases=$scratch/cases.tsv; : > "$cases"
coproc GW { env -i PATH=/usr/bin:/bin HOME="$home" XDG_CONFIG_HOME="$config" XDG_DATA_HOME="$root" "$host" gateway "$@" 2> "$log"; }
ask() { # ask <case name> <request id> <line>
  printf '%s\n' "$3" >&"${GW[1]}"
  IFS= read -r -t 70 answer <&"${GW[0]}" || answer='(no answer within 70 s)'
  printf '%s\t%s\t%s\n' "$1" "$2" "$answer" >> "$cases"
}
find_line() { printf '{"find":{"request_id":"%s","handle":"%s","query":"%s","sources":%s,"limit":8,"deadline_ms":%s}}' "$1" "$2" "$3" "$4" "$5"; }
read_line() { printf '{"read":{"request_id":"%s","handle":"%s","source":"%s","key":"%s","revision":1,"deadline_ms":5000}}' "$1" "$2" "$3" "$4"; }
ask "denied: a Find before Bind" a01 "$(find_line a01 no-binding-yet harbor '["memory"]' 5000)"
ask "denied: a Read before Bind" a02 "$(read_line a02 no-binding-yet memory "$key")"
ask "bound" a-bind '{"bind":{"request_id":"a-bind","versions":[1],"workspace":"ws-1","principal":"p-1","host_session":"s-1","sources":["memory","team_notes"],"operations":["find","read"]}}'
handle=$(tail -1 "$cases" | cut -f3 | jq -r .handle)
ask "denied: a Find under a handle of no binding" a03 "$(find_line a03 another-handle harbor '["memory"]' 5000)"
ask "denied: a Read under a handle of no binding" a04 "$(read_line a04 another-handle memory "$key")"
ask "denied: a Read of a source that Bind did not list" a05 "$(read_line a05 "$handle" other_notes "$key")"
ask "denied: a Read of a listed source that the build does not serve" a06 "$(read_line a06 "$handle" team_notes "$key")"
ask "denied: a Find of that unserved source alone" a07 "$(find_line a07 "$handle" harbor '["team_notes"]' 5000)"
ask "complete beside denied: a Find of memory and the unserved source" a08 "$(find_line a08 "$handle" harbor '["memory","team_notes"]' 5000)"
ask "no match: a Find whose term no record holds" a09 "$(find_line a09 "$handle" zebra '["memory"]' 5000)"
ask "match: a Find whose term two records hold" a10 "$(find_line a10 "$handle" harbor '["memory"]' 5000)"
ask "no term: a Find with an empty query" a11 "$(find_line a11 "$handle" '' '["memory"]' 5000)"
ask "content: a Read of a found pair" a12 "$(read_line a12 "$handle" memory "$key")"
ask "missing: a Read of a key that never was" a13 "$(read_line a13 "$handle" memory no-such-key)"
ask "a Find with a deadline of 1 ms" a14 "$(find_line a14 "$handle" harbor '["memory"]' 1)"
if [ -n "$STOP_DAEMON" ]; then
  # 900 Finds with a deadline of 1 ms in one write, then the daemon is stopped under the binding.
  for n in $(seq -w 0 899); do find_line "a15-$n" "$handle" harbor '["memory"]' 1; printf '\n'; done > "$scratch/flood.txt"
  cat "$scratch/flood.txt" >&"${GW[1]}"
  for n in $(seq -w 0 899); do IFS= read -r -t 70 answer <&"${GW[0]}"; printf '%s\n' "$answer"; done > "$scratch/flood.answers"
  printf '%s\t%s\t%s\n' "first of 900 Finds written at once, deadline 1 ms" a15-000 "$(sed -n 1p "$scratch/flood.answers")" >> "$cases"
  printf '%s\t%s\t%s\n' "last of 900 Finds written at once, deadline 1 ms" a15-899 "$(sed -n 900p "$scratch/flood.answers")" >> "$cases"
  env -i PATH=/usr/bin:/bin HOME="$home" XDG_CONFIG_HOME="$config" XDG_DATA_HOME="$root" "$host" stop > "$scratch/stop.out" 2> "$scratch/stop.err"
  ask "unavailable: the daemon was stopped under the binding" a16 "$(find_line a16 "$handle" harbor '["memory"]' 5000)"
fi
exec {GW[1]}>&-
wait "$GW_PID"; status=$?
printf '\n=== session: %s (exit status %s)\n' "pinned build of release 1, gateway options: ${*:-none}" "$status"
while IFS=$'\t' read -r name id answer; do
  printf 'CASE   %s\n  ANSWER %s\n' "$name" "$answer"
  line=$(grep -F "\"request_id\":\"$id\"" "$log" | head -1)
  printf '  LOG    %s\n' "${line:-(no line)}"
done < "$cases"
grep -v '"request_id"' "$log" | sed 's/^/OTHER  /'
