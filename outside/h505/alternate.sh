# Seat h505: the tip's build and the prototype's build asked the same 2,560 Finds over the same store, in turns,
# four times each. Each turn stops the daemon and starts the other build's on the same data root.
S=/data/tsw/tmp/h505.0cpSj4
R=/home/tsw/research/outside/h505
export PATH=/opt/node/line-24/bin:$PATH
for turn in 1 2 3 4; do
  for build in tip proto; do
    . "$S/env.sh" "$S/$build/build" r1
    host stop > /dev/null 2>&1
    host start --payload-dir "$BUILD" --payload-manifest-digest "$(digest_of)" < /dev/null > /dev/null 2>&1 || echo "start of $build failed"
    bun "$R/factworld.ts" ask "$BUILD/payload/bin/eidnara-host" "$S/r1" "$R/world.json" fw-1 "$R/keys-fw-1.json" "$R/runs" "$build-t$turn" > /dev/null 2>&1 || echo "ask of $build failed"
    echo "$build-t$turn done $(date -u +%H:%M:%S)"
  done
done
