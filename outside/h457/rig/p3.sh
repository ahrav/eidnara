# The seat's shell for the person p3 (a HOME of its own, Pi 1.10.0 over the scripted peer, h303's env.sh): source p1.sh
S=/data/tsw/tmp/h457.uzp8jB
source $S/rig/env.sh p3
T=/home/tsw/research/outside/h457/rec/p3.transcript
HOST=$HOME/eidnara-install/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host
DATA=$HOME/.local/share
SCAN=/home/tsw/research/outside/h457/rig/scan.sh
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
    printf -- '--- stderr\n'; cat "$err"
    printf -- '--- status %s\n' "$st"
  } | tee -a "$T"
  LAST_OUT=$(cat "$out"); LAST_ERR=$(cat "$err"); LAST_ST=$st
  rm -f "$out" "$err"
  return $st
}
st() { run "$1" "$HOST" search status > /dev/null; echo "$1 $(date -u +%H:%M:%S) $(echo "$LAST_OUT" | jq -c '{state:.record.state, attempt:.record.attempt_id, cause:.record.cause, admission:.admission, blocked:.progress.blocked, cp:.progress.checkpoint, tip:.progress.tip, rebuilds:.progress.rebuilds}' | cut -c1-700)"; }
