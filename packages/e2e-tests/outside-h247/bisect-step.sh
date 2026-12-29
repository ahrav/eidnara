#!/usr/bin/env bash
# Seat h247: one step of a bisect by one message. Builds the checkout it stands in, runs one class in one harness
# and answers 0 where the rule's token stands in the next session's block, 1 where it does not, 125 where the
# commit cannot be judged. Usage (from the bisect's checkout): bisect-step.sh <scratch> <harness-dir> <pi|oc> <class> <token> <out-dir>
set -u
scratch="$1"; harness_dir="$2"; harness="$3"; klass="$4"; token="$5"; out="$6"
here="$(pwd)"; name="$(basename "$here")"; sha="$(git rev-parse --short=9 HEAD)"
export PATH=/opt/node/line-24/bin:$PATH
log="$out/$sha.build.log"; mkdir -p "$out"
{
  bun install --frozen-lockfile &&
  cargo build --release -p daemon --example direct_host_fixture --features direct-host-fixture --locked &&
  cargo build --release -p shm-native --locked &&
  cp -f target/release/libshm_native.so packages/shm-native/shm_native.node &&
  bun run build
} > "$log" 2>&1
built=$?
rm -rf packages/e2e-tests/outside-h247 && cp -r "$harness_dir" packages/e2e-tests/outside-h247
verdict=125
if [ "$built" -eq 0 ]; then
  packages/e2e-tests/outside-h247/one.sh "$scratch" "$name" "$harness" "$klass" "$out/$sha" > /dev/null 2>&1
  record="$out/$sha/$( [ "$harness" = oc ] && echo opencode || echo pi )-$klass.json"
  if [ -f "$record" ] && ! jq -e '.notes | map(startswith("FAILED")) | any' "$record" > /dev/null; then
    if jq -e --arg t "$token" '.block | contains($t)' "$record" > /dev/null; then verdict=0; else verdict=1; fi
  fi
fi
echo "$sha $(git log -1 --format='%cI %s' | cut -c1-110) -> $verdict" >> "$out/steps.log"
rm -rf packages/e2e-tests/outside-h247
git checkout -q -- . 2>/dev/null
exit "$verdict"
