# First walk by hand: Bind, offer, work on the tip build. Writes every line to $S/runs/walk1.log
. /data/tsw/tmp/h501.VQAItW/env.sh
log=$S/runs/walk1.log; : > $log
coproc GW { env -i PATH="$PATH" HOME="$S/home2" XDG_CONFIG_HOME="$S/cfg2" XDG_DATA_HOME="$S/r2" "$S/tip/package/payload/bin/eidnara-host" gateway 2>>$S/runs/walk1.err; }
send() { echo ">> $1" >> $log; echo "$1" >&"${GW[1]}"; IFS= read -r -t 20 ans <&"${GW[0]}"; echo "<< $ans" >> $log; }
send '{"bind":{"request_id":"b-1","versions":[1,2],"workspace":"notes-app","principal":"ada","host_session":"chat-1","sources":["memory"],"operations":["find","read","write","capture","infer"]}}'
h=$(echo "$ans" | jq -r .handle)
send '{"capture":{"request_id":"c-1","handle":"'"$h"'","deadline_ms":5000,"offer":{"parts":[{"id":"m-1","by":"user","text":"From now on, always write dates as day, month, year in this project."},{"id":"m-2","by":"assistant","text":"Understood. I will write dates as day, month, year."}]}}}'
send '{"capture":{"request_id":"c-2","handle":"'"$h"'","deadline_ms":5000,"work":{}}}'
echo "$ans" > $S/runs/walk1-work.json
eval "exec ${GW[1]}>&-"
wait $GW_PID; echo "gateway exit=$?" >> $log
