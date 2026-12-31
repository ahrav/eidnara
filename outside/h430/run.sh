#!/bin/bash
# Outside seat h430: one run of the second host's runner.
#
#   run.sh <label> <provider> <case directory> [client program and its arguments]
#
# The runner is second-host/ (build it once: `CARGO_TARGET_DIR=<checkout>/target cargo +1.98 build --offline --locked`
# in that directory). Each run gets a fresh data root of the caller's own, mode 0700, under the scratch directory
# that H430_SCRATCH names (a short path: a data root holds at most 84 bytes), and a development payload beside it for
# the provider `dev`. The report goes to runs/<label>.json and the runner's standard error to runs/<label>.err.
here=$(cd "$(dirname "$0")" && pwd)
checkout=$(cd "$here/../.." && pwd)
S=${H430_SCRATCH:?name a scratch directory of your own in H430_SCRATCH}
R=$here/runs
mkdir -p "$R"
label=$1; provider=$2; dir=$3; shift 3
n=$(mktemp -d "$S/d.XXXX")
mkdir -m 700 "$n/data"
mkdir -p "$n/payload/bin"; printf '#dev-binary-bytes' > "$n/payload/bin/tool"; chmod 700 "$n/payload/bin/tool"; printf 'dev notices' > "$n/payload/notices.txt"
export PATH=/opt/node/line-24/bin:$PATH
# The digest of the payload manifest of the build that the README's Install block makes, for the provider `tip`.
if [ -f "$checkout/packages/host-linux-x64-gnu/payload-manifest.json" ]; then
  export H430_TIP_DIGEST=$(set -o pipefail; head -c -1 "$checkout/packages/host-linux-x64-gnu/payload-manifest.json" | sha256sum | cut -d " " -f 1)
fi
start=$(date +%s)
"$checkout/target/debug/second-host" "$provider" "$dir" "$n/data" "$@" > "$R/$label.json" 2> "$R/$label.err"
status=$?
end=$(date +%s)
echo "label=$label provider=$provider dir=$dir status=$status seconds=$((end-start))"
if head -c 1 "$R/$label.json" | grep -q '{'; then
  jq -r '"passed=\(.passed) bound_versions=\(.bound_versions) cases=\(.cases|length) pass=\([.cases[]|select(.result=="pass")]|length) fail=\([.cases[]|select(.result=="fail")]|length) not_served=\(.not_served|length) listed_but_not_served=\(.listed_but_not_served|length) passed_over=\(.passed_over|length)"' "$R/$label.json"
  jq -r '.cases[]|select(.result=="fail")|"  fail step=\(.step // "-") \((.reason // "")|.[0:300]) :: \(.name[0:60])"' "$R/$label.json"
else
  head -c 1500 "$R/$label.json"
fi
tail -c 600 "$R/$label.err"
rm -rf "$n"
exit $status
