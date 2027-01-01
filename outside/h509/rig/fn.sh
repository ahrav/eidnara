# Functions of seat h509's walk, sourced by each stage: cc <cell> <CALL line or prompt>; pi <cell> <line>...; said <cell>
S=/data/tsw/tmp/h509.sBC2w0
P=$S/p/tidepool
HOSTBIN=$S/i/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host
SHIP=mem_4dfb8557d914122306b9807533f51ecf
LINT=mem_5bca5dc4c7cd92870d909c7862572c5e
KELP=mem_37baae3c7e3038831837d1edd373a410
HERON=mem_1ef08bfe264dabf2a694b261b7b4a83c
W=mcp__eidnara__memory_write
F=mcp__eidnara__memory_find
R=mcp__eidnara__memory_read
cc() { bash $S/rig/cc-run.sh "$1" "${CC_DIR:-$P}" "$2" > $S/out/$1.txt 2>&1; echo "[$1] $(sed -n '2,$p' $S/out/$1.txt | grep -v '^== ' | tr '\n' ' ' | cut -c1-${CUT:-700})"; }
pi() { local cell=$1; shift; (cd $S/rig && timeout 280 /usr/bin/bun pi-run.ts "$cell" "${PI_DIR:-$P}" "$@" > $S/out/$cell.txt 2>&1); echo "[$cell] done $(date -u +%T)"; }
pisaid() { jq -r 'select(.typed) | "  typed: \(.typed[0:160])\n  -> \((.agent // (.surface|tostring))[0:'${CUT:-900}'])"' $S/out/$1.txt; }
person() { (source $S/rig/person-env.sh; cd $P && "$@" 2>&1 | sed 's/\x1b\[[0-9;?]*[A-Za-z]//g' | grep -v '^\s*$' | head -${LINES_KEPT:-6}); }
handed() { jq -r 'select(.body) | .body.messages[-1].content | if type=="array" then (.[] | select(.type=="tool_result") | (.content|tostring)) else empty end' $S/peer-a/logs/$1.jsonl | tail -1; }
