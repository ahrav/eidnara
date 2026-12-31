#!/bin/bash
# Outside seat h414: every cell of the table, once, into a records directory of its own, and the table behind them.
#   table.sh <records dir>
# H414_CELLS names a private directory (mode 0700, 60 bytes or fewer) in which each real build gets its cell, and
# H414_CONTRACT the directory in which the README's first block unpacked the pinned build (it holds `build/`).
# The checkout's `second`, `eidnara-host` and `test_seeder` are built first; this script builds nothing:
#   cargo build --locked --workspace --all-features --bin eidnara-host --example test_seeder
#   (cd outside/h414/second && CARGO_TARGET_DIR=../../../target cargo build --offline)
set -u
unset H414_VARY H414_END_WITH_GATEWAY H414_NAME H414_HOST_REVISION
PATH=/opt/node/line-24/bin:$PATH
here=$(cd "$(dirname "$0")" && pwd); checkout=$(cd "$here/../../.." && pwd)
records=$1; mkdir -p "$records"; records=$(cd "$records" && pwd)
client=(bun run "$here/filter.ts")
none=(sh -c 'exec "$@"' sh) # no client: the gateway's command itself in the program's place
pipes=$(mktemp -d "${H414_CELLS:?}/p.XXXXXX"); chmod 700 "$pipes"

# One run on a scripted provider: <directory> <provider> <road> <name> <host revision> [program word...]
scripted() {
  local directory=$1 provider=$2 road=$3 name=$4 host=$5; shift 5
  H414_PIPES=$pipes H414_HOST_REVISION=$host H414_FILTER_LOG=$records/$name.filter.log \
    "$checkout/target/debug/second" "$directory" "$provider" "$road" "$records/$name.json" "$@" > "$records/$name.log" 2>&1
  echo "exit $?" >> "$records/$name.log"
}
# One run on a real build, by cell.sh: <name> <host revision> <directory> <provider> <road> [program word...]
real() {
  local name=$1 host=$2; shift 2
  H414_NAME=$name H414_HOST_REVISION=$host "$here/cell.sh" "$1" "$2" "$3" "$records" "${@:4}" > /dev/null
}

(
  for cell in "release scripted" "version-2 scripted-write"; do
    set -- $cell
    scripted "$1" "$2" interface "$1.$2.interface" h414-interface
    scripted "$1" "$2" program "$1.$2.client" h414-filter "${client[@]}"
    scripted "$1" "$2" program "$1.$2.no-client" h414-no-client "${none[@]}"
    H414_VARY=all scripted "$1" "$2" program-varied "$1.$2.client-varied" h414-filter "${client[@]}"
    H414_VARY=all scripted "$1" "$2" program-varied "$1.$2.no-client-varied" h414-no-client "${none[@]}"
  done
  real release.pinned.interface h414-interface release pinned interface
  real release.pinned.client h414-filter release pinned program "${client[@]}"
  real release.pinned.no-client h414-no-client release pinned program "${none[@]}"
  H414_VARY=all real release.pinned.client-varied h414-filter release pinned program-varied "${client[@]}"
  real version-2.pinned.interface h414-interface version-2 pinned interface
  real version-2.pinned.client h414-filter version-2 pinned program "${client[@]}"
  real release.pinned-place.client h414-filter release pinned-place interface
  H414_END_WITH_GATEWAY=1 real release.pinned-place.client-ends h414-filter release pinned-place interface
) &
(
  for directory in release version-2; do
    real "$directory.tip.interface" h414-interface "$directory" tip interface
    real "$directory.tip.client" h414-filter "$directory" tip program "${client[@]}"
    real "$directory.tip.no-client" h414-no-client "$directory" tip program "${none[@]}"
    H414_VARY=all real "$directory.tip.client-varied" h414-filter "$directory" tip program-varied "${client[@]}"
  done
) &
(
  for directory in release version-2; do
    real "$directory.tip-place.client" h414-filter "$directory" tip-place interface
    H414_END_WITH_GATEWAY=1 real "$directory.tip-place.client-ends" h414-filter "$directory" tip-place interface
  done
) &
wait
rmdir "$pipes" 2> /dev/null

# The table: one line a cell.
{
  printf 'cell\tpassed\tpass\tfail\tnot served\tbound versions\tcontract_version\tbuild\thost_revision\treport without host_revision\tseconds\n'
  for report in "$records"/*.json; do
    name=$(basename "$report" .json)
    digest=$(jq -S -c 'del(.host_revision)' "$report" | sha256sum | cut -c1-12)
    seconds=$(grep -o 'seconds=[0-9.]*' "$records/$name.log" | cut -d= -f2)
    jq -r --arg name "$name" --arg digest "$digest" --arg seconds "$seconds" '[$name, .passed,
      ([.cases[] | select(.result == "pass")] | length), ([.cases[] | select(.result == "fail")] | length),
      (.not_served | length), (.bound_versions | map(tostring) | join(",")), .contract_version, .build[0:12],
      .host_revision, $digest, $seconds] | @tsv' "$report"
  done
} > "$records/table.tsv"
"$here/shared.sh" "$records" $(cd "$records" && ls *.json | sed 's/\.json$//') > "$records/shared-cases.tsv"
echo done > "$records/table.done"
