# Seat h317: c <command line> appends one command for the console and waits until the console has done it.
S=/data/tsw/tmp/h317.Qb7FF2
c() { printf '%s\n' "$*" >> $S/ctl/cmds.txt; local n; n=$(grep -c . $S/ctl/cmds.txt); local i=0; while [ "$(wc -l < $S/ctl/done.txt)" -lt "$n" ] && [ $i -lt ${CWAIT:-900} ]; do sleep 0.2; i=$((i+1)); done; }
last() { tail -n ${1:-40} /home/tsw/research/outside/h317/out/console.log; }
# m <session>: where the marker words stand in the newest conversation request of that session (the peer's own count).
m() { local who=${1%%-*}; jq -c 'select(.caller=="conversation") | {at:.at[11:19],bytes,n:.messages,total:.marks.total,system:.marks.system,messages:(.marks.messages|map({i,role,text,toolResult,toolUse}|with_entries(select(.value!=null and .value!={}))))}' $S/peer-$who/logs/$1.jsonl | tail -${2:-1}; }
# roster <jq filter>: the one who takes back edits the team's roster (the seat's own file, which its host follows).
roster() { local t; t=$(mktemp -p $S/team); jq -c "$1" $S/team/roster.json > $t && mv $t $S/team/roster.json; echo "$(date -u +%T.%3N) roster now: $(cat $S/team/roster.json)" | tee -a /home/tsw/research/outside/h317/out/console.log; }
hostlog() { tail -n ${2:-6} $S/team/host-$1.log | jq -c '{at:.at[11:23],what,value:(.value|tostring|.[0:260])}'; }
# mm <peer> <session>: as m, for a session whose requests another person's peer answers.
mm() { jq -c 'select(.caller=="conversation") | {at:.at[11:19],bytes,n:.messages,total:.marks.total,system:.marks.system,messages:(.marks.messages|map({i,role,text,toolResult,toolUse}|with_entries(select(.value!=null and .value!={}))))}' $S/peer-$1/logs/$2.jsonl | tail -${3:-1}; }
