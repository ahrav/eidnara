# publish.sh: copies the seat's rig and records into outside/h501/ of the checkout (handles masked).
set -e
S=/data/tsw/tmp/h501.VQAItW
D=/data/tsw/checkout/outside/h501
rm -rf "$D"
mkdir -p "$D/client" "$D/steps" "$D/out" "$D/runs" "$D/reports" "$D/second/tests" "$D/second/src" "$D/second-rel" "$D/requests"
cp $S/client/* "$D/client/"
cp $S/steps/* "$D/steps/"
cp $S/out/* "$D/out/"
cp $S/reports/*.json "$D/reports/"
cp $S/second/Cargo.toml "$D/second/"; cp $S/second/src/lib.rs "$D/second/src/"; cp $S/second/tests/through.rs "$D/second/tests/"
cp $S/second-rel/Cargo.toml "$D/second-rel/"
mkdir -p "$D/second-r1/tests" "$D/second-r1/src"; cp $S/second-r1/Cargo.toml "$D/second-r1/"; cp $S/second-r1/src/lib.rs "$D/second-r1/src/"; cp $S/second-r1/tests/release1.rs "$D/second-r1/tests/"
cp $S/env.sh $S/run.sh $S/run4.sh $S/run-filter.sh $S/run-suite.sh $S/walk1.sh $S/ninth.sh $S/publish.sh "$D/"
for f in $S/runs/*; do
  case "$f" in *.done) continue;; esac
  sed -E 's/"handle":"[0-9a-f]{64}"/"handle":"<handle>"/g' "$f" > "$D/runs/$(basename "$f")"
done
for r in /home/tsw/requests/OUTSIDE-use-*.md; do case "$r" in *.answer.md) continue;; esac; cp "$r" "$D/requests/"; done
mkdir -p "$D/daemon-logs"; cp $S/daemon-logs/* "$D/daemon-logs/"
cp $S/README.md "$D/README.md"
du -sh "$D"; find "$D" -type f | wc -l
