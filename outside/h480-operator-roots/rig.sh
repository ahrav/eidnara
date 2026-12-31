# rig.sh: the two organizations of the outside seat h480, sourced by each run script.
# One uid; each organization has a HOME and a data root of its own; the operator's login has a third HOME whose
# default root ($HOME/.local/share) is "the default root" of the README's sentence.
S=/data/tsw/tmp/h480.vCUihk
I=$S/install
HOSTBIN=$I/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host
BASEPATH=/opt/node/line-24/bin:$I/node_modules/.bin:/usr/local/bin:/usr/bin:/bin
# as <who> <command...>: who is acme, globex (HOME and XDG_DATA_HOME of that organization),
#   login (the operator's own HOME, no XDG_DATA_HOME: the default root),
#   acme-noxdg / globex-noxdg (the organization's HOME, the variable left out),
#   acme-as-globex (acme's HOME with globex's XDG_DATA_HOME: the other organization's root), globex-as-acme.
as() {
  local who="$1"; shift
  case "$who" in
    acme)   env -i PATH="$BASEPATH" HOME="$S/acme" XDG_DATA_HOME="$S/acme/data" "$@" ;;
    globex) env -i PATH="$BASEPATH" HOME="$S/globex" XDG_DATA_HOME="$S/globex/data" "$@" ;;
    login)  env -i PATH="$BASEPATH" HOME="$S/login" "$@" ;;
    acme-noxdg)   env -i PATH="$BASEPATH" HOME="$S/acme" "$@" ;;
    globex-noxdg) env -i PATH="$BASEPATH" HOME="$S/globex" "$@" ;;
    acme-as-globex) env -i PATH="$BASEPATH" HOME="$S/acme" XDG_DATA_HOME="$S/globex/data" "$@" ;;
    globex-as-acme) env -i PATH="$BASEPATH" HOME="$S/globex" XDG_DATA_HOME="$S/acme/data" "$@" ;;
    login-as-acme) env -i PATH="$BASEPATH" HOME="$S/login" XDG_DATA_HOME="$S/acme/data" "$@" ;;
    login-as-globex) env -i PATH="$BASEPATH" HOME="$S/login" XDG_DATA_HOME="$S/globex/data" "$@" ;;
    *) echo "rig: unknown who $who" >&2; return 99 ;;
  esac
}
# run <who> <command...>: prints the command line as typed, then stdout and stderr apart, then the exit status.
run() {
  local who="$1"; shift
  local out err st
  out=$(mktemp "$S/out.XXXXXX"); err=$(mktemp "$S/err.XXXXXX")
  as "$who" "$@" >"$out" 2>"$err" </dev/null; st=$?
  echo "### [$who] $(printf '%s ' "$@" | sed "s|$I/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/||g; s|$I/node_modules/.bin/||g")"
  echo "--- stdout ($(wc -c <"$out") bytes)"; cat "$out"
  echo "--- stderr ($(wc -c <"$err") bytes)"; cat "$err"
  echo "--- exit $st"
  rm -f "$out" "$err"
  return $st
}
# count <word>: files under each root that hold the word (grep -rlaF), as "root: n files".
count() {
  local word="$1" root
  for root in "$S/acme/data" "$S/globex/data" "$S/login/.local/share"; do
    [ -d "$root" ] && echo "$word under ${root#$S/}: $(grep -rlaF -- "$word" "$root" 2>/dev/null | wc -l) files"
  done
}
