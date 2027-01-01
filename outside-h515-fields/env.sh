# seat h515: the environment of every command: a data root, a configuration home and a home of its own.
# BUILD names the program tree (tip or proto); ROOT names the data root's directory under the scratch directory.
S=/data/tsw/tmp/h515.PBlvGe
export XDG_DATA_HOME="$S/${ROOT:-k}" XDG_CONFIG_HOME="$S/cfg" HOME="$S/home"
prog="$S/${BUILD:-tip}/build/payload/bin/eidnara-host"
host() { "$prog" "$@"; }
KDB() { echo "$XDG_DATA_HOME/eidnara/context/kernel/kernel.sqlite"; }
W=/home/tsw/research/outside/records/runs.log
note() { echo "=== $* [$(date -u +%H:%M:%S)]" | tee -a $W; }
up() { host start --payload-dir "$S/${BUILD:-tip}/build" < /dev/null 2>&1 | jq -c '{command,ok,state,reason}' | tee -a $W; }
down() { host stop 2>&1 | jq -c '{command,ok,state,reason}' | tee -a $W; }
fresh() { case "$XDG_DATA_HOME" in "$S"/k*) ;; *) echo "refusing $XDG_DATA_HOME"; return 1;; esac
  down >/dev/null 2>&1; rm -rf "$XDG_DATA_HOME"; mkdir -m 700 "$XDG_DATA_HOME"; up; touch "$XDG_DATA_HOME/eidnara/portable-seeding.marker"; }
mem() { jq -c -n --arg s "$1" '{category:"RULE",summary:$s,rationale:"",source_kind:"user",lineage:"eidnara_memory"}'; }
# map <workspace> <directory>: the members of a mapped statement; own <workspace>: those of an unmapped one
map() { jq -c -n --arg w "$1" --arg d "$2" '{workspace:$w,directory:$d,existing_project:true}'; }
own() { jq -c -n --arg w "$1" '{workspace:$w,existing_project:false}'; }
# sput <members> <name> <text>; scorrect <members> <object_id> <revision> <text>: one seeding statement, its answer printed
sput() { local st; st=$(jq -c -n --argjson w "$1" --arg n "$2" --argjson m "$(mem "$3")" '$w + {write:{put:{name:$n,memory:$m}}}'); echo "\$ host gateway --seed '$st'" >> $W; host gateway --seed "$st" 2>&1 | tee -a $W; }
scorrect() { local st; st=$(jq -c -n --argjson w "$1" --arg o "$2" --argjson r "$3" --argjson m "$(mem "$4")" '$w + {write:{correct:{predecessor:{object_id:$o,revision:$r},memory:$m}}}'); echo "\$ host gateway --seed '$st'" >> $W; host gateway --seed "$st" 2>&1 | tee -a $W; }
# bm <workspace> <directory> [principal] [session]: a mapped Bind's members; bu <workspace> [principal] [session]: an unmapped one's
bm() { jq -c -n --arg w "$1" --arg d "$2" --arg p "${3:-alice}" --arg s "${4:-s-1}" '{versions:[1,2],workspace:$w,principal:$p,host_session:$s,sources:["memory"],operations:["find","read"],directory:$d,existing_project:true}'; }
bu() { jq -c -n --arg w "$1" --arg p "${2:-alice}" --arg s "${3:-s-1}" '{versions:[1,2],workspace:$w,principal:$p,host_session:$s,sources:["memory"],operations:["find","read"]}'; }
# answers <tag> <bind members> <keys file>: one gateway; a Find of "rule" and a Read of every kept pair; the answers (Bind's first) into $S/ans-<tag>.txt,
# whole into the log; prints one line: bound or refused, the Find's outcome and count, and the Reads by outcome word.
answers() { local tag=$1 bind=$2 keys=$3 ops=("find:rule") k r; while read -r k r; do ops+=("read:$k:$r"); done < "$keys"
  GWLOG="$S/gw-$tag.err" "$S/gw.sh" "$bind" "${ops[@]}" > "$S/last-$tag.gw"; cat "$S/last-$tag.gw" >> $W
  sed -n 's/^< //p' "$S/last-$tag.gw" > "$S/ans-$tag.txt"
  echo "  $tag: $(sed -n 1p "$S/ans-$tag.txt" | jq -c 'if .handle then {bound:true,version,scope} else {refusal} end') find=$(sed -n 2p "$S/ans-$tag.txt" | jq -c '[(.sources|map(.outcome)|join(",")), (.results|length)]') reads=$(sed -n '3,$p' "$S/ans-$tag.txt" | jq -r '.outcome // .refusal // "?"' | sort | uniq -c | tr -s ' ' | tr '\n' ';') sha256=$(sed -n '2,$p' "$S/ans-$tag.txt" | sha256sum | cut -c1-16) bytes=$(sed -n '2,$p' "$S/ans-$tag.txt" | wc -c)" | tee -a $W; }
cmpa () 
{ 
    if cmp -s <(sed -n '2,$p' "$S/ans-$1.txt") <(sed -n '2,$p' "$S/ans-$2.txt"); then
        echo "  cmp $1 $2: equal ($(sed -n '2,$p' "$S/ans-$1.txt" | wc -c) bytes)" | tee -a $W;
    else
        echo "  cmp $1 $2: DIFFER" | tee -a $W;
    fi
}
# keep <name>: a copy of the whole data root, made with the daemon stopped; back <name>: that copy put in the root's place, and the daemon started
keep() { down; rm -rf "$S/copy-$1"; cp -a "$XDG_DATA_HOME" "$S/copy-$1"; up; }
back() { down; rm -rf "$XDG_DATA_HOME"; cp -a "$S/copy-$1" "$XDG_DATA_HOME"; up; }
run() { echo "\$ $*" | sed "s|$S|\$S|g" | tee -a $W; "$@" 2>&1 | sed "s|$S|\$S|g" | tee -a $W; echo "  (exit ${PIPESTATUS[0]})" | tee -a $W; }
# the release builds: BUILD=rel (the tip's) or BUILD=relp (the prototype's) start with their manifest's digest
upr() { host start --payload-dir "$S/$BUILD/build" --payload-manifest-digest "$(cat "$S/$BUILD/digest")" < /dev/null 2>&1 | jq -c '{command,ok,state,reason}' | tee -a $W; }
# pirun <label> <working directory> <principal or -> <session id or -> <tool>=<json>...: one Pi process (the harness of the seat h454, pi-walk.ts); prints each result, cut, and logs it whole
pirun() { local label="$1" dir="$2" who="$3" sid="$4"; shift 4; note "$label (Pi in $dir, principal $who, session id $sid)" | sed "s|$S|\$S|g"; mkdir -p "$S/tmp"; ( cd /data/tsw/checkout/packages/e2e-tests && H515_PI_BASE="$S/pibase" TMPDIR="$S/tmp" PATH=/opt/node/line-24/bin:$PATH timeout 240 bun "$S/pi-walk.ts" "$XDG_DATA_HOME" "$dir" "$who" "$sid" "$@" 2> "$S/pi.err" ) | tee -a $W | tee "$S/pi.last" | jq -r '"   " + .tool + " " + (.input.action // .input.query // "") + " -> " + (.result | gsub("\n"; " | ") | .[0:420])'; [ -s "$S/pi.err" ] && tail -n 3 "$S/pi.err" | cut -c1-300; rm -rf "$S/tmp"/pi-e2e-* 2>/dev/null; }
