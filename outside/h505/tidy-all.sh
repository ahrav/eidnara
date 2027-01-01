# Seat h505: four workspaces of the same world on the prototype's build, each tidied by one rule under one wording,
# then asked the 2,560 Finds.
S=/data/tsw/tmp/h505.0cpSj4
R=/home/tsw/research/outside/h505
export PATH=/opt/node/line-24/bin:$PATH
P="$S/proto/build/payload/bin/eidnara-host"
for cell in "order question oq" "order held-stale os" "recency question rq" "recency held-stale rs"; do
  set -- $cell
  ws="tidy-$3"
  bun "$R/factworld.ts" seed "$P" "$S/r1" "$R/world.json" "$ws" "$R/keys-$ws.json" > /dev/null 2>&1 || echo "seed of $ws failed"
  bun "$R/tidy.ts" "$P" "$S/r1" "$R/world.json" "$ws" "$R/keys-$ws.json" "$1" "$2" "$R/runs" "$ws" | head -2
  bun "$R/factworld.ts" ask "$P" "$S/r1" "$R/world.json" "$ws" "$R/keys-$ws.json" "$R/runs" "$ws-after" > /dev/null 2>&1 || echo "ask of $ws failed"
done
