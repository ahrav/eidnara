# Seat h375: helpers of the walk. Sourced behind env.sh. Every value is written out.
# ROOT names the data root and GW the gateway's program of the build under test; both are set by the caller:
#   pinned build: ROOT=$contract/data            GW=$contract/build/payload/bin/eidnara-host
#   tip build:    ROOT=$S/tip/data               GW=$TIPHOST
R=/data/tsw/tmp/h375.Hpt5ex/bin/resumed_task-tip
OUT=${OUT2:-$S/out}
mkdir -p "$OUT" "${ST:-$S/state}"

# run <program> [args]: one product process with the walk's environment and the data root ROOT.
run() { HOME="$S/home" XDG_CONFIG_HOME="$S/home/.config" XDG_DATA_HOME="$ROOT" "$@"; }

# half <tag> [--principal name] <state file> <directory> <query>: one start of the example; keeps what it printed.
half() {
  local tag=$1; shift
  run "$R" "$@" "$GW" gateway < /dev/null > "$OUT/$tag.out" 2> "$OUT/$tag.err"
  local rc=$?
  echo "$rc" > "$OUT/$tag.rc"
  echo "[$tag] exit=$rc"
  echo "[$tag] stdout: $(cat "$OUT/$tag.out")"
  grep -v '^{"event"' "$OUT/$tag.err" | sed "s/^/[$tag] stderr: /"
  grep '^{"event"' "$OUT/$tag.err" | jq -c '[.request_id, .outcome]' | tr '\n' ' ' | sed "s/^/[$tag] gateway log: /"
  echo
}

# seed <tag> <statement>: one seeding statement; keeps what it printed.
seed() {
  local tag=$1; shift
  run "$GW" gateway --seed "$1" > "$OUT/$tag.seed" 2> "$OUT/$tag.seed.err"
  echo "[$tag] seed exit=$? $(cat "$OUT/$tag.seed") $(cat "$OUT/$tag.seed.err")"
}
