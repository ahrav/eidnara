# Seat h498: the shell of one person (a HOME of its own, Pi 1.10.0 over the scripted peer): source p.sh <person>
S=/data/tsw/tmp/h498.fuS1du
source $S/rig/env.sh "$1"
P=$1
T=/home/tsw/research/outside/h498/rec/$P.transcript
HOST=$HOME/eidnara-install/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host
DATA=$HOME/.local/share
CFG=$HOME/.config/eidnara/eidnara.jsonc
SHOP=$HOME/work/shop
# run <label> <command...>: the command, its output and its status, appended to the transcript and shown.
run() {
  local label=$1; shift
  local out err st
  out=$(mktemp "$TMPDIR/out.XXXXXX"); err=$(mktemp "$TMPDIR/err.XXXXXX")
  "$@" > "$out" 2> "$err"; st=$?
  {
    printf '\n## %s  [%s UTC]\n$' "$label" "$(date -u +%H:%M:%S)"
    printf ' %q' "$@"; printf '\n'
    printf -- '--- stdout\n'; cat "$out"
    printf -- '--- stderr\n'; grep -v 'Ignoring extra certs' "$err"
    printf -- '--- status %s\n' "$st"
  } | tee -a "$T"
  LAST_OUT=$(cat "$out"); LAST_ERR=$(cat "$err"); LAST_ST=$st
  rm -f "$out" "$err"
  return $st
}
# walk <label> <args of w.ts...>: one Pi session, recorded in the transcript.
owalk() {
  local label=$1; shift
  WALK_PERSON=$P run "opencode:$label" /usr/bin/bun $S/rig/ow.ts "$label" "$@"
}
walk() {
  local label=$1; shift
  WALK_PERSON=$P run "pi:$label" /usr/bin/bun $S/rig/w.ts "$label" "$@"
}
saw() { WALK_PERSON=$P run "model-saw:$1" /usr/bin/bun $S/rig/saw.ts "$1" "$P"; }
