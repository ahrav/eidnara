#!/bin/bash
# A tip gateway bound for 90 seconds with 60 Finds: the copies of the key in its image at 2 s, 30 s, 60 s and 90 s.
SCR=$(cat ~/research/outside/scratch-path.txt); cd "$SCR" || exit 1
rm -f gwlong.in; mkfifo gwlong.in
env -i HOME="$SCR/home-t" XDG_CONFIG_HOME="$SCR/cfg-t" XDG_DATA_HOME="$SCR/t2" PATH=/usr/bin:/bin "$SCR/payload-tip-rel/payload/bin/eidnara-host" gateway < gwlong.in > logs/gwlong.out 2> logs/gwlong.err &
pid=$!; exec 7> gwlong.in
printf '%s\n' '{"bind":{"request_id":"b1","versions":[1],"workspace":"ws-a","principal":"alice","host_session":"hs-1","sources":["memory"],"operations":["find","read"]}}' >&7
sleep 2
handle=$(head -1 logs/gwlong.out | jq -r '.handle // empty')
scan() { echo "at $1 s, $2 Finds sent: $("$SCR/scope_probe.rel" memscan "$pid" "$SCR/t2/eidnara/run/connection.json" 2>&1 | tail -1)"; }
scan 2 0
n=0
for mark in 30 60 90; do
  for i in $(seq 1 20); do n=$((n+1)); printf '{"find":{"request_id":"f%s","handle":"%s","query":"alpha beta %s","sources":["memory"],"limit":4,"deadline_ms":2000}}\n' "$n" "$handle" "$n" >&7; sleep 1.4; done
  scan "$mark" "$n"
done
exec 7>&-; wait "$pid"; echo "answers: $(grep -c . logs/gwlong.out) lines; exit $?"; rm -f gwlong.in
