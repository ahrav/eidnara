# The seat's shell for one person: lib.sh <person>. A person is a HOME, a data root, a configuration directory and a TMPDIR of its own.
S=/data/tsw/tmp/h457.uzp8jB
REC=/home/tsw/research/outside/h457/rec
person=$1
export PATH=/opt/node/line-24/bin:$S/inst/node_modules/.bin:/usr/local/bin:/usr/bin:/bin
export HOME=$S/$person/home XDG_DATA_HOME=$S/$person/data XDG_CONFIG_HOME=$S/$person/config TMPDIR=$S/$person/tmp
mkdir -p "$HOME" "$XDG_CONFIG_HOME" "$TMPDIR"; [ -d "$XDG_DATA_HOME" ] || mkdir -m 700 "$XDG_DATA_HOME"
HOST=$S/inst/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host
T=$REC/$person.transcript
# run <label> <command...>: the command, its standard output, its standard error and its status, appended to the person's transcript and shown.
run() {
  local label=$1; shift
  local out err st
  out=$(mktemp "$TMPDIR/out.XXXXXX"); err=$(mktemp "$TMPDIR/err.XXXXXX")
  env -i PATH="$PATH" HOME="$HOME" XDG_DATA_HOME="$XDG_DATA_HOME" XDG_CONFIG_HOME="$XDG_CONFIG_HOME" TMPDIR="$TMPDIR" LANG=C.UTF-8 "$@" > "$out" 2> "$err"; st=$?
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
