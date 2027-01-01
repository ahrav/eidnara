#!/usr/bin/env bash
# Outside seat h523: the pinned build of release 1 with a client's program in its gateway's place (the example
# client_filter as the tag contract-release-1 builds it), under the suite of one commit, on release 1's own files.
# usage: probe-launch.sh <label> <commit>
set -u
S=$(cat ~/research/outside/scratch-path)
R=~/research/outside/probe-launch
label=$1
commit=$2
src=$S/src-dev/$label
out=$R/$label
digest=$(head -c -1 "$S/pinned/build/payload-manifest.json" | sha256sum | cut -d' ' -f1)
rm -rf "$src"
mkdir -p "$src" "$out"
cd /data/tsw/checkout || exit 2
git archive "$commit" Cargo.toml Cargo.lock rust-toolchain.toml crates packages | tar -x -C "$src" || exit 2
conf=$src/crates/portable-conformance
mkdir -p "$conf/examples"
awk -v l="const BUILT_FOR: &str = \"$label\";" '{ if ($0 ~ /\/\/LABEL/) print l; else print }' ~/research/outside/h523_launch.rs.tmpl > "$conf/examples/h523_launch.rs"
find "$conf" "$src/crates/portable-contract" -type f -exec touch {} +
(cd "$src" && CARGO_TARGET_DIR="$S/target-dev" cargo clean --locked -q -p portable-conformance -p portable-contract) > "$out/clean.log" 2>&1
(cd "$src" && CARGO_TARGET_DIR="$S/target-dev" cargo build --locked -q -p portable-conformance --example h523_launch) > "$out/build.log" 2>&1
status=$?
bin=$S/target-dev/debug/examples/h523_launch
if [ "$status" -eq 0 ] && [ "$("$bin" which)" != "$label" ]; then status=stale; fi
printf 'commit\t%s\ncommitted\t%s\nbuild_status\t%s\n' "$commit" "$(git log -1 --format=%cI "$commit")" "$status" > "$out/meta.tsv"
if [ "$status" = 0 ]; then
  name=release1-fixtures
  data=$S/d/$label-launch
  config=$S/c/$label-launch
  rm -rf "$data" "$config"
  mkdir -p "$S/d" "$S/c" && mkdir -m 700 "$data" && mkdir -m 700 "$config"
  start=$(date +%s)
  TMPDIR="$S" "$bin" "$S/launch/pinned-behind-the-client" "$data" "$config" "$S/dirs/release1-fixtures" client_filter-release1 --payload-dir "$S/pinned/build" --payload-manifest-digest "$digest" > "$out/$name.report.json" 2> "$out/$name.stderr"
  printf '%s\texit=%s\tseconds=%s\n' "$name" "$?" "$(( $(date +%s) - start ))" >> "$out/runs.tsv"
  state=$(env -i XDG_DATA_HOME="$data" "$S/pinned/build/payload/bin/eidnara-host" status 2>/dev/null | head -c 200)
  printf '%s\tstate_behind\t%s\n' "$name" "$state" >> "$out/runs.tsv"
  case $state in *'"state":"stopped"'*) rm -rf "$data" "$config" ;; esac
  [ -s "$out/$name.stderr" ] || rm -f "$out/$name.stderr"
fi
rm -rf "$src"
echo "$label build=$status"
