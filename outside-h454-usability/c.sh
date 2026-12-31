# seat h454: c "<title>" <gw.sh arguments>: one case, written to the walk's log as well
W=~/research/outside/walk.log
S=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
B='"sources":["memory"],"operations":["find","read"]'
c() { echo "=== $1 [$(date -u +%H:%M:%S)]" | tee -a $W; shift; "$S/gw.sh" "$@" 2>&1 | tee -a $W; }
note() { echo "=== $* [$(date -u +%H:%M:%S)]" | tee -a $W; }
# cc: as c, but prints to the terminal one short line an answer; the whole lines stand in the log
cond() { while IFS= read -r line; do case "$line" in
  '=== '*|'gateway exit='[1-9]*) echo "$line" ;;
  '< {'*) printf '%s\n' "${line#< }" | jq -r 'if .refusal then "   refused: \(.refusal)" elif .handle then "   bound v\(.version) scope=\(.scope|tojson)" elif .results then "   find \(.request_id): \(.sources|map(.outcome + (if .gap then "/"+.gap else "" end) + (if .freshness then "/"+.freshness else "" end))|join(",")) results=\(.results|map(.key[4:10] + "@" + (.revision|tostring) + (if .provenance then "(" + .provenance.scope + (if .provenance.author then ":"+.provenance.author else "" end) + ")" else "" end))|join(" "))" elif .outcome then "   read \(.request_id): \(.outcome) \(.content.summary // "") \(if .key then "key="+.key[4:10]+"@"+(.revision|tostring) else "" end)" else "   other: \(tojson)" end' 2>/dev/null || echo "   ? $line" ;;
  '< '*) echo "   $line" ;;
esac; done; }
cc() { c "$@" | cond; }
m() { jq -c -n --arg w "$1" --arg d "$2" --arg p "${3:-alice}" --arg s "${4:-s-1}" --argjson v "${5:-[1,2]}" '{versions:$v,workspace:$w,principal:$p,host_session:$s,sources:["memory"],operations:["find","read"],directory:$d,existing_project:true}'; }
u() { jq -c -n --arg w "$1" --arg p "${2:-alice}" --arg s "${3:-s-1}" --argjson v "${4:-[1,2]}" '{versions:$v,workspace:$w,principal:$p,host_session:$s,sources:["memory"],operations:["find","read"]}'; }
