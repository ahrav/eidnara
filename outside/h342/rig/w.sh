# Seat h342: sourced by each step of the walk. rec <note> <command...> runs a command, prints it and appends it,
# its output and its exit status to out/walk.log. snap <name> dumps both stores; cmpd <a> <b> lays two dumps side by side.
S=/data/tsw/tmp/h342.zRFFH2
A=$S/w/alpha; B=$S/w/beta
LOG=$S/out/walk.log
cd $S/rig
note() { printf '\n## %s  [%s]\n' "$*" "$(date -u +%H:%M:%S)" | tee -a $LOG; }
rec() {
  printf '$ %s\n' "$*" | sed "s|$S|\$S|g" | tee -a $LOG
  "$@" 2>&1 | sed "s|$S|\$S|g" | tee -a $LOG
  local rc=${PIPESTATUS[0]}
  printf '(exit %s)\n' "$rc" | tee -a $LOG
}
host() { local root=$1; shift; rec ./host.sh $root "$@"; }
st() { ./st.sh "$1"; }
stl() { printf '> %s\n' "$1" | cut -c1-400 | tee -a $LOG; ./st.sh "$1" | tee -a $LOG; }
snap() { /usr/bin/bun dump.ts $S/d/${2:-r1} $S/out/dumps/$1.jsonl | tee -a $LOG; }
cmpd() { printf 'cmp %s %s\n' "$1" "$2" | tee -a $LOG; /usr/bin/bun cmp.ts $S/out/dumps/$1.jsonl $S/out/dumps/$2.jsonl $S/out/dumps/$1--$2.diff | tee -a $LOG; }
say() { stl "{\"op\":\"say\",\"label\":\"$1\",\"text\":\"$2\"}"; }
sayasync() { stl "{\"op\":\"say\",\"label\":\"$1\",\"text\":\"$2\",\"wait\":false}"; }
result() { stl "{\"op\":\"result\",\"label\":\"$1\"}"; }
told() { stl "{\"op\":\"told\",\"label\":\"$1\"}"; }
hold() { st "{\"op\":\"hold\",\"lane\":\"$1\",\"kind\":\"$2\",\"on\":$3}" > /dev/null; echo "hold $1 $2 $3" | tee -a $LOG; }
reqs() { printf 'requests of %s under %s\n' "$1" "$2" | tee -a $LOG; st "{\"op\":\"reqs\",\"lane\":\"$1\",\"cell\":\"$2\"}" | jq -c '.[] | [.i,.at,.caller,.block,.last[-90:],.reply[0:110]]' | tee -a $LOG; }
probe() { ./probe.sh "$@" | tee -a $LOG; }
