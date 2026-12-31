#!/bin/bash
# Outside seat h414: the cells of the table on a release build of the checkout with the production payload that the
# README's Install makes, which needs no test switch.
#   package.sh <records dir>
# H414_PACKAGE names the directory that holds `payload/` and `payload-manifest.json`; it is made from the root of the
# checkout by three of the README's Install commands, the last with `--out`, so that the checkout stays as it was:
#   cargo build --release -p daemon --bin eidnara-host --locked && cargo build --release -p shm-native --locked
#   bun run inputs:fetch
#   bun scripts/build-host-payload.ts --release --out "$H414_PACKAGE"
# H414_CELLS names a private directory for the cells, as for table.sh.
set -u
unset H414_VARY H414_END_WITH_GATEWAY H414_NAME H414_HOST_REVISION
PATH=/opt/node/line-24/bin:$PATH
here=$(cd "$(dirname "$0")" && pwd)
records=$1; mkdir -p "$records"; records=$(cd "$records" && pwd)
client=(bun run "$here/filter.ts")
none=(sh -c 'exec "$@"' sh)
real() {
  local name=$1 host=$2; shift 2
  H414_NAME=$name H414_HOST_REVISION=$host "$here/cell.sh" "$1" "$2" "$3" "$records" "${@:4}" > /dev/null
}
for directory in release version-2; do
  (
    real "$directory.package.interface" h414-interface "$directory" package interface
    real "$directory.package.client" h414-filter "$directory" package program "${client[@]}"
    real "$directory.package.no-client" h414-no-client "$directory" package program "${none[@]}"
    H414_VARY=all real "$directory.package.client-varied" h414-filter "$directory" package program-varied "${client[@]}"
  ) &
  (
    real "$directory.package-place.client" h414-filter "$directory" package-place interface
    H414_END_WITH_GATEWAY=1 real "$directory.package-place.client-ends" h414-filter "$directory" package-place interface
  ) &
done
wait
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
