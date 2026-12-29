#!/usr/bin/env bash
# Seat h230: starts drive.ts for one harness in the background.
#   start.sh <pi|opencode> <control-dir>
# H230_SCRATCH names a directory of your own under $TMPDIR (the daemon's data root, the harness's configuration
# and the Pi install cache go there); H230_FIXTURE names a built direct_host_fixture and defaults to the release
# example of this checkout.
set -u
here="$(cd "$(dirname "$0")" && pwd)"
pkg="$(dirname "$here")"
root="$(cd "$pkg/../.." && pwd)"
: "${H230_SCRATCH:?set H230_SCRATCH to a directory of your own under TMPDIR}"
harness="$1"; dir="$2"
mkdir -p "$dir" "$H230_SCRATCH/cache" "$H230_SCRATCH/t"
chmod 700 "$H230_SCRATCH/cache"
cd "$pkg" || exit 2
PATH=/opt/node/line-24/bin:$PATH \
XDG_CACHE_HOME="$H230_SCRATCH/cache" \
TMPDIR="$H230_SCRATCH/t" \
H230_CONFIG="${H230_CONFIG:-{\}}" \
H230_DAEMON_CONFIG="${H230_DAEMON_CONFIG:-{\}}" \
EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN="${H230_FIXTURE:-$root/target/release/examples/direct_host_fixture}" \
nohup bun outside-h230/drive.ts "$harness" "$dir" > "$dir/driver.log" 2>&1 &
echo $! > "$dir/driver.pid"
echo "started $harness driver, pid $(cat "$dir/driver.pid"), control $dir"
