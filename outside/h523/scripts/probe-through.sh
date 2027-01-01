#!/usr/bin/env bash
# Outside seat h523: the scripted provider of one commit behind a client that is a program: the example client_filter as
# the tag contract-release-1 built it, the one of the tip, and `env`, which hands every line on. Release 1's files and
# the commit's own fixtures.
# usage: probe-through.sh <label> <commit>
set -u
S=$(cat ~/research/outside/scratch-path)
R=~/research/outside/probe-through
label=$1
commit=$2
src=$S/src-dev/$label
out=$R/$label
rm -rf "$src"
mkdir -p "$src" "$out"
cd /data/tsw/checkout || exit 2
git archive "$commit" Cargo.toml Cargo.lock rust-toolchain.toml crates packages | tar -x -C "$src" || exit 2
conf=$src/crates/portable-conformance
mkdir -p "$conf/examples"
awk -v l="const BUILT_FOR: &str = \"$label\";" '{ if ($0 ~ /\/\/LABEL/) print l; else print }' ~/research/outside/h523_through.rs.tmpl > "$conf/examples/h523_through.rs"
find "$conf" "$src/crates/portable-contract" -type f -exec touch {} +
(cd "$src" && CARGO_TARGET_DIR="$S/target-dev" cargo clean --locked -q -p portable-conformance -p portable-contract) > "$out/clean.log" 2>&1
(cd "$src" && CARGO_TARGET_DIR="$S/target-dev" cargo build --locked -q -p portable-conformance --example h523_through) > "$out/build.log" 2>&1
status=$?
bin=$S/target-dev/debug/examples/h523_through
if [ "$status" -eq 0 ] && [ "$("$bin" which)" != "$label" ]; then status=stale; fi
printf 'commit\t%s\ncommitted\t%s\nbuild_status\t%s\n' "$commit" "$(git log -1 --format=%cI "$commit")" "$status" > "$out/meta.tsv"
if [ "$status" = 0 ]; then
  for host in release1=$S/host/client_filter-release1 tip=$S/host/client_filter-tip env=/usr/bin/env; do
    hname=${host%%=*}
    program=${host#*=}
    for entry in release1-fixtures=$S/dirs/release1-fixtures own-fixtures=$conf/fixtures; do
      name=${entry%%=*}
      dir=${entry#*=}
      pipes=$S/pipes/$label-$hname-$name
      rm -rf "$pipes" && mkdir -p "$S/pipes" && mkdir -m 700 "$pipes"
      start=$(date +%s)
      TMPDIR="$S" timeout 600 "$bin" "$program" "$pipes" "$dir" "client_filter-$hname" > "$out/$name.$hname.report.json" 2> "$out/$name.$hname.stderr"
      printf '%s\t%s\texit=%s\tseconds=%s\n' "$name" "$hname" "$?" "$(( $(date +%s) - start ))" >> "$out/runs.tsv"
      [ -s "$out/$name.$hname.stderr" ] || rm -f "$out/$name.$hname.stderr"
      rm -rf "$pipes"
    done
  done
fi
rm -rf "$src"
echo "$label build=$status"
