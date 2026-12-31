#!/bin/bash
# Outside seat h414: one joint run on a real build, in a cell of its own that goes when the run has ended.
#   cell.sh <release|version-2|/a/case/directory> <provider> <interface|program|program-varied> <records dir> [program word...]
# Providers:
#   pinned        the pinned build of release 1, as `BuildProvider::from_release` unpacks and starts it
#   pinned-place  that build as the README's first block unpacked it (H414_CONTRACT names the directory), behind a
#                 launcher of this script's own that runs each `gateway` call but `gateway --seed` through the
#                 client's program, with the start arguments of that block
#   package       a release build of the checkout with the production payload of the README's Install
#   package-place that build with the client's program in the gateway's place
#   tip           the build of the checkout (target/debug/eidnara-host) with a development payload and the launcher
#                 that the daemon crate's own lane uses (the test seeder for `gateway --seed`)
#   tip-place     that build with the client's program in the gateway's place
#   tip-own       that build with its own program as the launcher: its own `gateway --seed` and no test seeder
# H414_NAME names the records where the default, <directory>.<provider>.<road>, does not serve. The report goes to
# <records dir>/<name>.json, the run's words to <name>.log, the program's own record to <name>.filter.log, and the
# launcher's text and digest to <name>.launcher.txt and <name>.launcher.sha256.
set -u
PATH=/opt/node/line-24/bin:$PATH
directory=$1 provider=$2 road=$3 records=$4; shift 4
checkout=$(cd "$(dirname "$0")/../../.." && pwd)
host=$checkout/target/debug/eidnara-host
seeder=$checkout/target/debug/examples/test_seeder
here=$(cd "$(dirname "$0")" && pwd)
bun=$(command -v bun)
cell=$(mktemp -d "${H414_CELLS:?}/c.XXXXXX") || exit 3
chmod 700 "$cell"; mkdir -m 700 "$cell/data" "$cell/pipes"
name=${H414_NAME:-$directory.$provider.$road}
rm -f "$records/$name.filter.log"; export H414_FILTER_LOG=$records/$name.filter.log
export H414_DATA=$cell/data H414_PIPES=$cell/pipes H414_REPOSITORY=$checkout
export H414_HOST_REVISION=${H414_HOST_REVISION:-h414-filter}
quoted() { printf "'%s'" "$1"; }
# The lines of a launcher that run a `gateway` call, but a seeding one, through the client's program over `$1`.
through_program() {
  printf 'if [ "$1" = gateway ] && [ "$2" != --seed ]; then\n'
  printf '  export H414_FILTER_LOG=%s H414_END_WITH_GATEWAY=%s\n' "$(quoted "$H414_FILTER_LOG")" "$(quoted "${H414_END_WITH_GATEWAY:-}")"
  printf '  exec %s run %s %s "$@"\nfi\n' "$(quoted "$bun")" "$(quoted "$here/filter.ts")" "$(quoted "$1")"
}
kind=$provider status_of=$host
case $provider in
  pinned) status_of= ;;
  pinned-place)
    contract=${H414_CONTRACT:?}; status_of=$contract/build/payload/bin/eidnara-host
    digest=$(set -o pipefail; head -c -1 "$contract/build/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)
    { printf '#!/bin/sh\n'; through_program "$status_of"; printf 'exec %s "$@"\n' "$(quoted "$status_of")"; } > "$cell/launcher.sh"
    export H414_START_ARGS="--payload-dir
$contract/build
--payload-manifest-digest
$digest"
    kind=launch ;;
  package|package-place)
    # A release build of the checkout with the production payload of the README's Install (H414_PACKAGE names the
    # directory that holds `payload/` and `payload-manifest.json`), with its own program as the launcher, or with the
    # client's program in the gateway's place; the digest is taken as the README's first block takes it.
    package=${H414_PACKAGE:?}; status_of=$package/payload/bin/eidnara-host
    digest=$(set -o pipefail; head -c -1 "$package/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)
    if [ "$provider" = package-place ]; then
      { printf '#!/bin/sh\n'; through_program "$status_of"; printf 'exec %s "$@"\n' "$(quoted "$status_of")"; } > "$cell/launcher.sh"
    else
      export H414_LAUNCHER=$status_of; sha256sum < "$status_of" | cut -d ' ' -f 1 > "$records/$name.launcher.sha256"
    fi
    export H414_START_ARGS="--payload-dir
$package
--payload-manifest-digest
$digest"
    kind=launch ;;
  tip|tip-place|tip-own)
    mkdir -p "$cell/payload/bin"
    printf '#dev-binary-bytes' > "$cell/payload/bin/tool"; chmod 700 "$cell/payload/bin/tool"
    printf 'dev notices' > "$cell/payload/notices.txt"
    {
      printf '#!/bin/sh\n# eidnara-host: sha256 %s\n' "$(sha256sum < "$host" | cut -d ' ' -f 1)"
      printf 'if [ "$1 $2" = %s ]; then\n  exec %s "$@"\nfi\n' "'gateway --seed'" "$(quoted "$seeder")"
      [ "$provider" = tip-place ] && through_program "$host"
      printf 'exec %s "$@"\n' "$(quoted "$host")"
    } > "$cell/launcher.sh"
    export H414_PAYLOAD=$cell/payload
    # `tip-own`: no launcher of a script's; the build's own program takes every call, its seeding mode among them.
    [ "$provider" = tip-own ] && { rm "$cell/launcher.sh"; export H414_LAUNCHER=$host; sha256sum < "$host" | cut -d ' ' -f 1 > "$records/$name.launcher.sha256"; }
    kind=tip ;;
  *) echo "no provider $provider" >&2; exit 2 ;;
esac
if [ -f "$cell/launcher.sh" ]; then
  install -T -m 700 "$cell/launcher.sh" "$cell/launcher"
  export H414_LAUNCHER=$cell/launcher
  cp "$cell/launcher.sh" "$records/$name.launcher.txt"
  sha256sum < "$cell/launcher" | cut -d ' ' -f 1 > "$records/$name.launcher.sha256"
fi
start=$(date +%s)
"$checkout/target/debug/second" "$directory" "$kind" "$road" "$records/$name.json" "$@" > "$records/$name.log" 2>&1
status=$?
echo "exit $status after $(( $(date +%s) - start )) s" >> "$records/$name.log"
# The cell goes only once no daemon of it runs.
if [ -z "$status_of" ] || XDG_DATA_HOME=$cell/data "$status_of" status 2>/dev/null | grep -q '"state":"stopped"'; then
  rm -rf "$cell"
else
  echo "cell kept: $cell" >> "$records/$name.log"
fi
grep -E 'passed=|second:|exit |cell kept' "$records/$name.log" | cut -c1-400
