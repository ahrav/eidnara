# h228: shell helpers that speak to the release build's gateway as a host does.
S=/data/tsw/tmp/h228.Oz1fgm
host() { local org=$1; shift; $S/host.sh "$org" "$@"; }
# gw_open <org> [gateway args]: one gateway process as a coprocess
gw_open() { local org=$1; shift; coproc GW { $S/host.sh "$org" gateway "$@" 2>>$S/gw-stderr.log; }; }
# gw <line>: send one request line, print the one answer line
gw() { printf '%s\n' "$1" >&"${GW[1]}"; local line; IFS= read -r -t 40 line <&"${GW[0]}" && printf '%s\n' "$line"; }
gw_close() { local pid=$GW_PID; eval "exec ${GW[1]}>&-"; wait "$pid" 2>/dev/null; }
# bind_line <versions-json> <workspace> <principal> <host_session> [directory]: with a directory the Bind maps it
bind_line() {
  if [ $# -ge 5 ]; then
    jq -cn --argjson v "$1" --arg w "$2" --arg p "$3" --arg s "$4" --arg d "$5" '{bind:{request_id:"b",versions:$v,workspace:$w,principal:$p,host_session:$s,sources:["memory"],operations:["find","read"],directory:$d,existing_project:true}}'
  else
    jq -cn --argjson v "$1" --arg w "$2" --arg p "$3" --arg s "$4" '{bind:{request_id:"b",versions:$v,workspace:$w,principal:$p,host_session:$s,sources:["memory"],operations:["find","read"]}}'
  fi
}
find_line() { jq -cn --arg h "$1" --arg q "$2" '{find:{request_id:"f",handle:$h,query:$q,sources:["memory"],limit:8,deadline_ms:5000}}'; }
read_line() { jq -cn --arg h "$1" --arg k "$2" --argjson r "$3" '{read:{request_id:"r",handle:$h,source:"memory",key:$k,revision:$r,deadline_ms:5000}}'; }
# seed_put <org> <workspace> <name> <summary> [directory] [author] [own]
seed_put() {
  local org=$1 w=$2 n=$3 t=$4 d=${5:-} a=${6:-} own=${7:-}
  local st
  st=$(jq -cn --arg w "$w" --arg n "$n" --arg t "$t" --arg d "$d" --arg a "$a" --arg own "$own" '
    {workspace:$w, existing_project:($d!=""), write:{put:{name:$n,memory:{category:"FACT",summary:$t,rationale:"",source_kind:"assistant",lineage:"eidnara_memory"}}}}
    + (if $d!="" then {directory:$d} else {} end)
    + (if $a!="" then {author:$a} else {} end)
    + (if $own!="" then {own:($own=="true")} else {} end)')
  host "$org" gateway --seed "$st"
}
# probe <org> <versions-json> <workspace> <principal> <session> <query> [directory]: Bind, then Find; prints the bind's outcome and the keys found
probe() {
  local org=$1 v=$2 w=$3 p=$4 s=$5 q=$6
  gw_open "$org"
  local b
  if [ $# -ge 7 ]; then b=$(gw "$(bind_line "$v" "$w" "$p" "$s" "$7")"); else b=$(gw "$(bind_line "$v" "$w" "$p" "$s")"); fi
  local h; h=$(printf '%s' "$b" | jq -r '.handle // empty')
  if [ -z "$h" ]; then printf 'BIND %s\n' "$b"; gw_close; return; fi
  local f; f=$(gw "$(find_line "$h" "$q")")
  printf 'BIND version=%s scope=%s FIND %s\n' "$(printf '%s' "$b" | jq -c .version)" "$(printf '%s' "$b" | jq -c .scope)" "$(printf '%s' "$f" | jq -c '{results:[.results[]?|.key], sources:[.sources[]?|{outcome,gap}], refusal}')"
  gw_close
}
# tool_find <org> <bind-object-json> <query>: launch the tool mode, call memory_find once; prints exit status, the call's structured answer and the launch's stderr log
tool_find() {
  local org=$1 bind=$2 q=$3 out err st
  err=$(mktemp $S/tool-err.XXXXXX)
  out=$( { printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"h228","version":"0"}}}' '{"jsonrpc":"2.0","method":"notifications/initialized"}' "$(jq -cn --arg q "$q" '{jsonrpc:"2.0",id:2,method:"tools/call",params:{name:"memory_find",arguments:{query:$q,sources:["memory"],limit:8}}}')"; } | $S/host.sh "$org" gateway --tools "$bind" 2>"$err"); st=$?
  printf 'TOOL exit=%s answer=%s\n' "$st" "$(printf '%s\n' "$out" | jq -c 'select(.id==2) | .result.structuredContent | {results:[.results[]?|.key], sources:[.sources[]?|.outcome], refusal}' 2>/dev/null)"
  printf 'TOOL-LOG %s\n' "$(head -c 600 "$err" | tr '\n' '|')"
  rm -f "$err"
}
# tool_bind <workspace> <principal> <session> [directory]: the launch's bind object (version 1, as the README's launch)
tool_bind() {
  if [ $# -ge 4 ]; then jq -cn --arg w "$1" --arg p "$2" --arg s "$3" --arg d "$4" '{request_id:"launch",versions:[1],workspace:$w,principal:$p,host_session:$s,sources:["memory"],operations:["find","read"],directory:$d,existing_project:true}'
  else jq -cn --arg w "$1" --arg p "$2" --arg s "$3" '{request_id:"launch",versions:[1],workspace:$w,principal:$p,host_session:$s,sources:["memory"],operations:["find","read"]}'; fi
}
